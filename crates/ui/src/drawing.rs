//! The drawing of the empty screen: a braced frame under three loads, an arrow
//! and one document.
//!
//! It says what the program does before the first word of the invitation is
//! read. The geometry is `docs/design/icons/illustration.json`,
//! drawn in the same document as the icons and committed here for the same
//! reason: the window and the mockup take the numbers from one file. The file
//! names the role of every stroke rather than its colour, because a screen may
//! not hold a colour: the colour comes from the token set.

use egui::{Color32, Painter, Pos2, Rect, Shape, Stroke, Vec2};

use crate::icons::polylines;
use crate::theme::Tokens;

/// The geometry, as the mockup draws it.
const GEOMETRY: &str = include_str!("../../../docs/design/icons/illustration.json");

/// Width of the drawing in its own coordinates.
pub const WIDTH: f32 = 360.0;

/// Height of the drawing in its own coordinates.
pub const HEIGHT: f32 = 120.0;

/// What a stroke is for, which decides its colour.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    /// The ground the frame stands on.
    Line,
    /// The frame and the document.
    Structure,
    /// The three loads.
    Accent,
    /// The arrow from the frame to the document.
    Muted,
}

impl Role {
    /// The colour of the role in this palette.
    pub fn color(self, tokens: &Tokens) -> Color32 {
        match self {
            Role::Line => tokens.line,
            Role::Structure => tokens.muted,
            Role::Accent => tokens.accent,
            Role::Muted => tokens.faint,
        }
    }
}

/// One stroke of the drawing.
#[derive(Debug, Clone, PartialEq)]
pub struct StrokeSpec {
    /// The path, on the grid of the drawing.
    pub path: String,
    /// What the stroke is for.
    pub role: Role,
    /// Its width on that grid.
    pub width: f32,
}

/// The drawing, read once.
#[derive(Debug, Clone, Default)]
pub struct Drawing {
    strokes: Vec<StrokeSpec>,
}

impl Drawing {
    /// Reads the committed geometry.
    pub fn load() -> Self {
        Self {
            strokes: parse(GEOMETRY),
        }
    }

    /// The strokes, in the order they are drawn.
    pub fn strokes(&self) -> &[StrokeSpec] {
        &self.strokes
    }

    /// Draws the drawing inside `rect`, keeping its proportions.
    ///
    /// `rect` is the space the layout gave it; the drawing is centred in it and
    /// never stretched, so the frame stays a frame.
    pub fn draw(&self, painter: &Painter, rect: Rect, tokens: &Tokens) {
        let scale = (rect.width() / WIDTH).min(rect.height() / HEIGHT);
        let size = Vec2::new(WIDTH * scale, HEIGHT * scale);
        let origin = rect.center() - size * 0.5;
        for stroke in &self.strokes {
            let paint = Stroke::new(stroke.width * scale, stroke.role.color(tokens));
            for line in polylines(&stroke.path) {
                let points: Vec<Pos2> = line
                    .iter()
                    .map(|point| origin + Vec2::new(point.x * scale, point.y * scale))
                    .collect();
                if points.len() >= 2 {
                    painter.add(Shape::line(points, paint));
                }
            }
        }
    }
}

/// Reads the list of strokes of the committed file.
fn parse(text: &str) -> Vec<StrokeSpec> {
    let mut strokes = Vec::new();
    for object in text.split('{').skip(1) {
        let Some(path) = quoted(object, "d") else {
            continue;
        };
        let role = match quoted(object, "role").as_deref() {
            Some("line") => Role::Line,
            Some("structure") => Role::Structure,
            Some("accent") => Role::Accent,
            Some("muted") => Role::Muted,
            _ => continue,
        };
        let width = number(object, "width").unwrap_or(1.0);
        strokes.push(StrokeSpec { path, role, width });
    }
    strokes
}

/// The string that follows `"key": "` in one object.
fn quoted(object: &str, key: &str) -> Option<String> {
    let start = object.find(&format!("\"{key}\""))?;
    let rest = object.get(start..)?;
    let open = rest.find("\":")? + 2;
    let rest = rest.get(open..)?;
    let open = rest.find('"')? + 1;
    let rest = rest.get(open..)?;
    let close = rest.find('"')?;
    rest.get(..close).map(str::to_string)
}

/// The number that follows `"key":` in one object.
fn number(object: &str, key: &str) -> Option<f32> {
    let start = object.find(&format!("\"{key}\""))?;
    let rest = object.get(start..)?;
    let rest = rest.get(rest.find(':')? + 1..)?;
    let digits: String = rest
        .trim_start()
        .chars()
        .take_while(|ch| ch.is_ascii_digit() || *ch == '.')
        .collect();
    digits.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::{Drawing, HEIGHT, Role, WIDTH, parse};

    #[test]
    fn the_drawing_holds_the_nine_strokes_of_the_mockup() {
        let drawing = Drawing::load();
        assert_eq!(
            drawing.strokes().len(),
            9,
            "the file and the drawing differ"
        );
        let accents = drawing
            .strokes()
            .iter()
            .filter(|stroke| stroke.role == Role::Accent)
            .count();
        assert_eq!(accents, 3, "three loads, not {accents}");
    }

    #[test]
    fn every_stroke_stays_inside_the_drawing() {
        for stroke in Drawing::load().strokes() {
            for line in crate::icons::polylines(&stroke.path) {
                for point in line {
                    assert!(
                        (0.0..=WIDTH).contains(&point.x) && (0.0..=HEIGHT).contains(&point.y),
                        "{} leaves the drawing at {point:?}",
                        stroke.path
                    );
                }
            }
        }
    }

    #[test]
    fn a_stroke_without_a_role_is_not_drawn() {
        let strokes = parse(r#"[{"d": "M 0 0 L 1 1", "role": "shadow", "width": 2}]"#);
        assert!(strokes.is_empty(), "{strokes:?}");
    }

    #[test]
    fn the_width_of_a_stroke_is_read_as_a_number() {
        let strokes = parse(r#"[{"d": "M 0 0 L 1 1", "role": "accent", "width": 1.6}]"#);
        assert_eq!(strokes.first().map(|stroke| stroke.width), Some(1.6));
    }
}
