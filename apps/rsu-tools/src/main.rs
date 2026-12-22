//! Desktop window of rsu-tools.
//!
//! [`rsu_ui::screens::Action`]; this file is the only place that performs one:
//! it asks the system for a folder, calls `rsu_engine` and puts the answer back
//! into the shell. No step of a run lives here — `prepare` and `write` are the
//!
//! The window opens at 1400 × 900, the size of the mockup, and may be narrowed
//! to 880 × 560. Development arguments exist for the screenshots of the report:
//! `--data <DIR>` reads a folder at start, `--out <DIR>` names the folder of the
//! document, `--build` writes it right after the read, and `--size <W>x<H>`
//! opens the window at another size.

use std::path::{Path, PathBuf};
use std::process::Command;

use eframe::egui;
use rsu_ui::screens::{Action, Shell};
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
                "usage: rsu-tools [--data <DIR>] [--out <DIR>] [--build] [--size <W>x<H>] [--dark]"
            );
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

/// The window: the shell, and what it asked for.
struct App {
    shell: Shell,
    start: Start,
    started: bool,
}

impl App {
    /// The window with the shell of the given start.
    fn new(start: Start) -> Self {
        Self {
            shell: Shell::new(start.dark),
            start,
            started: false,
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

    /// Reads the workbooks of `folder` and puts the answer into the shell.
    ///
    /// A folder that cannot be read is not an error of the window: the engine
    /// refuses it, and the shell shows the refusal in the place of the report,
    /// with the file, the line and what was expected there.
    fn read(&mut self, folder: &Path) {
        self.shell.folder = Some(folder.to_path_buf());
        self.shell.run = None;
        match rsu_engine::prepare(folder) {
            Ok(prepared) => {
                self.shell.prepared = Some(prepared);
                self.shell.failure = None;
            }
            Err(error) => {
                self.shell.prepared = None;
                self.shell.failure = Some(view::failure(&error, Some(folder)));
            }
        }
    }

    /// Writes the document of the sections that are on.
    fn build(&mut self) {
        let Some(prepared) = self.shell.prepared.as_ref() else {
            return;
        };
        let out = self.start.out.as_deref();
        match prepared.write(out, &self.shell.title, &self.shell.sections) {
            Ok(run) => {
                self.shell.run = Some(run);
                self.shell.failure = None;
            }
            Err(error) => {
                self.shell.run = None;
                let folder = self.shell.folder.clone();
                self.shell.failure = Some(view::failure(&error, folder.as_deref()));
            }
        }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        if !self.started {
            self.started = true;
            if let Some(folder) = self.start.data.clone() {
                self.read(&folder);
                if self.start.build {
                    self.build();
                }
            }
        }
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
    let spawned = Command::new("cmd")
        .args(["/C", "start", ""])
        .arg(path)
        .spawn();
    if let Err(error) = spawned {
        eprintln!("rsu-tools: {}: {error}", path.display());
    }
}

/// Shows the folder of the written document in the file manager.
fn reveal(path: &Path) {
    let folder = path.parent().unwrap_or(path);
    let spawned = Command::new("explorer").arg(folder).spawn();
    if let Err(error) = spawned {
        eprintln!("rsu-tools: {}: {error}", folder.display());
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::{Start, size};

    #[test]
    fn the_window_opens_at_the_size_of_the_mockup() {
        let start = Start::parse(std::iter::empty()).unwrap_or_else(|_| Start {
            data: None,
            out: None,
            build: false,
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
}
