//! The two screens of the window.
//!
//! Sizes and colours come from [`Tokens`]; text comes from [`crate::text::t`].
//! The screens hold no engineering logic: they draw what a command returned.

use crate::text::t;
use crate::theme::Tokens;
use egui::{RichText, Ui};

/// Which screen is open.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    /// The RSU report.
    Report,
    /// The split by marks.
    Split,
}

/// State of the window.
#[derive(Debug, Clone, Copy)]
pub struct Shell {
    /// The open screen.
    pub screen: Screen,
    /// Whether the dark palette is on.
    pub dark: bool,
    applied: Option<bool>,
}

impl Default for Shell {
    fn default() -> Self {
        Self {
            screen: Screen::Report,
            dark: false,
            applied: None,
        }
    }
}

impl Shell {
    /// Draws the window: the title row, the tabs and the empty state.
    pub fn show(&mut self, ui: &mut Ui) {
        let tokens = if self.dark {
            Tokens::dark()
        } else {
            Tokens::light()
        };
        if self.applied != Some(self.dark) {
            tokens.apply(ui.ctx());
            self.applied = Some(self.dark);
        }
        egui::Panel::top("title").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.add_space(tokens.space_s);
                ui.label(RichText::new(t("app.title")).size(tokens.text_l).strong());
                ui.add_space(tokens.space_m);
                ui.label(
                    RichText::new(t("app.subtitle"))
                        .size(tokens.text_s)
                        .color(tokens.muted),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let label = if self.dark {
                        t("theme.light")
                    } else {
                        t("theme.dark")
                    };
                    if ui.button(label).clicked() {
                        self.dark = !self.dark;
                    }
                });
            });
            ui.add_space(tokens.space_s);
        });
        egui::CentralPanel::default().show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.selectable_value(&mut self.screen, Screen::Report, t("tab.report"));
                ui.selectable_value(&mut self.screen, Screen::Split, t("tab.split"));
            });
            ui.add_space(tokens.space_l);
            let (title, hint) = match self.screen {
                Screen::Report => (t("report.title"), t("report.hint")),
                Screen::Split => (t("split.title"), t("split.hint")),
            };
            ui.label(RichText::new(title).size(tokens.text_m).strong());
            ui.add_space(tokens.space_s);
            ui.label(RichText::new(hint).size(tokens.text_s).color(tokens.muted));
            ui.add_space(tokens.space_l);
            ui.add_enabled(
                false,
                egui::Button::new(RichText::new(t("action.export")).size(tokens.text_m)),
            );
            ui.add_space(tokens.space_s);
            ui.label(
                RichText::new(t("action.export_blocked"))
                    .size(tokens.text_s)
                    .color(tokens.warning),
            );
        });
    }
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
    use super::decimal_literals;

    #[test]
    fn screens_take_sizes_and_colours_from_the_scale() {
        let source = include_str!("screens.rs");
        let production = source.split("#[cfg(test)]").next().unwrap_or_default();
        let literals = decimal_literals(production);
        assert!(literals.is_empty(), "decimal literals: {literals:?}");
    }

    #[test]
    fn a_planted_literal_is_found() {
        let found = decimal_literals("ui.add_space(12.0);");
        assert_eq!(found, vec!["12.0".to_string()]);
    }
}
