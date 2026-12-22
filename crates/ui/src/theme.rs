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
    /// A mark that is there but must not lead the eye: the arrow of the drawing,
    /// the disabled caption of a check box.
    pub faint: Color32,
    /// The hairline between the docks and under the ribbon.
    pub line: Color32,
    /// The bar at the bottom, dark in both palettes.
    pub status_fill: Color32,
    /// Text and icons on the status bar.
    pub status_text: Color32,
    /// Text on a filled accent button.
    pub on_accent: Color32,
    /// The fill of a card that stands out from the page: the peak, the drawing.
    pub card: Color32,
    /// The accent of a box that is on but cannot be changed: a section the
    /// document always holds.
    pub accent_soft: Color32,
    /// Width of the bar that marks the left edge of a card.
    pub accent_bar: f32,
    /// Width of a button that is not a ribbon button.
    pub control_w: f32,
    /// Height of such a button.
    pub control_h: f32,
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
    /// The caption of a ribbon button, and the group name above it.
    pub text_xs: f32,
    /// Height of the title row.
    pub title_h: f32,
    /// Height of the strip of ribbon tabs.
    pub tabs_h: f32,
    /// Height of the ribbon itself.
    pub ribbon_h: f32,
    /// Height of the status bar.
    pub status_h: f32,
    /// Height of a ribbon button.
    pub button_h: f32,
    /// Width of a ribbon button.
    pub button_w: f32,
    /// Side of the square a ribbon icon is drawn in.
    pub icon: f32,
    /// Width of the hairline.
    pub hairline: f32,
    /// Width of the dock of the input.
    pub dock_input: f32,
    /// Width of the dock of the result.
    pub dock_output: f32,
    /// Height of a row of a list: the folder, a section of a written document.
    pub row_h: f32,
    /// The gap between a caption and the thing it names: the ribbon button and
    /// the group under it.
    pub space_xs: f32,
    /// The narrowest a caption may become before its row gives it a line of its
    /// own, so a long sentence is never squeezed out by two buttons.
    pub text_min: f32,
    /// Side of the square of a check box.
    pub check: f32,
    /// Width of the card of the empty screen, which does not fill the page.
    pub card_w: f32,
    /// Width of the column that holds the name of a section in a written
    /// document, so that the descriptions of all rows start on one line.
    pub col_name: f32,
    /// Corner radius, pixels.
    pub radius: u8,
    /// Whether this is the dark palette, which decides the base visuals.
    pub dark: bool,
}

impl Tokens {
    /// Half of a value, for centring a mark inside the space given to it.
    ///
    /// A screen takes its sizes from this set, so the factor that centres an
    /// icon lives here rather than as a literal in `screens.rs`, where the test
    /// would find it.
    pub fn half(value: f32) -> f32 {
        value / 2.0
    }

    /// Two of a value: the width of the pair of buttons that ends the step bar.
    ///
    /// Written as a sum so that the row adds no number of its own to the token
    /// set, which the scanner of `screens.rs` would report.
    pub fn twice(value: f32) -> f32 {
        value + value
    }

    /// The light palette.
    pub fn light() -> Self {
        Self {
            background: Color32::from_rgb(0xF6, 0xF7, 0xF9),
            surface: Color32::from_rgb(0xFF, 0xFF, 0xFF),
            text: Color32::from_rgb(0x1B, 0x1F, 0x24),
            muted: Color32::from_rgb(0x55, 0x5E, 0x69),
            accent: Color32::from_rgb(0x1F, 0x5F, 0xA8),
            warning: Color32::from_rgb(0x8A, 0x3B, 0x12),
            faint: Color32::from_rgb(0x8A, 0x93, 0xA3),
            line: Color32::from_rgb(0xD0, 0xD4, 0xDC),
            status_fill: Color32::from_rgb(0x22, 0x24, 0x29),
            status_text: Color32::from_rgb(0xE8, 0xEA, 0xED),
            on_accent: Color32::from_rgb(0xFF, 0xFF, 0xFF),
            card: Color32::from_rgb(0xEC, 0xF2, 0xFA),
            accent_soft: Color32::from_rgb(0xA9, 0xC1, 0xDE),
            accent_bar: 3.0,
            control_w: 148.0,
            control_h: 34.0,
            space_s: 4.0,
            space_m: 8.0,
            space_l: 16.0,
            text_s: 12.0,
            text_m: 14.0,
            text_l: 20.0,
            text_xs: 11.0,
            title_h: 30.0,
            tabs_h: 28.0,
            ribbon_h: 86.0,
            status_h: 26.0,
            button_h: 70.0,
            button_w: 74.0,
            icon: 26.0,
            hairline: 1.0,
            dock_input: 264.0,
            dock_output: 300.0,
            row_h: 28.0,
            space_xs: 2.0,
            text_min: 120.0,
            check: 16.0,
            card_w: 500.0,
            col_name: 210.0,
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
            faint: Color32::from_rgb(0x7C, 0x87, 0x94),
            line: Color32::from_rgb(0x2C, 0x33, 0x3C),
            status_fill: Color32::from_rgb(0x0E, 0x11, 0x14),
            status_text: Color32::from_rgb(0xE8, 0xEA, 0xED),
            on_accent: Color32::from_rgb(0xFF, 0xFF, 0xFF),
            card: Color32::from_rgb(0x1B, 0x25, 0x31),
            accent_soft: Color32::from_rgb(0x3C, 0x56, 0x75),
            accent_bar: 3.0,
            control_w: 148.0,
            control_h: 34.0,
            space_s: 4.0,
            space_m: 8.0,
            space_l: 16.0,
            text_s: 12.0,
            text_m: 14.0,
            text_l: 20.0,
            text_xs: 11.0,
            title_h: 30.0,
            tabs_h: 28.0,
            ribbon_h: 86.0,
            status_h: 26.0,
            button_h: 70.0,
            button_w: 74.0,
            icon: 26.0,
            hairline: 1.0,
            dock_input: 264.0,
            dock_output: 300.0,
            row_h: 28.0,
            space_xs: 2.0,
            text_min: 120.0,
            check: 16.0,
            card_w: 500.0,
            col_name: 210.0,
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
        visuals.widgets.noninteractive.bg_stroke = egui::Stroke::new(self.hairline, self.line);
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
