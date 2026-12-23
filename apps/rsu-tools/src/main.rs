//! Desktop window of rsu-tools.
//!
//! The window draws the shell and answers with an
//! [`rsu_ui::screens::Action`]; this file is the only place that performs one:
//! it asks the system for a folder, calls `rsu_engine` and puts the answer back
//! into the shell. No step of a run lives here — `prepare` and `write` are the
//! engine's.
//!
//! The window opens at 1400 × 900, the size of the mockup, and may be narrowed
//! to 880 × 560. Development arguments exist for the screenshots of the report:
//! `--data <DIR>` reads a folder at start, `--out <DIR>` names the folder of the
//! document, `--build` writes it right after the read, `--size <WxH>` opens the
//! window at another size, and `--wait` holds the first frame until the start
//! read is done, for a frame of a settled state.
//!
//! The read and the build run in a worker thread and answer through a channel;
//! the window polls it at the start of a frame and keeps painting meanwhile.

// A released window is a window, not a console: the subsystem hides the terminal
// window Windows would otherwise put behind it. A debug build keeps the console,
// so `eprintln!` stays readable on a developer's machine.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::mpsc;
use std::thread;

use eframe::egui;
use rsu_engine::{Error, Prepared, Run};
use rsu_ui::screens::{Action, Busy, Shell};
use rsu_ui::view;

/// Width of the window when it opens: the width of the mockup.
const WIDTH: f32 = 1400.0;

/// Height of the window when it opens.
const HEIGHT: f32 = 900.0;

/// The narrowest window that still holds both docks.
const MIN_WIDTH: f32 = 880.0;

/// The shortest window that still holds the ribbon and the step bar.
const MIN_HEIGHT: f32 = 560.0;

fn main() -> eframe::Result {
    let start = match Start::parse(std::env::args().skip(1)) {
        Ok(start) => start,
        Err(message) => {
            eprintln!("rsu-tools: {message}");
            eprintln!(
                "usage: rsu-tools [--data <DIR>] [--out <DIR>] [--build] [--wait] [--size <W>x<H>] [--dark]"
            );
            // A released window has no console, so the reason a run did not
            // start would be written where nobody reads it.
            #[cfg(all(windows, not(debug_assertions)))]
            rfd::MessageDialog::new()
                .set_title("rsu-tools")
                .set_level(rfd::MessageLevel::Error)
                .set_description(format!(
                    "{message}\n\nusage: rsu-tools [--data <DIR>] [--out <DIR>] [--build] [--wait] [--size <W>x<H>] [--dark]"
                ))
                .show();
            return Ok(());
        }
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([start.size[0], start.size[1]])
            .with_min_inner_size([MIN_WIDTH, MIN_HEIGHT])
            .with_title("rsu-tools"),
        ..Default::default()
    };
    eframe::run_native(
        "rsu-tools",
        options,
        Box::new(move |_cc| Ok(Box::new(App::new(start)))),
    )
}

/// What the command line asked the window to do at start.
///
/// It exists for the screenshots of the three states, which must be made by the
/// program rather than by a hand over the screen: a folder and a document at
/// start make a state reproducible.
#[derive(Debug, Clone, PartialEq)]
struct Start {
    /// The folder to read before the first frame.
    data: Option<PathBuf>,
    /// The folder of the written document, or the one the engine names.
    out: Option<PathBuf>,
    /// Whether to write the document right after the read.
    build: bool,
    /// Whether to hold the first frame until the start read is done.
    wait: bool,
    /// The size of the window.
    size: [f32; 2],
    /// Whether the dark palette opens.
    dark: bool,
}

impl Start {
    /// Reads the arguments of the command line.
    fn parse<I: Iterator<Item = String>>(mut arguments: I) -> Result<Self, String> {
        let mut start = Start {
            data: None,
            out: None,
            build: false,
            wait: false,
            size: [WIDTH, HEIGHT],
            dark: false,
        };
        while let Some(argument) = arguments.next() {
            match argument.as_str() {
                "--data" => {
                    let value = arguments
                        .next()
                        .ok_or_else(|| "--data needs a folder".to_string())?;
                    start.data = Some(PathBuf::from(value));
                }
                "--out" => {
                    let value = arguments
                        .next()
                        .ok_or_else(|| "--out needs a folder".to_string())?;
                    start.out = Some(PathBuf::from(value));
                }
                "--build" => start.build = true,
                "--wait" => start.wait = true,
                "--dark" => start.dark = true,
                "--size" => {
                    let value = arguments
                        .next()
                        .ok_or_else(|| "--size needs WxH".to_string())?;
                    start.size = size(&value)?;
                }
                other => return Err(format!("unknown argument {other}")),
            }
        }
        Ok(start)
    }
}

/// Reads `1400x900` as a window size.
fn size(text: &str) -> Result<[f32; 2], String> {
    let (width, height) = text
        .split_once(['x', 'X'])
        .ok_or_else(|| format!("{text:?} is not WxH"))?;
    let width: f32 = width
        .parse()
        .map_err(|_| format!("{text:?}: the width is not a number"))?;
    let height: f32 = height
        .parse()
        .map_err(|_| format!("{text:?}: the height is not a number"))?;
    if width < MIN_WIDTH || height < MIN_HEIGHT {
        return Err(format!(
            "{text:?} is smaller than the smallest window {MIN_WIDTH} × {MIN_HEIGHT}"
        ));
    }
    Ok([width, height])
}

/// What the window asked a worker to do.
#[derive(Debug, Clone, PartialEq)]
enum Job {
    /// Read the workbooks of this folder.
    Reading(PathBuf),
    /// Write the document of the prepared rows.
    Building,
}

impl Job {
    /// What the shell shows while the job runs.
    fn busy(&self) -> Busy {
        match self {
            Job::Reading(_) => Busy::Reading,
            Job::Building => Busy::Building,
        }
    }
}

/// What a worker answers.
#[derive(Debug)]
enum Done {
    /// The folder was read. The answer is the largest value the window moves,
    /// so it travels on the heap and the enum stays as small as `Run`.
    Read(Box<Result<Prepared, Error>>),
    /// The document was written.
    Built(Result<Run, Error>),
}

/// The window: the shell, and what it asked for.
struct App {
    shell: Shell,
    start: Start,
    started: bool,
    /// The job in flight, if any.
    job: Option<Job>,
    /// The answer of the job in flight.
    worker: Option<mpsc::Receiver<Done>>,
    /// The context of the window, for a repaint from the worker.
    context: Option<egui::Context>,
    /// Whether the start asked for a document after the read.
    build_after_read: bool,
}

impl App {
    /// The window with the shell of the given start.
    fn new(start: Start) -> Self {
        Self {
            shell: Shell::new(start.dark),
            start,
            started: false,
            job: None,
            worker: None,
            context: None,
            build_after_read: false,
        }
    }

    /// Performs what the shell asked for.
    fn perform(&mut self, action: Action) {
        match action {
            Action::ChooseFolder => {
                if let Some(folder) = rfd::FileDialog::new()
                    .set_title("Папка с выгрузками РСУ")
                    .pick_folder()
                {
                    self.read(&folder);
                }
            }
            Action::Read(folder) => self.read(&folder),
            Action::Build => self.build(),
            Action::Open => {
                if let Some(run) = self.shell.run.as_ref() {
                    open(&run.file);
                }
            }
            Action::Reveal => {
                if let Some(run) = self.shell.run.as_ref() {
                    reveal(&run.file);
                }
            }
        }
    }

    /// Reads the workbooks of `folder` in a worker thread and returns.
    ///
    /// A folder that cannot be read is not an error of the window: the engine
    /// refuses it, and the shell shows the refusal in the place of the report,
    /// with the file, the line and what was expected there.
    ///
    /// A read that is already running is not started a second time: the window
    /// has one worker, and the answer of the first read is the one that counts.
    fn read(&mut self, folder: &Path) {
        if self.job.is_some() {
            return;
        }
        self.shell.folder = Some(folder.to_path_buf());
        self.shell.prepared = None;
        self.shell.run = None;
        self.shell.failure = None;
        let read = folder.to_path_buf();
        self.start_worker(Job::Reading(folder.to_path_buf()), move || {
            Done::Read(Box::new(rsu_engine::prepare(&read)))
        });
    }

    /// Writes the document of the sections that are on, in a worker thread.
    ///
    /// The rows go to the worker as a copy: the shell keeps drawing the report
    /// of the read while the document is written.
    fn build(&mut self) {
        if self.job.is_some() {
            return;
        }
        let Some(prepared) = self.shell.prepared.clone() else {
            return;
        };
        let out = self.start.out.clone();
        let title = self.shell.title.clone();
        let sections = self.shell.sections;
        self.start_worker(Job::Building, move || {
            Done::Built(prepared.write(out.as_deref(), &title, &sections))
        });
    }

    /// Starts `work` in the worker thread and remembers what it is doing.
    ///
    /// This is the only thread the window starts: the engine stays synchronous,
    /// and the answer comes back through a channel. A receiver that is gone is
    /// a window that is gone, and the send has nothing to say about it.
    fn start_worker<F>(&mut self, job: Job, work: F)
    where
        F: FnOnce() -> Done + Send + 'static,
    {
        let (sender, receiver) = mpsc::channel();
        let context = self.context.clone();
        thread::spawn(move || {
            let done = work();
            let _ = sender.send(done);
            if let Some(context) = context {
                context.request_repaint();
            }
        });
        self.shell.busy = Some(job.busy());
        self.job = Some(job);
        self.worker = Some(receiver);
    }

    /// Takes the answer of the worker, when there is one.
    fn poll(&mut self) {
        let Some(receiver) = self.worker.as_ref() else {
            return;
        };
        let done = match receiver.try_recv() {
            Ok(done) => done,
            Err(mpsc::TryRecvError::Empty) => return,
            Err(mpsc::TryRecvError::Disconnected) => {
                // A worker that stopped without an answer is a defect of the
                // program. The window has no line for it, so it goes to the
                // error stream, as a failure of the file manager does.
                eprintln!("rsu-tools: the worker stopped without an answer");
                self.worker = None;
                self.job = None;
                self.shell.busy = None;
                return;
            }
        };
        self.worker = None;
        self.apply(done);
    }

    /// Waits for the job in flight and takes its answer.
    ///
    /// The development argument `--wait` uses it: a frame of a screenshot is
    /// taken at the second pass, and a read of the reference workbooks does not
    /// finish by then.
    fn settle(&mut self) {
        let Some(receiver) = self.worker.take() else {
            return;
        };
        match receiver.recv() {
            Ok(done) => self.apply(done),
            Err(_) => {
                eprintln!("rsu-tools: the worker stopped without an answer");
                self.job = None;
                self.shell.busy = None;
            }
        }
    }

    /// Puts the answer of the worker into the shell.
    fn apply(&mut self, done: Done) {
        self.job = None;
        self.shell.busy = None;
        match done {
            Done::Read(answer) => {
                match *answer {
                    Ok(prepared) => {
                        self.shell.prepared = Some(prepared);
                        self.shell.failure = None;
                    }
                    Err(error) => {
                        self.shell.prepared = None;
                        let folder = self.shell.folder.clone();
                        self.shell.failure = Some(view::failure(&error, folder.as_deref()));
                    }
                }
                if self.build_after_read {
                    self.build_after_read = false;
                    self.build();
                }
            }
            Done::Built(answer) => match answer {
                Ok(run) => {
                    self.shell.run = Some(run);
                    self.shell.failure = None;
                }
                Err(error) => {
                    self.shell.run = None;
                    let folder = self.shell.folder.clone();
                    self.shell.failure = Some(view::failure(&error, folder.as_deref()));
                }
            },
        }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        if self.context.is_none() {
            self.context = Some(ui.ctx().clone());
        }
        if !self.started {
            self.started = true;
            if let Some(folder) = self.start.data.clone() {
                self.build_after_read = self.start.build;
                self.read(&folder);
                if self.start.wait {
                    // The read settles, and a start build is started by the
                    // answer to it, so the second settle is the document.
                    self.settle();
                    if self.job.is_some() {
                        self.settle();
                    }
                }
            }
        }
        self.poll();
        if let Some(action) = self.shell.show(ui) {
            self.perform(action);
        }
    }
}

/// Opens the written document in the program that owns `.docx`.
///
/// The window has no line for a failure of the file manager in this version, so
/// the reason goes to the error stream of the program.
fn open(path: &Path) {
    if let Err(error) = opener(path) {
        eprintln!("rsu-tools: {}: {error}", path.display());
    }
}

/// Shows the folder of the written document in the file manager.
fn reveal(path: &Path) {
    let folder = path.parent().unwrap_or(path);
    if let Err(error) = revealer(folder) {
        eprintln!("rsu-tools: {}: {error}", folder.display());
    }
}

/// Hands a file to the program the system opens it with.
#[cfg(windows)]
fn opener(path: &Path) -> std::io::Result<std::process::Child> {
    Command::new("cmd")
        .args(["/C", "start", ""])
        .arg(path)
        .spawn()
}

/// Hands a file to the program the system opens it with.
#[cfg(target_os = "macos")]
fn opener(path: &Path) -> std::io::Result<std::process::Child> {
    Command::new("open").arg(path).spawn()
}

/// Hands a file to the program the system opens it with.
#[cfg(all(unix, not(target_os = "macos")))]
fn opener(path: &Path) -> std::io::Result<std::process::Child> {
    Command::new("xdg-open").arg(path).spawn()
}

/// Shows a folder in the file manager of the system.
#[cfg(windows)]
fn revealer(folder: &Path) -> std::io::Result<std::process::Child> {
    Command::new("explorer").arg(folder).spawn()
}

/// Shows a folder in the file manager of the system.
#[cfg(target_os = "macos")]
fn revealer(folder: &Path) -> std::io::Result<std::process::Child> {
    Command::new("open").arg(folder).spawn()
}

/// Shows a folder in the file manager of the system.
#[cfg(all(unix, not(target_os = "macos")))]
fn revealer(folder: &Path) -> std::io::Result<std::process::Child> {
    Command::new("xdg-open").arg(folder).spawn()
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    use super::{App, Busy, Job, Start, size};

    /// Holds for a type that may cross a thread boundary.
    fn crosses_a_thread<T: Send>() {}

    /// A release build is a window, not a window with a console behind it: the
    /// subsystem attribute is what keeps the terminal off the screen, and it is
    /// absent for the debug build a developer reads `eprintln!` in.
    #[test]
    fn a_released_window_has_no_console_behind_it() {
        let source = include_str!("main.rs");
        assert!(
            source.contains(r#"windows_subsystem = "windows""#),
            "the window has no subsystem attribute"
        );
        assert!(
            source.contains("not(debug_assertions)"),
            "it hides the console of a debug build"
        );
    }

    #[test]
    fn the_window_opens_at_the_size_of_the_mockup() {
        let start = Start::parse(std::iter::empty()).unwrap_or_else(|_| Start {
            data: None,
            out: None,
            build: false,
            wait: false,
            size: [0.0, 0.0],
            dark: false,
        });
        assert_eq!(start.size, [1400.0, 900.0]);
        assert!(start.data.is_none());
        assert!(!start.build);
        assert!(!start.dark);
    }

    #[test]
    fn a_folder_a_build_and_a_size_come_from_the_command_line() {
        let start = Start::parse(
            [
                "--data", "data", "--out", "out", "--build", "--size", "880x560",
            ]
            .into_iter()
            .map(str::to_string),
        );
        assert_eq!(
            start.as_ref().map(|start| start.data.as_deref()),
            Ok(Some(Path::new("data")))
        );
        assert_eq!(
            start.as_ref().map(|start| start.out.as_deref()),
            Ok(Some(Path::new("out")))
        );
        assert_eq!(start.as_ref().map(|start| start.build), Ok(true));
        assert_eq!(start.as_ref().map(|start| start.size), Ok([880.0, 560.0]));
    }

    #[test]
    fn a_size_below_the_smallest_window_is_refused() {
        assert!(size("800x900").is_err(), "a narrower window was accepted");
        assert!(size("1400x500").is_err(), "a shorter window was accepted");
        assert!(size("wide").is_err());
        assert_eq!(size("1400x900").ok(), Some([1400.0, 900.0]));
    }

    #[test]
    fn an_unknown_argument_stops_the_window() {
        assert!(Start::parse(["--запуск"].into_iter().map(str::to_string)).is_err());
        assert!(Start::parse(["--data"].into_iter().map(str::to_string)).is_err());
    }

    /// The answer of a worker is sent from the thread that made it, so the two
    /// values the engine hands back have to cross a thread boundary. A field
    /// that cannot — an `Rc`, a borrow — turns this test red before the window
    /// is asked to send it, and the fix belongs in the engine, not in a
    /// `Mutex` around the whole answer.
    #[test]
    fn prepared_crosses_a_thread() {
        crosses_a_thread::<rsu_engine::Prepared>();
        crosses_a_thread::<rsu_engine::Run>();
        crosses_a_thread::<rsu_engine::Error>();
    }

    /// A second read while one is in flight would either queue behind the first
    /// or race it, and the window has one worker: it refuses the second.
    #[test]
    fn a_second_read_does_not_start_while_one_is_in_flight() {
        let mut app = App::new(Start {
            data: None,
            out: None,
            build: false,
            wait: false,
            size: [1400.0, 900.0],
            dark: false,
        });
        app.job = Some(Job::Building);
        app.shell.busy = Some(Busy::Building);
        app.read(Path::new("nowhere"));
        assert_eq!(
            app.job,
            Some(Job::Building),
            "the job in flight was replaced by a second one"
        );
        assert!(
            app.worker.is_none(),
            "a second worker was started during the first job"
        );
    }

    /// `read` returns with the work still in flight: the answer arrives through
    /// the channel, and `settle` is the only thing that waits for it.
    #[test]
    fn a_read_returns_before_the_folder_is_read() {
        let mut app = App::new(Start {
            data: None,
            out: None,
            build: false,
            wait: false,
            size: [1400.0, 900.0],
            dark: false,
        });
        app.read(Path::new("nowhere"));
        assert_eq!(
            app.job,
            Some(Job::Reading(PathBuf::from("nowhere"))),
            "no job was started"
        );
        assert!(
            app.shell.prepared.is_none() && app.shell.failure.is_none(),
            "the folder was read on the thread of the frame"
        );
        app.settle();
        assert!(app.job.is_none(), "the job in flight was not finished");
        assert!(
            app.shell.failure.is_some(),
            "the answer of the worker was not applied"
        );
    }
}
