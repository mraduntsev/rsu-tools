//! The icon set: the geometry of `docs/design/icons/icons.json`, drawn by the
//! window.
//!
//! One set, drawn on a 24 pt grid with a 2 pt stroke. The
//! file is committed and read here with `include_str!`, so the picture in the
//! window and the picture in the mockup come from the same numbers: a reference
//! into `.artifacts/` would be a picture nobody can rebuild.
//!
//! The file is a flat object of `name: path` pairs. The parser below reads that
//! one shape and nothing else; a richer file would ask for a JSON crate, and
//! this set does not need one.

use egui::{Color32, Painter, Pos2, Rect, Shape, Stroke, Vec2};

/// The geometry of the set.
const GEOMETRY: &str = include_str!("../../../docs/design/icons/icons.json");

/// The side of the grid the paths are drawn on.
const GRID: f32 = 24.0;

/// The width of the stroke on that grid.
const STROKE: f32 = 2.0;

/// Points of a curve that is not a straight line.
const CURVE_STEPS: usize = 12;

/// The icons the shell draws, by name.
///
/// A name here without a path in [`GEOMETRY`] is a test failure: the shell asks
/// for an icon and gets nothing, which is a hole in the window rather than a
/// missing decoration.
pub const SHELL: [&str; 14] = [
    "folder",
    "refresh",
    "doc",
    "sheet",
    "open",
    "theme",
    "panels",
    "search",
    "help",
    "check",
    "chevron-down",
    "chevron-right",
    "chevron-up",
    "ok",
];

/// The set of paths, read once.
#[derive(Debug, Clone, Default)]
pub struct Icons {
    entries: Vec<(String, String)>,
}

impl Icons {
    /// Reads the committed geometry.
    pub fn load() -> Self {
        Self {
            entries: parse(GEOMETRY),
        }
    }

    /// The path of `name`, when the set holds it.
    pub fn path(&self, name: &str) -> Option<&str> {
        self.entries
            .iter()
            .find(|(known, _)| known == name)
            .map(|(_, path)| path.as_str())
    }

    /// How many icons the set holds.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether the set is empty, which only a broken file is.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Draws `name` inside `rect`, in `color`.
    ///
    /// Answers whether the set held the name. A missing icon draws nothing and
    /// says so, rather than drawing a box that looks like a decision.
    pub fn draw(&self, painter: &Painter, rect: Rect, name: &str, color: Color32) -> bool {
        let Some(path) = self.path(name) else {
            return false;
        };
        let side = rect.width().min(rect.height());
        let scale = side / GRID;
        let stroke = Stroke::new(scale * STROKE, color);
        for line in polylines(path) {
            let points: Vec<Pos2> = line
                .iter()
                .map(|point| rect.min + Vec2::new(point.x * scale, point.y * scale))
                .collect();
            if points.len() >= 2 {
                painter.add(Shape::line(points, stroke));
            }
        }
        true
    }
}

/// Reads the flat object of the committed file.
///
/// The file holds nothing but quoted pairs, so the quotes are the separators:
/// the text between the first and the second quote is a name, between the third
/// and the fourth its path, and so on.
fn parse(text: &str) -> Vec<(String, String)> {
    let mut quoted = text.split('"');
    let mut entries = Vec::new();
    quoted.next();
    while let (Some(key), Some(_colon), Some(value)) = (quoted.next(), quoted.next(), quoted.next())
    {
        entries.push((key.to_string(), value.to_string()));
        if quoted.next().is_none() {
            break;
        }
    }
    entries
}

/// One drawing command of the path.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Command {
    Move(Pos2),
    Line(Pos2),
    Horizontal(f32),
    Vertical(f32),
    Cubic(Pos2, Pos2, Pos2),
    Arc {
        to: Pos2,
        radius: f32,
        large: bool,
        sweep: bool,
    },
    Close,
}

/// The polylines of one path, in the coordinates of the grid.
pub(crate) fn polylines(path: &str) -> Vec<Vec<Pos2>> {
    let mut lines: Vec<Vec<Pos2>> = Vec::new();
    let mut current: Vec<Pos2> = Vec::new();
    let mut at = Pos2::ZERO;
    let mut start = Pos2::ZERO;
    for command in commands(path) {
        match command {
            Command::Move(to) => {
                if current.len() >= 2 {
                    lines.push(std::mem::take(&mut current));
                } else {
                    current.clear();
                }
                current.push(to);
                at = to;
                start = to;
            }
            Command::Line(to) => {
                current.push(to);
                at = to;
            }
            Command::Horizontal(x) => {
                at = Pos2::new(x, at.y);
                current.push(at);
            }
            Command::Vertical(y) => {
                at = Pos2::new(at.x, y);
                current.push(at);
            }
            Command::Cubic(first, second, to) => {
                for step in 1..=CURVE_STEPS {
                    let t = step as f32 / CURVE_STEPS as f32;
                    current.push(cubic(at, first, second, to, t));
                }
                at = to;
            }
            Command::Arc {
                to,
                radius,
                large,
                sweep,
            } => {
                arc(at, to, radius, large, sweep, &mut current);
                at = to;
            }
            Command::Close => {
                current.push(start);
                at = start;
            }
        }
    }
    if current.len() >= 2 {
        lines.push(current);
    }
    lines
}

/// A point of a cubic curve.
fn cubic(from: Pos2, first: Pos2, second: Pos2, to: Pos2, t: f32) -> Pos2 {
    let rest = 1.0 - t;
    let a = rest * rest * rest;
    let b = 3.0 * rest * rest * t;
    let c = 3.0 * rest * t * t;
    let d = t * t * t;
    Pos2::new(
        a * from.x + b * first.x + c * second.x + d * to.x,
        a * from.y + b * first.y + c * second.y + d * to.y,
    )
}

/// Appends the points of a circular arc.
///
/// The set holds only circles (`rx` equals `ry` in every arc of the file), so
/// the centre is found from the chord and the radius rather than from the
/// general elliptical form of the SVG specification.
fn arc(from: Pos2, to: Pos2, radius: f32, large: bool, sweep: bool, out: &mut Vec<Pos2>) {
    let chord = to - from;
    let length = chord.length();
    if length == 0.0 || radius <= 0.0 {
        out.push(to);
        return;
    }
    let half = length / 2.0;
    let radius = radius.max(half);
    let middle = from + chord * 0.5;
    let height = (radius * radius - half * half).max(0.0).sqrt();
    let normal = Vec2::new(-chord.y / length, chord.x / length);
    let sign = if large == sweep { -1.0 } else { 1.0 };
    let centre = middle + normal * height * sign;
    let begin = angle(centre, from);
    let end = angle(centre, to);
    let mut turn = end - begin;
    if sweep && turn < 0.0 {
        turn += std::f32::consts::TAU;
    } else if !sweep && turn > 0.0 {
        turn -= std::f32::consts::TAU;
    }
    for step in 1..=CURVE_STEPS {
        let t = step as f32 / CURVE_STEPS as f32;
        let angle = begin + turn * t;
        out.push(Pos2::new(
            centre.x + radius * angle.cos(),
            centre.y + radius * angle.sin(),
        ));
    }
}

/// The angle of `point` around `centre`.
fn angle(centre: Pos2, point: Pos2) -> f32 {
    (point.y - centre.y).atan2(point.x - centre.x)
}

/// The commands of a path, read one after another.
fn commands(path: &str) -> Vec<Command> {
    let mut tokens = Tokens::new(path);
    let mut commands = Vec::new();
    let mut letter = None;
    loop {
        if let Some(next) = tokens.letter() {
            letter = Some(next);
        }
        let Some(command) = letter else {
            break;
        };
        let command = match command {
            'M' => match (tokens.number(), tokens.number()) {
                (Some(x), Some(y)) => Command::Move(Pos2::new(x, y)),
                _ => break,
            },
            'L' => match (tokens.number(), tokens.number()) {
                (Some(x), Some(y)) => Command::Line(Pos2::new(x, y)),
                _ => break,
            },
            'H' => match tokens.number() {
                Some(x) => Command::Horizontal(x),
                None => break,
            },
            'V' => match tokens.number() {
                Some(y) => Command::Vertical(y),
                None => break,
            },
            'C' => match (
                tokens.number(),
                tokens.number(),
                tokens.number(),
                tokens.number(),
                tokens.number(),
                tokens.number(),
            ) {
                (Some(x1), Some(y1), Some(x2), Some(y2), Some(x), Some(y)) => {
                    Command::Cubic(Pos2::new(x1, y1), Pos2::new(x2, y2), Pos2::new(x, y))
                }
                _ => break,
            },
            'A' => match (
                tokens.number(),
                tokens.number(),
                tokens.number(),
                tokens.number(),
                tokens.number(),
                tokens.number(),
                tokens.number(),
            ) {
                (
                    Some(radius_x),
                    Some(_radius_y),
                    Some(_rotation),
                    Some(large),
                    Some(sweep),
                    Some(x),
                    Some(y),
                ) => Command::Arc {
                    to: Pos2::new(x, y),
                    radius: radius_x,
                    large: large != 0.0,
                    sweep: sweep != 0.0,
                },
                _ => break,
            },
            'Z' => Command::Close,
            _ => break,
        };
        commands.push(command);
        if tokens.done() {
            break;
        }
    }
    commands
}

/// The letters and numbers of a path.
struct Tokens {
    chars: Vec<char>,
    at: usize,
}

impl Tokens {
    fn new(path: &str) -> Self {
        Self {
            chars: path.chars().collect(),
            at: 0,
        }
    }

    fn peek(&self) -> Option<char> {
        self.chars.get(self.at).copied()
    }

    fn done(&self) -> bool {
        self.peek().is_none()
    }

    /// The next letter that starts a command, skipping spaces.
    fn letter(&mut self) -> Option<char> {
        while let Some(ch) = self.peek() {
            if ch.is_ascii_alphabetic() {
                self.at += 1;
                return Some(ch);
            }
            if ch.is_whitespace() || ch == ',' {
                self.at += 1;
                continue;
            }
            return None;
        }
        None
    }

    /// The next number, skipping spaces and commas.
    fn number(&mut self) -> Option<f32> {
        while let Some(ch) = self.peek() {
            if ch.is_whitespace() || ch == ',' {
                self.at += 1;
                continue;
            }
            break;
        }
        let mut text = String::new();
        while let Some(ch) = self.peek() {
            if ch.is_ascii_digit() || ch == '.' || ch == '-' || ch == '+' {
                text.push(ch);
                self.at += 1;
            } else {
                break;
            }
        }
        text.parse().ok()
    }
}

#[cfg(test)]
mod tests {
    use super::{GRID, Icons, SHELL, polylines};

    #[test]
    fn every_icon_the_shell_names_has_a_path() {
        let icons = Icons::load();
        assert_eq!(icons.len(), SHELL.len(), "the set and the shell differ");
        for name in SHELL {
            let path = icons.path(name);
            assert!(path.is_some(), "the set has no icon {name}");
        }
    }

    #[test]
    fn every_path_stays_inside_the_grid() {
        let icons = Icons::load();
        for name in SHELL {
            let Some(path) = icons.path(name) else {
                continue;
            };
            let lines = polylines(path);
            assert!(!lines.is_empty(), "the icon {name} draws nothing");
            for line in lines {
                for point in line {
                    assert!(
                        (-1.0..=GRID + 1.0).contains(&point.x)
                            && (-1.0..=GRID + 1.0).contains(&point.y),
                        "the icon {name} leaves the grid at {point:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn a_straight_line_keeps_its_two_ends() {
        let lines = polylines("M 2 2 L 22 2");
        assert_eq!(lines.len(), 1);
        let line = lines.first().cloned().unwrap_or_default();
        assert_eq!(line.len(), 2);
    }

    #[test]
    fn a_closed_path_returns_to_where_it_started() {
        let lines = polylines("M 2 2 L 22 2 L 22 22 Z");
        let line = lines.first().cloned().unwrap_or_default();
        assert_eq!(line.len(), 4, "the close did not come back");
    }
}
