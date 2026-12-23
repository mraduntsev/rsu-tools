//! The shell of the window: title row, ribbon, docks, the report screen and the
//! status bar.
//!
//! Sizes and colours come from [`Tokens`]; text comes from [`crate::text::t`];
//! every number and every heading comes from [`crate::view`], which asks
//! `rsu-core` and the set of sections. The shell holds no engineering: it draws
//! what the engine answered and reports what the reader asked for as an
//! [`Action`], which the application performs.
//!
//! The shell also receives a folder dropped on the window: the path becomes
//! [`Action::Read`], and a file that is not a folder of workbooks is refused by
//! the engine like any other path, so a drop is not a second way of reading.

use std::path::{Path, PathBuf};

use egui::{
    Align, Color32, FontId, Frame, Layout, Rect, Response, RichText, Sense, Stroke, Ui, Vec2,
};

use crate::drawing::Drawing;
use crate::icons::Icons;
use crate::text::t;
use crate::theme::Tokens;
use crate::view::{self, Failure};
use rsu_engine::{Prepared, Run, Section, Sections};

/// What the reader asked the window to do.
///
/// The shell does not perform a run: it answers with one of these, and the
/// application calls the engine and puts the answer back into the shell.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    /// Ask for a folder with the system dialog.
    ChooseFolder,
    /// Read this folder, chosen by a drop or by the dialog.
    Read(PathBuf),
    /// Write the document of the sections that are on.
    Build,
    /// Open the written document.
    Open,
    /// Show the folder of the document in the file manager.
    Reveal,
}

/// What the window is waiting for.
///
/// The window performs no run itself: a job goes to a worker thread and the
/// answer comes back through a channel. The shell shows the job while it lasts,
/// so a reader sees that a second click would start nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Busy {
    /// A folder is being read.
    Reading,
    /// The document is being written.
    Building,
}

/// State of the window.
pub struct Shell {
    /// Whether the dark palette is on.
    pub dark: bool,
    /// The title of the document, which is also the name of its file.
    pub title: String,
    /// The folder that was read.
    pub folder: Option<PathBuf>,
    /// What the read found, before any document exists.
    pub prepared: Option<Prepared>,
    /// The document that was written.
    pub run: Option<Run>,
    /// Why the last run stopped, as the lines the screen prints.
    pub failure: Option<Failure>,
    /// The job in flight, if any.
    pub busy: Option<Busy>,
    /// The sections the document will hold.
    pub sections: Sections,
    /// Whether the docks are drawn.
    pub panels: bool,
    /// The command search of the title row.
    pub search: String,
    /// Whether the window of the program's name is open.
    pub about: bool,
    icons: Icons,
    drawing: Drawing,
    applied: Option<bool>,
}

impl Default for Shell {
    fn default() -> Self {
        Self {
            dark: false,
            title: rsu_engine::DEFAULT_TITLE.to_string(),
            folder: None,
            prepared: None,
            run: None,
            failure: None,
            busy: None,
            sections: Sections::all(),
            panels: true,
            search: String::new(),
            about: false,
            icons: Icons::load(),
            drawing: Drawing::load(),
            applied: None,
        }
    }
}

impl Shell {
    /// The shell of the given palette, with the document of the default title.
    pub fn new(dark: bool) -> Self {
        Self {
            dark,
            ..Self::default()
        }
    }

    /// Whether the last run failed.
    pub fn failed(&self) -> bool {
        self.failure.is_some()
    }

    /// The palette of the current theme.
    pub fn tokens(&self) -> Tokens {
        if self.dark {
            Tokens::dark()
        } else {
            Tokens::light()
        }
    }

    /// Draws the window and answers what the reader asked for, if anything.
    pub fn show(&mut self, ui: &mut Ui) -> Option<Action> {
        let tokens = self.tokens();
        if self.applied != Some(self.dark) {
            tokens.apply(ui.ctx());
            self.applied = Some(self.dark);
        }
        let mut action = self.dropped(ui);

        egui::Panel::bottom("status")
            .exact_size(tokens.status_h)
            .frame(self.bar_frame(&tokens))
            .show(ui, |ui| self.status(ui, &tokens));
        egui::Panel::top("title")
            .exact_size(tokens.title_h)
            .frame(self.row_frame(&tokens))
            .show(ui, |ui| self.title_row(ui, &tokens, &mut action));
        egui::Panel::top("tabs")
            .exact_size(tokens.tabs_h)
            .frame(self.row_frame(&tokens))
            .show(ui, |ui| self.tabs(ui, &tokens));
        egui::Panel::top("ribbon")
            .exact_size(tokens.ribbon_h)
            .frame(self.ribbon_frame(&tokens))
            .show(ui, |ui| self.ribbon(ui, &tokens, &mut action));
        if self.panels {
            egui::Panel::left("input")
                .exact_size(tokens.dock_input)
                .frame(self.dock_frame(&tokens))
                .show(ui, |ui| self.left_dock(ui, &tokens));
            egui::Panel::right("output")
                .exact_size(tokens.dock_output)
                .frame(self.dock_frame(&tokens))
                .show(ui, |ui| self.right_dock(ui, &tokens));
        }
        egui::CentralPanel::default()
            .frame(self.page_frame(&tokens))
            .show(ui, |ui| self.centre(ui, &tokens, &mut action));
        if self.about {
            let mut open = self.about;
            egui::Window::new(t("about.title"))
                .open(&mut open)
                .collapsible(false)
                .resizable(false)
                .show(ui.ctx(), |ui| {
                    ui.label(t("about.line"));
                    ui.add_space(tokens.space_s);
                    ui.label(
                        RichText::new(view::version())
                            .size(tokens.text_s)
                            .color(tokens.muted),
                    );
                });
            self.about = open;
        }
        self.accepted(action)
    }

    /// The action, unless it would start a job while one is in flight.
    ///
    /// The window has one worker: a second read or build during a read would
    /// either queue behind it or race it, so the shell does not answer with one.
    fn accepted(&self, action: Option<Action>) -> Option<Action> {
        match action {
            Some(Action::ChooseFolder | Action::Read(_) | Action::Build) if self.busy.is_some() => {
                None
            }
            other => other,
        }
    }

    /// A folder dropped on the window, read like a chosen one.
    fn dropped(&self, ui: &Ui) -> Option<Action> {
        ui.ctx().input(|input| {
            input
                .raw
                .dropped_files
                .first()
                .map(|file| Action::Read(file.path().to_path_buf()))
        })
    }

    /// A frame of a row of the shell: the surface of a panel.
    fn row_frame(&self, tokens: &Tokens) -> Frame {
        Frame::new()
            .fill(tokens.surface)
            .inner_margin(egui::Margin::symmetric(
                tokens.space_m as i8,
                tokens.space_s as i8,
            ))
    }

    /// A frame of the ribbon.
    ///
    /// The ribbon has no room to spare: 70 of a button, the gap and the caption
    /// of the group are exactly its height, so the vertical margin is zero and
    /// the caption is not cut by the panel below.
    fn ribbon_frame(&self, tokens: &Tokens) -> Frame {
        Frame::new()
            .fill(tokens.surface)
            .inner_margin(egui::Margin::symmetric(tokens.space_m as i8, 0))
    }

    /// A frame of a dock.
    fn dock_frame(&self, tokens: &Tokens) -> Frame {
        Frame::new()
            .fill(tokens.surface)
            .inner_margin(egui::Margin::symmetric(
                tokens.space_m as i8,
                tokens.space_m as i8,
            ))
    }

    /// A frame of the centre.
    fn page_frame(&self, tokens: &Tokens) -> Frame {
        Frame::new()
            .fill(tokens.background)
            .inner_margin(egui::Margin::symmetric(
                tokens.space_l as i8,
                tokens.space_m as i8,
            ))
    }

    /// A frame of the status bar.
    fn bar_frame(&self, tokens: &Tokens) -> Frame {
        Frame::new()
            .fill(tokens.status_fill)
            .inner_margin(egui::Margin::symmetric(tokens.space_m as i8, 0))
    }

    /// The title row: the menu, the help button, the search, the document.
    ///
    /// Every menu of the row performs the action it names; a row of labels that
    /// answers nothing would be a promise the window does not keep. `Правка`
    /// and `Отчёт` are not drawn for that reason: the window edits nothing and
    /// the report is the one screen behind the tab.
    fn title_row(&mut self, ui: &mut Ui, tokens: &Tokens, action: &mut Option<Action>) {
        let folder = self.folder.clone();
        let ready = self.prepared.is_some();
        let built = self.run.is_some();
        ui.horizontal_centered(|ui| {
            let mut theme = None;
            let mut panels = None;
            ui.menu_button(t("menu.file"), |ui| {
                if ui.button(t("action.choose_short")).clicked() {
                    *action = Some(Action::ChooseFolder);
                    ui.close();
                }
                if ui
                    .add_enabled(folder.is_some(), egui::Button::new(t("action.refresh")))
                    .clicked()
                {
                    if let Some(folder) = &folder {
                        *action = Some(Action::Read(folder.clone()));
                    }
                    ui.close();
                }
                ui.separator();
                if ui
                    .add_enabled(ready, egui::Button::new(t("action.build")))
                    .clicked()
                {
                    *action = Some(Action::Build);
                    ui.close();
                }
                if ui
                    .add_enabled(built, egui::Button::new(t("action.open_report")))
                    .clicked()
                {
                    *action = Some(Action::Open);
                    ui.close();
                }
                if ui
                    .add_enabled(built, egui::Button::new(t("action.reveal")))
                    .clicked()
                {
                    *action = Some(Action::Reveal);
                    ui.close();
                }
                ui.separator();
                if ui.button(t("action.quit")).clicked() {
                    ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                    ui.close();
                }
            });
            ui.add_space(tokens.space_s);
            ui.menu_button(t("menu.view"), |ui| {
                if ui
                    .add(egui::Button::new(t("action.theme")).selected(self.dark))
                    .clicked()
                {
                    theme = Some(!self.dark);
                    ui.close();
                }
                if ui
                    .add(egui::Button::new(t("action.panels")).selected(self.panels))
                    .clicked()
                {
                    panels = Some(!self.panels);
                    ui.close();
                }
            });
            ui.add_space(tokens.space_s);
            ui.menu_button(t("menu.help"), |ui| {
                if ui.button(t("about.title")).clicked() {
                    self.about = true;
                    ui.close();
                }
            });
            if let Some(dark) = theme {
                self.dark = dark;
            }
            if let Some(panels) = panels {
                self.panels = panels;
            }
            ui.add_space(tokens.space_m);
            self.mark(ui, tokens, "help", tokens.muted);
            ui.add_space(tokens.space_m);
            ui.add(
                egui::TextEdit::singleline(&mut self.search)
                    .hint_text(t("title.search"))
                    .font(FontId::proportional(tokens.text_s))
                    .text_color(tokens.text)
                    .background_color(tokens.surface)
                    .desired_width(tokens.dock_input),
            );
            let rest = ui.available_width();
            let title = self.document_title();
            ui.allocate_ui_with_layout(
                Vec2::new(rest, tokens.title_h),
                Layout::centered_and_justified(egui::Direction::LeftToRight),
                |ui| {
                    ui.label(
                        RichText::new(title)
                            .size(tokens.text_s)
                            .color(tokens.text)
                            .strong(),
                    );
                },
            );
        });
    }

    /// The document as the title row names it: `Отчёт по РСУ — example`.
    fn document_title(&self) -> String {
        match &self.folder {
            Some(folder) => {
                let name = folder
                    .file_name()
                    .map(|name| name.to_string_lossy().into_owned())
                    .unwrap_or_default();
                format!("{} — {name}", t("title.doc"))
            }
            None => t("title.doc").to_string(),
        }
    }

    /// The strip of ribbon tabs: one page in this version.
    fn tabs(&mut self, ui: &mut Ui, tokens: &Tokens) {
        ui.horizontal_centered(|ui| {
            let response = ui.add(
                egui::Label::new(
                    RichText::new(t("tab.report"))
                        .size(tokens.text_s)
                        .color(tokens.accent)
                        .strong(),
                )
                .sense(Sense::hover()),
            );
            let rect = response.rect;
            ui.painter().hline(
                rect.x_range(),
                rect.bottom() + tokens.space_s,
                Stroke::new(tokens.hairline, tokens.accent),
            );
        });
    }

    /// The ribbon: three groups of large buttons with the group name under them.
    fn ribbon(&mut self, ui: &mut Ui, tokens: &Tokens, action: &mut Option<Action>) {
        let chosen = self.folder.is_some();
        let ready = self.prepared.is_some();
        ui.horizontal_top(|ui| {
            self.group(ui, tokens, t("ribbon.folder"), |ui| {
                if self
                    .button(ui, tokens, t("action.choose"), "folder", true)
                    .clicked()
                {
                    *action = Some(Action::ChooseFolder);
                }
                if self
                    .button(ui, tokens, t("action.refresh"), "refresh", chosen)
                    .clicked()
                    && let Some(folder) = self.folder.clone()
                {
                    *action = Some(Action::Read(folder));
                }
            });
            self.separator(ui, tokens);
            self.group(ui, tokens, t("ribbon.report"), |ui| {
                if self
                    .button(ui, tokens, t("action.build"), "doc", ready)
                    .clicked()
                {
                    *action = Some(Action::Build);
                }
            });
            self.separator(ui, tokens);
            let mut theme = false;
            let mut panels = false;
            self.group(ui, tokens, t("ribbon.view"), |ui| {
                if self
                    .button(ui, tokens, t("action.theme"), "theme", true)
                    .clicked()
                {
                    theme = true;
                }
                if self
                    .button(ui, tokens, t("action.panels"), "panels", true)
                    .clicked()
                {
                    panels = true;
                }
            });
            if theme {
                self.dark = !self.dark;
            }
            if panels {
                self.panels = !self.panels;
            }
        });
    }

    /// One group of the ribbon: its buttons, then its name.
    ///
    /// The caption is painted on the bottom edge of the ribbon rather than added
    /// as a label: the ribbon is 86 tall and the button 70, so the caption has
    /// the 16 that are left, while a label of 11 takes 13 with its descenders
    /// and the row spacing between the button and the label takes three more.
    /// Anchoring the galley to the bottom edge keeps it inside the panel at any
    /// of those heights.
    fn group(&self, ui: &mut Ui, tokens: &Tokens, name: &str, body: impl FnOnce(&mut Ui)) {
        ui.vertical(|ui| {
            ui.horizontal_top(body);
            let galley = ui.painter().layout_no_wrap(
                name.to_owned(),
                FontId::proportional(tokens.text_xs),
                tokens.muted,
            );
            let area = ui.max_rect();
            let corner = egui::pos2(area.left(), area.bottom() - galley.size().y);
            ui.painter().galley(corner, galley, tokens.muted);
        });
    }

    /// The rule between two groups of the ribbon.
    fn separator(&self, ui: &mut Ui, tokens: &Tokens) {
        let (rect, _) = ui.allocate_exact_size(
            Vec2::new(tokens.hairline, tokens.ribbon_h - tokens.space_l),
            Sense::hover(),
        );
        ui.painter().vline(
            rect.center().x,
            rect.y_range(),
            Stroke::new(tokens.hairline, tokens.line),
        );
        ui.add_space(tokens.space_m);
    }

    /// A ribbon button: an icon, a caption of one or two lines, 74 × 70.
    fn button(
        &self,
        ui: &mut Ui,
        tokens: &Tokens,
        caption: &str,
        icon: &str,
        enabled: bool,
    ) -> Response {
        if !self.matches(caption) {
            return ui.allocate_response(Vec2::ZERO, Sense::hover());
        }
        let sense = if enabled {
            Sense::click()
        } else {
            Sense::hover()
        };
        let (rect, response) =
            ui.allocate_exact_size(Vec2::new(tokens.button_w, tokens.button_h), sense);
        let painter = ui.painter();
        if enabled && response.hovered() {
            painter.rect_filled(rect, tokens.radius, tokens.card);
        }
        let color = if enabled { tokens.text } else { tokens.faint };
        let icon_rect = Rect::from_center_size(
            egui::pos2(
                rect.center().x,
                rect.top() + tokens.space_m + Tokens::half(tokens.icon),
            ),
            Vec2::splat(tokens.icon),
        );
        self.icons.draw(painter, icon_rect, icon, color);
        let galley = painter.layout(
            caption.to_string(),
            FontId::proportional(tokens.text_xs),
            color,
            rect.width() - (tokens.space_s + tokens.space_s),
        );
        let at = egui::pos2(
            rect.center().x - Tokens::half(galley.size().x),
            rect.top() + tokens.space_m + tokens.icon + tokens.space_s,
        );
        painter.galley(at, galley, color);
        response
    }

    /// Whether a command survives the search of the title row.
    fn matches(&self, caption: &str) -> bool {
        let search = self.search.trim().to_lowercase();
        search.is_empty() || caption.to_lowercase().contains(&search)
    }

    /// The left dock: what was read, and the file it becomes.
    fn left_dock(&mut self, ui: &mut Ui, tokens: &Tokens) {
        egui::Panel::bottom("exit")
            .exact_size(tokens.button_h + tokens.space_l)
            .frame(Frame::new().fill(tokens.surface))
            .show(ui, |ui| {
                rule(ui, tokens);
                ui.add_space(tokens.space_m);
                heading(ui, tokens, t("dock.output"));
                ui.add_space(tokens.space_s);
                self.file_row(ui, tokens);
            });
        heading(ui, tokens, t("dock.input"));
        ui.add_space(tokens.space_m);
        egui::ScrollArea::vertical()
            .id_salt("input")
            .show(ui, |ui| self.read_list(ui, tokens));
    }

    /// The list of what the read found, or what will appear there.
    fn read_list(&self, ui: &mut Ui, tokens: &Tokens) {
        if let Some(folder) = &self.folder {
            self.folder_row(ui, tokens, folder);
            ui.add_space(tokens.space_s);
        }
        match &self.prepared {
            Some(prepared) => {
                for book in prepared.books() {
                    let (name, counts) = view::book(book);
                    ui.horizontal_top(|ui| {
                        self.mark(ui, tokens, "sheet", tokens.muted);
                        ui.vertical(|ui| {
                            ui.label(RichText::new(name).size(tokens.text_s));
                            ui.label(
                                RichText::new(counts)
                                    .size(tokens.text_xs)
                                    .color(tokens.muted),
                            );
                        });
                    });
                }
                ui.add_space(tokens.space_m);
                rule(ui, tokens);
                ui.add_space(tokens.space_s);
                property(ui, tokens, t("dock.files"), &view::files(prepared));
                property(ui, tokens, t("dock.rows"), &view::rows(prepared));
                property(ui, tokens, t("dock.elements"), &view::elements(prepared));
            }
            None => {
                if self.failed() {
                    ui.label(
                        RichText::new(t("dock.input_failed"))
                            .size(tokens.text_xs)
                            .color(tokens.muted),
                    );
                } else {
                    if self.folder.is_none() {
                        ui.label(RichText::new(t("dock.no_folder")).size(tokens.text_s));
                        ui.add_space(tokens.space_s);
                    }
                    ui.label(
                        RichText::new(t("dock.input_empty"))
                            .size(tokens.text_xs)
                            .color(tokens.muted),
                    );
                }
            }
        }
    }

    /// The folder the read came from, with the mark that it is open.
    ///
    /// The row has a height of its own: `horizontal_centered` would take the
    /// whole height of the list and push every book below the panel.
    fn folder_row(&self, ui: &mut Ui, tokens: &Tokens, folder: &Path) {
        row(ui, tokens.row_h, |ui| {
            self.mark(ui, tokens, "folder", tokens.muted);
            let name = folder
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_else(|| folder.display().to_string());
            ui.add(egui::Label::new(RichText::new(name).size(tokens.text_s).strong()).truncate());
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                self.mark(ui, tokens, "chevron-down", tokens.muted);
            });
        });
    }

    /// The document in the left dock: its name and what it holds.
    fn file_row(&self, ui: &mut Ui, tokens: &Tokens) {
        ui.horizontal_top(|ui| {
            let color = if self.run.is_some() {
                tokens.accent
            } else {
                tokens.muted
            };
            self.mark(ui, tokens, "doc", color);
            ui.vertical(|ui| {
                ui.label(RichText::new(self.document_name()).size(tokens.text_s));
                ui.label(
                    RichText::new(view::file_note(
                        self.run.as_ref(),
                        &self.sections,
                        |section| self.fills(section),
                    ))
                    .size(tokens.text_xs)
                    .color(tokens.muted),
                );
            });
        });
    }

    /// What the set of rows can fill: every section before a read, the prepared
    /// answer after it.
    ///
    /// The window asks this and nothing else about availability, so a section
    /// that the rows cannot fill leaves the count of every label at once.
    fn fills(&self, section: Section) -> bool {
        self.prepared
            .as_ref()
            .is_none_or(|prepared| prepared.available(section))
    }

    /// The name of the document, written or not.
    fn document_name(&self) -> String {
        match &self.run {
            Some(run) => view::name(run),
            None => format!("{}.docx", self.title),
        }
    }

    /// The right dock: the requisites of the report, or the file that was built.
    fn right_dock(&mut self, ui: &mut Ui, tokens: &Tokens) {
        let built = self.run.is_some();
        heading(
            ui,
            tokens,
            if built {
                t("dock.file")
            } else {
                t("dock.report")
            },
        );
        ui.add_space(tokens.space_s);
        egui::ScrollArea::vertical()
            .id_salt("output")
            .show(ui, |ui| {
                if let Some(run) = &self.run {
                    ui.label(RichText::new(view::name(run)).size(tokens.text_m).strong());
                    ui.add_space(tokens.space_s);
                    property(ui, tokens, t("export.folder"), &view::folder_of_run(run));
                    property(ui, tokens, t("file.size"), &view::size(run));
                    property(ui, tokens, t("file.built"), &run.generated);
                    property(
                        ui,
                        tokens,
                        t("file.sections"),
                        &view::held(&self.sections, |section| self.fills(section)),
                    );
                    property(ui, tokens, t("file.tables"), &view::count(run.tables));
                    ui.add_space(tokens.space_m);
                    heading(ui, tokens, t("file.source"));
                    ui.add_space(tokens.space_s);
                    property(ui, tokens, t("dock.files"), &view::count(run.books));
                    property(ui, tokens, t("dock.rows"), &view::count(run.rows));
                    property(ui, tokens, t("dock.elements"), &view::count(run.elements));
                    return;
                }
                heading(ui, tokens, t("req.title"));
                ui.add_space(tokens.space_s);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(t("req.name"))
                            .size(tokens.text_s)
                            .color(tokens.muted),
                    );
                    ui.add(
                        egui::TextEdit::singleline(&mut self.title)
                            .font(FontId::proportional(tokens.text_s))
                            .text_color(tokens.text)
                            .background_color(tokens.surface)
                            .desired_width(ui.available_width()),
                    );
                });
                property(ui, tokens, t("req.time"), &view::time(self.run.as_ref()));
                property(
                    ui,
                    tokens,
                    t("req.files"),
                    &view::files_of(self.prepared.as_ref()),
                );
                property(ui, tokens, t("req.version"), view::version());
                ui.add_space(tokens.space_m);
                heading(ui, tokens, t("params.title"));
                ui.add_space(tokens.space_s);
                property(ui, tokens, t("params.top"), &view::top());
                property(ui, tokens, t("params.decimals"), &view::digits());
                property(ui, tokens, t("params.group"), t("params.all"));
                property(ui, tokens, t("params.elements"), t("params.all"));
                ui.add_space(tokens.space_m);
                heading(ui, tokens, t("export.title"));
                ui.add_space(tokens.space_s);
                property(
                    ui,
                    tokens,
                    t("export.folder"),
                    &view::folder_of(self.prepared.as_ref()),
                );
                property(ui, tokens, t("export.format"), t("export.docx"));
                property(ui, tokens, t("export.sections"), &view::sections_total());
            });
    }

    /// The centre: the drawing, the read, the built document or the refusal.
    fn centre(&mut self, ui: &mut Ui, tokens: &Tokens, action: &mut Option<Action>) {
        let hovering = !ui.ctx().input(|input| input.raw.hovered_files.is_empty());
        let step = self.step_text();
        egui::Panel::bottom("step")
            .exact_size(tokens.button_h + tokens.space_l)
            .frame(Frame::new().fill(tokens.background))
            .show(ui, |ui| {
                rule(ui, tokens);
                ui.add_space(tokens.space_m);
                let buttons = Tokens::twice(tokens.control_w) + tokens.space_s;
                if ui.available_width() - buttons - tokens.space_m < tokens.text_min {
                    // Two buttons of 148 leave no room for the sentence in a
                    // narrow window, so the sentence takes a line of its own
                    // above them instead of being squeezed to nothing.
                    row(ui, tokens.text_m + tokens.space_xs, |ui| {
                        ui.add(
                            egui::Label::new(
                                RichText::new(step).size(tokens.text_s).color(tokens.muted),
                            )
                            .truncate(),
                        );
                    });
                    row(ui, tokens.control_h, |ui| {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            self.step_buttons(ui, tokens, action);
                        });
                    });
                } else {
                    row(ui, tokens.control_h, |ui| {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            self.step_buttons(ui, tokens, action);
                            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(step).size(tokens.text_s).color(tokens.muted),
                                    )
                                    .truncate(),
                                );
                            });
                        });
                    });
                }
            });
        egui::ScrollArea::vertical()
            .id_salt("centre")
            .show(ui, |ui| {
                let Shell {
                    title,
                    prepared,
                    run,
                    failure,
                    sections,
                    drawing,
                    icons,
                    ..
                } = self;
                let document = match run.as_ref() {
                    Some(run) => view::name(run),
                    None => format!("{title}.docx"),
                };
                match (prepared.as_ref(), run.as_ref(), failure.as_ref()) {
                    (_, Some(run), _) => {
                        if let Some(prepared) = prepared.as_ref() {
                            built(ui, tokens, prepared, run, sections, icons, action);
                        }
                    }
                    (Some(prepared), None, _) => {
                        ready(ui, tokens, prepared, sections, &document, icons, action);
                    }
                    (None, None, Some(failure)) => failed(ui, tokens, failure),
                    (None, None, None) => empty(ui, tokens, drawing, action, hovering),
                }
            });
    }

    /// What the step bar says about the place of the reader in the run.
    fn step_text(&self) -> &'static str {
        step_text(
            self.prepared.as_ref(),
            self.run.as_ref(),
            self.failure.is_some(),
            self.busy,
        )
    }

    /// The one primary button of the screen and its neighbour.
    fn step_buttons(&self, ui: &mut Ui, tokens: &Tokens, action: &mut Option<Action>) {
        if self.busy.is_some() {
            // A job is in flight: the button is there so the bar does not move,
            // and it answers nothing until the worker is done.
            ui.add_enabled_ui(false, |ui| {
                if self.run.is_some() {
                    let _ = primary(ui, tokens, t("action.rebuild"));
                } else if self.prepared.is_some() {
                    let _ = primary(ui, tokens, t("action.build"));
                } else {
                    let _ = primary(ui, tokens, t("action.choose_short"));
                }
            });
        } else if self.run.is_some() {
            if secondary(ui, tokens, t("action.rebuild")).clicked() {
                *action = Some(Action::Build);
            }
            if primary(ui, tokens, t("action.open_report")).clicked() {
                *action = Some(Action::Open);
            }
        } else if self.prepared.is_some() {
            if secondary(ui, tokens, t("action.open_folder")).clicked() {
                *action = Some(Action::Reveal);
            }
            if primary(ui, tokens, t("action.build")).clicked() {
                *action = Some(Action::Build);
            }
        } else if primary(ui, tokens, t("action.choose_short")).clicked() {
            *action = Some(Action::ChooseFolder);
        }
    }

    /// The status bar: what the run did, in segments.
    fn status(&self, ui: &mut Ui, tokens: &Tokens) {
        ui.horizontal_centered(|ui| {
            let mark = if self.failed() { "help" } else { "ok" };
            self.mark(ui, tokens, mark, tokens.status_text);
            ui.add_space(tokens.space_s);
            let text = view::status(
                self.prepared.as_ref(),
                self.run.as_ref(),
                self.failed(),
                self.busy,
            );
            ui.label(
                RichText::new(text)
                    .size(tokens.text_s)
                    .color(tokens.status_text),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(
                    RichText::new(view::version())
                        .size(tokens.text_s)
                        .color(tokens.status_text),
                );
                ui.add_space(tokens.space_l);
                ui.label(
                    RichText::new(view::errors(self.failed()))
                        .size(tokens.text_s)
                        .color(tokens.status_text),
                );
            });
        });
    }

    /// Draws an icon of the set in the space of a line.
    fn mark(&self, ui: &mut Ui, tokens: &Tokens, name: &str, color: Color32) {
        let (rect, _) = ui.allocate_exact_size(Vec2::splat(tokens.text_s), Sense::hover());
        self.icons.draw(ui.painter(), rect, name, color);
    }
}

/// The screen before a folder is chosen: the drawing, one sentence, one button
/// and the card of what is read.
fn empty(
    ui: &mut Ui,
    tokens: &Tokens,
    drawing: &Drawing,
    action: &mut Option<Action>,
    hovering: bool,
) {
    ui.add_space(tokens.ribbon_h);
    ui.vertical_centered(|ui| {
        let width = ui.available_width().min(crate::drawing::WIDTH);
        let (rect, _) = ui.allocate_exact_size(
            Vec2::new(
                width,
                width * crate::drawing::HEIGHT / crate::drawing::WIDTH,
            ),
            Sense::hover(),
        );
        drawing.draw(ui.painter(), rect, tokens);
        ui.add_space(tokens.space_l);
        ui.label(
            RichText::new(t("empty.title"))
                .size(tokens.text_l)
                .color(tokens.text)
                .strong(),
        );
        ui.add_space(tokens.space_s);
        ui.label(
            RichText::new(t("empty.sentence"))
                .size(tokens.text_s)
                .color(tokens.muted),
        );
        ui.add_space(tokens.space_l);
        let caption = if hovering {
            t("drop.over")
        } else {
            t("action.choose_short")
        };
        if primary(ui, tokens, caption).clicked() {
            *action = Some(Action::ChooseFolder);
        }
        ui.add_space(tokens.space_l);
        let width = tokens.card_w.min(ui.available_width());
        ui.allocate_ui_with_layout(
            Vec2::new(width, tokens.space_l),
            Layout::top_down(Align::Min),
            |ui| {
                card(ui, tokens, |ui| {
                    ui.set_min_width(width);
                    heading(ui, tokens, t("empty.card"));
                    ui.add_space(tokens.space_s);
                    for key in ["empty.card_columns", "empty.card_sheet", "empty.card_marks"] {
                        ui.label(
                            RichText::new(format!("· {}", t(key)))
                                .size(tokens.text_s)
                                .color(tokens.muted),
                        );
                    }
                });
            },
        );
    });
}

/// The screen of a successful read: the peak, the sections and the result.
fn ready(
    ui: &mut Ui,
    tokens: &Tokens,
    prepared: &Prepared,
    sections: &mut Sections,
    document: &str,
    icons: &Icons,
    action: &mut Option<Action>,
) {
    row(ui, tokens.text_m + tokens.space_m, |ui| {
        ui.label(
            RichText::new(t("title.doc"))
                .size(tokens.text_m)
                .color(tokens.text)
                .strong(),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(
                RichText::new(view::sections(sections, |section| {
                    prepared.available(section)
                }))
                .size(tokens.text_s)
                .color(tokens.muted),
            );
        });
    });
    ui.label(
        RichText::new(view::totals(prepared))
            .size(tokens.text_s)
            .color(tokens.muted),
    );
    ui.add_space(tokens.space_m);
    if let Some(peak) = prepared.peak() {
        peak_card(ui, tokens, peak);
        ui.add_space(tokens.space_m);
    }
    heading(ui, tokens, t("report.sections"));
    ui.add_space(tokens.space_s);
    for section in Section::ALL {
        section_row(ui, tokens, prepared, sections, section, icons);
    }
    ui.add_space(tokens.space_m);
    heading(ui, tokens, t("report.result"));
    ui.add_space(tokens.space_s);
    row(ui, tokens.control_h, |ui| {
        let (icon, _) = ui.allocate_exact_size(Vec2::splat(tokens.icon), Sense::hover());
        icons.draw(ui.painter(), icon, "doc", tokens.muted);
        ui.vertical(|ui| {
            ui.label(RichText::new(document).size(tokens.text_s));
            ui.label(
                RichText::new(view::planned(sections, |section| {
                    prepared.available(section)
                }))
                .size(tokens.text_xs)
                .color(tokens.muted),
            );
        });
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(
                RichText::new(t("dock.not_built"))
                    .size(tokens.text_s)
                    .color(tokens.muted),
            );
        });
    });
    ui.add_space(tokens.space_s);
    ui.label(
        RichText::new(t("report.by_element"))
            .size(tokens.text_xs)
            .color(tokens.muted),
    );
    let _ = action;
}

/// What the step bar says about the place of the reader in the run.
fn step_text(
    prepared: Option<&Prepared>,
    run: Option<&Run>,
    failed: bool,
    busy: Option<Busy>,
) -> &'static str {
    match busy {
        Some(Busy::Reading) => return t("step.reading"),
        Some(Busy::Building) => return t("step.building"),
        None => {}
    }
    if run.is_some() {
        t("step.built")
    } else if prepared.is_some() {
        t("step.ready")
    } else if failed {
        t("step.failed")
    } else {
        t("step.empty")
    }
}

/// The card of the peak: the force, the element, the workbook and the margin.
fn peak_card(ui: &mut Ui, tokens: &Tokens, peak: &rsu_engine::Peak) {
    let card = Frame::new()
        .fill(tokens.card)
        .inner_margin(egui::Margin::symmetric(
            tokens.space_m as i8,
            tokens.space_s as i8,
        ))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            heading(ui, tokens, &view::peak_title(peak));
            ui.add_space(tokens.space_s);
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new(view::peak(peak))
                        .size(tokens.text_l)
                        .color(tokens.text)
                        .strong(),
                );
                ui.label(
                    RichText::new(format!(
                        "{} {} · {}",
                        t("report.element"),
                        view::count(peak.element as usize),
                        peak.book
                    ))
                    .size(tokens.text_s)
                    .color(tokens.text),
                );
            });
            if let Some(margin) = view::margin(peak) {
                ui.add_space(tokens.space_s);
                ui.label(
                    RichText::new(margin)
                        .size(tokens.text_s)
                        .color(tokens.muted),
                );
            }
        });
    let rect = card.response.rect;
    ui.painter().rect_filled(
        Rect::from_min_size(rect.min, Vec2::new(tokens.accent_bar, rect.height())),
        0,
        tokens.accent,
    );
}

/// One row of the list of sections: a check box, the name and what it holds.
fn section_row(
    ui: &mut Ui,
    tokens: &Tokens,
    prepared: &Prepared,
    sections: &mut Sections,
    section: Section,
    icons: &Icons,
) {
    let available = prepared.available(section);
    let mut on = available && sections.holds(section);
    let editable = available && !section.always();
    ui.horizontal_top(|ui| {
        if check_box(ui, tokens, icons, on, editable).clicked() {
            on = !on;
            *sections = if on {
                sections.with(section)
            } else {
                sections.without(section)
            };
        }
        ui.vertical(|ui| {
            let color = if available { tokens.text } else { tokens.faint };
            ui.label(
                RichText::new(section.name())
                    .size(tokens.text_s)
                    .color(color)
                    .strong(),
            );
            ui.label(
                RichText::new(section.about())
                    .size(tokens.text_xs)
                    .color(tokens.muted),
            );
        });
    });
    rule(ui, tokens);
}

/// A check box of the set of sections: filled when the document holds the
/// section, outlined when it does not, and softer when the reader cannot
/// change it.
fn check_box(ui: &mut Ui, tokens: &Tokens, icons: &Icons, on: bool, enabled: bool) -> Response {
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(tokens.check), sense);
    let (fill, stroke) = match (on, enabled) {
        (true, true) => (tokens.accent, Stroke::NONE),
        (true, false) => (tokens.accent_soft, Stroke::NONE),
        (false, _) => (tokens.surface, Stroke::new(tokens.hairline, tokens.line)),
    };
    ui.painter()
        .rect(rect, tokens.radius, fill, stroke, egui::StrokeKind::Inside);
    if on {
        let tick = Rect::from_center_size(rect.center(), Vec2::splat(tokens.text_s));
        icons.draw(ui.painter(), tick, "ok", tokens.on_accent);
    }
    if enabled && response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response
}

/// The screen of a written document: the file, what is inside it and the two
/// actions of the file.
fn built(
    ui: &mut Ui,
    tokens: &Tokens,
    prepared: &Prepared,
    run: &Run,
    sections: &Sections,
    icons: &Icons,
    action: &mut Option<Action>,
) {
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(t("status.built"))
                .size(tokens.text_m)
                .color(tokens.text)
                .strong(),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(
                RichText::new(view::totals(prepared))
                    .size(tokens.text_s)
                    .color(tokens.muted),
            );
        });
    });
    ui.add_space(tokens.space_m);
    let card = Frame::new()
        .fill(tokens.card)
        .inner_margin(egui::Margin::symmetric(
            tokens.space_m as i8,
            tokens.space_s as i8,
        ))
        .show(ui, |ui| {
            row(ui, tokens.button_h, |ui| {
                let (icon, _) = ui.allocate_exact_size(Vec2::splat(tokens.icon), Sense::hover());
                icons.draw(ui.painter(), icon, "doc", tokens.accent);
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new(view::name(run))
                            .size(tokens.text_m)
                            .color(tokens.text)
                            .strong(),
                    );
                    ui.label(
                        RichText::new(view::built(run, sections, |section| {
                            prepared.available(section)
                        }))
                        .size(tokens.text_s)
                        .color(tokens.muted),
                    );
                    ui.label(
                        RichText::new(view::folder_of_run(run))
                            .size(tokens.text_xs)
                            .color(tokens.muted),
                    );
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if secondary(ui, tokens, t("action.reveal")).clicked() {
                        *action = Some(Action::Reveal);
                    }
                });
            });
        });
    let rect = card.response.rect;
    ui.painter().rect_filled(
        Rect::from_min_size(rect.min, Vec2::new(tokens.accent_bar, rect.height())),
        0,
        tokens.accent,
    );
    ui.add_space(tokens.space_m);
    heading(ui, tokens, t("report.inside"));
    ui.add_space(tokens.space_s);
    for section in Section::ALL {
        row(ui, tokens.row_h, |ui| {
            ui.allocate_ui_with_layout(
                Vec2::new(tokens.col_name, tokens.row_h),
                Layout::left_to_right(Align::Center),
                |ui| {
                    ui.set_min_width(tokens.col_name);
                    ui.add(
                        egui::Label::new(
                            RichText::new(section.name())
                                .size(tokens.text_s)
                                .color(tokens.text)
                                .strong(),
                        )
                        .truncate(),
                    );
                },
            );
            ui.add(
                egui::Label::new(
                    RichText::new(section.about())
                        .size(tokens.text_xs)
                        .color(tokens.muted),
                )
                .truncate(),
            );
        });
        rule(ui, tokens);
    }
    ui.add_space(tokens.space_m);
    ui.label(
        RichText::new(t("report.by_element"))
            .size(tokens.text_xs)
            .color(tokens.muted),
    );
}

/// The screen of a refused read: the path, the file, the line and what was
/// expected there.
fn failed(ui: &mut Ui, tokens: &Tokens, failure: &Failure) {
    ui.label(
        RichText::new(&failure.title)
            .size(tokens.text_m)
            .color(tokens.warning)
            .strong(),
    );
    ui.add_space(tokens.space_m);
    for (label, value) in &failure.lines {
        ui.horizontal_top(|ui| {
            ui.label(RichText::new(label).size(tokens.text_s).color(tokens.muted));
            ui.label(RichText::new(value).size(tokens.text_s).color(tokens.text));
        });
    }
}

/// A heading of a block, in the small caps of the catalogue.
fn heading(ui: &mut Ui, tokens: &Tokens, text: &str) {
    ui.label(
        RichText::new(text)
            .size(tokens.text_xs)
            .color(tokens.muted)
            .strong(),
    );
}

/// A line of a dock: the label on the left, the value on the right.
fn property(ui: &mut Ui, tokens: &Tokens, label: &str, value: &str) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(label).size(tokens.text_s).color(tokens.muted));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(RichText::new(value).size(tokens.text_s).color(tokens.text));
        });
    });
}

/// A row of a page or a list: the full width and a height from the scale.
///
/// A right-aligned neighbour inside a row without a height of its own asks for
/// the whole height of the page and centres itself in it, which is how a card
/// of three lines once filled the screen. The height comes from [`Tokens`], so
/// the row is as tall as the design says and no taller.
fn row<R>(ui: &mut Ui, height: f32, body: impl FnOnce(&mut Ui) -> R) -> R {
    ui.allocate_ui_with_layout(
        Vec2::new(ui.available_width(), height),
        Layout::left_to_right(Align::Center),
        body,
    )
    .inner
}

/// The hairline that joins two rows.
fn rule(ui: &mut Ui, tokens: &Tokens) {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, tokens.hairline), Sense::hover());
    ui.painter().hline(
        rect.x_range(),
        rect.center().y,
        Stroke::new(tokens.hairline, tokens.line),
    );
}

/// A block of the page that stands on its own: the card of the empty screen.
fn card(ui: &mut Ui, tokens: &Tokens, body: impl FnOnce(&mut Ui)) {
    Frame::new()
        .fill(tokens.surface)
        .stroke(Stroke::new(tokens.hairline, tokens.line))
        .corner_radius(tokens.radius)
        .inner_margin(egui::Margin::symmetric(
            tokens.space_m as i8,
            tokens.space_s as i8,
        ))
        .show(ui, |ui| {
            body(ui);
        });
}

/// The one primary button of the screen.
fn primary(ui: &mut Ui, tokens: &Tokens, text: &str) -> Response {
    ui.add(
        egui::Button::new(
            RichText::new(text)
                .size(tokens.text_s)
                .color(tokens.on_accent),
        )
        .fill(tokens.accent)
        .corner_radius(tokens.radius)
        .min_size(Vec2::new(tokens.control_w, tokens.control_h)),
    )
}

/// A button next to the primary one.
fn secondary(ui: &mut Ui, tokens: &Tokens, text: &str) -> Response {
    ui.add(
        egui::Button::new(
            RichText::new(text.to_string())
                .size(tokens.text_s)
                .color(tokens.text),
        )
        .fill(tokens.surface)
        .corner_radius(tokens.radius)
        .min_size(Vec2::new(tokens.control_w, tokens.control_h)),
    )
}

/// Finds decimal literals in a source text.
///
/// A screen must take a size or a gap from [`Tokens`], so a number written
/// with a decimal point is a defect the test below reports with its value.
pub fn decimal_literals(source: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut token = String::new();
    let mut state = 0u8;
    for ch in source.chars() {
        match state {
            0 => {
                if ch.is_ascii_digit() {
                    token.clear();
                    token.push(ch);
                    state = 1;
                }
            }
            1 => {
                if ch.is_ascii_digit() {
                    token.push(ch);
                } else if ch == '.' {
                    token.push(ch);
                    state = 2;
                } else {
                    state = 0;
                }
            }
            2 => {
                if ch.is_ascii_digit() {
                    token.push(ch);
                    state = 3;
                } else {
                    state = 0;
                }
            }
            _ => {
                if ch.is_ascii_digit() {
                    token.push(ch);
                } else {
                    found.push(token.clone());
                    state = 0;
                }
            }
        }
    }
    if state == 3 {
        found.push(token);
    }
    found
}

#[cfg(test)]
mod tests {
    use super::{Action, Busy, Shell, decimal_literals};
    use std::path::PathBuf;

    #[test]
    fn screens_take_sizes_and_colours_from_the_scale() {
        for source in [include_str!("screens.rs"), include_str!("view.rs")] {
            let production = code_only(source);
            let literals = decimal_literals(&production);
            assert!(literals.is_empty(), "decimal literals: {literals:?}");
        }
    }

    /// The production code of a file: without the tests and without comments.
    ///
    /// A comment holds an example — `собран 21.12.2026 14:32` — and an example
    /// is not a size the window uses, so the line is cut at its `//`.
    fn code_only(source: &str) -> String {
        source
            .split("#[cfg(test)]")
            .next()
            .unwrap_or_default()
            .lines()
            .map(|line| line.split("//").next().unwrap_or_default())
            .collect::<Vec<_>>()
            .join("\n")
    }

    #[test]
    fn a_planted_literal_is_found() {
        let found = decimal_literals("ui.add_space(12.0);");
        assert_eq!(found, vec!["12.0".to_string()]);
    }

    /// One act, one button: the step bar opens the document and the menu does,
    /// and no third place does. Three buttons for one file is what the first
    /// build of the screen had.
    #[test]
    fn the_document_is_opened_from_the_step_bar_and_the_menu() {
        let production = code_only(include_str!("screens.rs"));
        let openings = production.matches("Action::Open").count();
        assert_eq!(
            openings, 2,
            "the production code opens the document {openings} times"
        );
    }

    #[test]
    fn the_window_opens_on_the_report_with_no_folder() {
        let shell = Shell::default();
        assert!(shell.prepared.is_none());
        assert!(shell.run.is_none());
        assert!(!shell.failed());
        assert!(shell.panels, "the docks are open when the window opens");
        assert_eq!(
            shell.step_text(),
            "Шаг 1 из 2 · выберите папку с выгрузками"
        );
    }

    #[test]
    fn the_document_name_carries_the_title_before_a_build() {
        let mut shell = Shell::default();
        shell.title = "экстремумы_РСУ".to_string();
        assert_eq!(shell.document_name(), "экстремумы_РСУ.docx");
    }

    #[test]
    fn the_search_of_the_title_row_keeps_a_command_it_matches() {
        let mut shell = Shell::default();
        assert!(shell.matches("Собрать DOCX"));
        shell.search = "собр".to_string();
        assert!(shell.matches("Собрать DOCX"));
        assert!(!shell.matches("Открыть"));
    }

    /// While a job is in flight the bar says what the window is doing, and the
    /// action that would start a second job is dropped.
    #[test]
    fn a_job_in_flight_names_itself_and_answers_no_action() {
        let mut shell = Shell::default();
        shell.busy = Some(Busy::Reading);
        assert_eq!(shell.step_text(), "Шаг 1 из 2 · чтение выгрузок");
        assert_eq!(shell.accepted(Some(Action::Read(PathBuf::from("d")))), None);
        assert_eq!(shell.accepted(Some(Action::Build)), None);
        assert_eq!(shell.accepted(Some(Action::ChooseFolder)), None);
        assert_eq!(
            shell.accepted(Some(Action::Open)),
            Some(Action::Open),
            "a job in flight does not close a document that is already written"
        );
        shell.busy = Some(Busy::Building);
        assert_eq!(shell.step_text(), "Шаг 2 из 2 · запись отчёта");
    }
}
