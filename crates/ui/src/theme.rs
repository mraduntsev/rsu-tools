//! Colours, spacing and text sizes of the window.
//!
//! A screen never writes a size or a colour as a number: it takes a token from
//! here. The test at the bottom of `screens.rs` fails on a decimal literal, so
//! the rule survives a hurried change.

use egui::Color32;

/// Colours and metrics of the interface.
#[derive(Debug, Clone, Copy)]
pub struct Tokens {
    /// Page background.
    pub background: Color32,
    /// Panels and fields.
    pub surface: Color32,
    /// Body text.
    pub text: Color32,
    /// Secondary text.
    pub muted: Color32,
    /// Selection and links.
    pub accent: Color32,
    /// A state the reader must notice.
    pub warning: Color32,
    /// Gap between a label and its neighbour.
    pub space_s: f32,
    /// Gap between groups.
    pub space_m: f32,
    /// Gap between sections.
    pub space_l: f32,
    /// Secondary text size.
    pub text_s: f32,
    /// Body text size.
    pub text_m: f32,
    /// Title size.
    pub text_l: f32,
    /// Corner radius, pixels.
    pub radius: u8,
    /// Whether this is the dark palette, which decides the base visuals.
    pub dark: bool,
}

impl Tokens {
    /// The light palette.
    pub fn light() -> Self {
        Self {
            background: Color32::from_rgb(0xF6, 0xF7, 0xF9),
            surface: Color32::from_rgb(0xFF, 0xFF, 0xFF),
            text: Color32::from_rgb(0x1B, 0x1F, 0x24),
            muted: Color32::from_rgb(0x55, 0x5E, 0x69),
            accent: Color32::from_rgb(0x1F, 0x5F, 0xA8),
            warning: Color32::from_rgb(0x8A, 0x3B, 0x12),
            space_s: 4.0,
            space_m: 8.0,
            space_l: 16.0,
            text_s: 12.0,
            text_m: 14.0,
            text_l: 20.0,
            radius: 4,
            dark: false,
        }
    }

    /// The dark palette.
    pub fn dark() -> Self {
        Self {
            background: Color32::from_rgb(0x14, 0x18, 0x1C),
            surface: Color32::from_rgb(0x1D, 0x22, 0x28),
            text: Color32::from_rgb(0xE8, 0xEA, 0xED),
            muted: Color32::from_rgb(0xA6, 0xAE, 0xB8),
            accent: Color32::from_rgb(0x7A, 0xB0, 0xEE),
            warning: Color32::from_rgb(0xE8, 0xA1, 0x7A),
            space_s: 4.0,
            space_m: 8.0,
            space_l: 16.0,
            text_s: 12.0,
            text_m: 14.0,
            text_l: 20.0,
            radius: 4,
            dark: true,
        }
    }

    /// Applies the palette to a context.
    pub fn apply(&self, ctx: &egui::Context) {
        let mut visuals = if self.dark {
            egui::Visuals::dark()
        } else {
            egui::Visuals::light()
        };
        visuals.panel_fill = self.background;
        visuals.window_fill = self.surface;
        visuals.extreme_bg_color = self.surface;
        visuals.override_text_color = Some(self.text);
        visuals.hyperlink_color = self.accent;
        visuals.selection.bg_fill = self.accent;
        visuals.widgets.inactive.bg_fill = self.surface;
        visuals.widgets.hovered.bg_fill = self.surface;
        visuals.widgets.active.bg_fill = self.surface;
        visuals.widgets.noninteractive.bg_fill = self.background;
        ctx.set_visuals(visuals);
        ctx.all_styles_mut(|style| {
            style.spacing.item_spacing = egui::vec2(self.space_s, self.space_s);
            style.spacing.button_padding = egui::vec2(self.space_m, self.space_s);
        });
    }
}

/// WCAG contrast ratio of two colours, from 1 to 21.
pub fn contrast_ratio(first: Color32, second: Color32) -> f32 {
    let a = luminance(first);
    let b = luminance(second);
    let (light, dark) = if a > b { (a, b) } else { (b, a) };
    (light + 0.05) / (dark + 0.05)
}

fn luminance(color: Color32) -> f32 {
    fn channel(value: u8) -> f32 {
        let value = f32::from(value) / 255.0;
        if value <= 0.03928 {
            value / 12.92
        } else {
            ((value + 0.055) / 1.055).powf(2.4)
        }
    }
    0.2126 * channel(color.r()) + 0.7152 * channel(color.g()) + 0.0722 * channel(color.b())
}

#[cfg(test)]
mod tests {
    use super::{Tokens, contrast_ratio};

    #[test]
    fn body_text_is_readable_on_the_page() {
        for tokens in [Tokens::light(), Tokens::dark()] {
            let ratio = contrast_ratio(tokens.text, tokens.background);
            assert!(ratio >= 4.5, "body text contrast {ratio}");
            let muted = contrast_ratio(tokens.muted, tokens.background);
            assert!(muted >= 4.5, "secondary text contrast {muted}");
        }
    }

    #[test]
    fn the_accent_stays_visible_on_the_page() {
        for tokens in [Tokens::light(), Tokens::dark()] {
            let ratio = contrast_ratio(tokens.accent, tokens.background);
            assert!(ratio >= 3.0, "accent contrast {ratio}");
        }
    }
}
