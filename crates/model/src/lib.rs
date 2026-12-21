//! The structural model as the exports describe it.
//!
//! Coordinates are metres. The model holds no forces: a force belongs to a
//! load case and arrives from a separate workbook.

/// A node of the model, in metres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Node {
    /// Node number as the export spells it.
    pub id: u32,
    /// X coordinate, metres.
    pub x: f64,
    /// Y coordinate, metres.
    pub y: f64,
    /// Z coordinate, metres.
    pub z: f64,
}

/// A bar element: an identifier, a type number and the nodes it connects.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Element {
    /// Element number as the export spells it.
    pub id: u32,
    /// Type number of the element in the analysis model.
    pub kind: u32,
    /// Nodes of the element, in the order the export lists them.
    pub nodes: Vec<u32>,
}

/// How a bar stands in the model.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Orientation {
    /// A bar with no horizontal projection: a column.
    Column,
    /// A bar that leans: a brace.
    Brace,
}

/// Mark of an element, as the marks table spells it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mark(pub String);

impl Mark {
    /// The mark as it is written in the table.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// The default tolerance, metres.
///
/// A column in this model is strictly vertical, so a projection of a
/// micrometre already means a brace.
pub const TOLERANCE: f64 = 1e-6;

/// Tells a column from a brace by the horizontal projections of its ends.
pub fn orientation(start: &Node, end: &Node, tolerance: f64) -> Orientation {
    if (start.x - end.x).abs() <= tolerance && (start.y - end.y).abs() <= tolerance {
        Orientation::Column
    } else {
        Orientation::Brace
    }
}

#[cfg(test)]
mod tests {
    use super::{Orientation, TOLERANCE, orientation};
    use crate::Node;

    fn node(id: u32, x: f64, y: f64, z: f64) -> Node {
        Node { id, x, y, z }
    }

    #[test]
    fn a_strictly_vertical_bar_is_a_column() {
        let start = node(1, 0.0, 0.0, 0.0);
        let end = node(2, 0.0, 0.0, 3.0);
        assert_eq!(orientation(&start, &end, TOLERANCE), Orientation::Column);
    }

    #[test]
    fn a_millimetre_of_lean_makes_it_a_brace() {
        let start = node(1, 0.0, 0.0, 0.0);
        let end = node(2, 0.001, 0.0, 3.0);
        assert_eq!(orientation(&start, &end, TOLERANCE), Orientation::Brace);
    }

    #[test]
    fn the_tolerance_is_the_boundary() {
        let start = node(1, 0.0, 0.0, 0.0);
        let end = node(2, TOLERANCE, 0.0, 3.0);
        assert_eq!(orientation(&start, &end, TOLERANCE), Orientation::Column);
    }
}
