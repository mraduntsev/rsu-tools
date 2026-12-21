//! The smallest and the largest value of one force, and the row it comes from.

use rsu_model::{Force, ForceRecord};

use crate::TOLERANCE;

/// Which end of a column an extreme is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// The smallest value.
    Min,
    /// The largest value.
    Max,
}

impl Kind {
    /// Both ends, smallest first.
    pub const ALL: [Kind; 2] = [Kind::Min, Kind::Max];

    /// The name of the end, as a heading of a table.
    pub fn name(self) -> &'static str {
        match self {
            Kind::Min => "min",
            Kind::Max => "max",
        }
    }
}

/// One end of one column: the value, the row it is read from, and how many rows
/// reach it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Extreme {
    /// The force of the column.
    pub force: Force,
    /// The end of the column.
    pub kind: Kind,
    /// The value at that end.
    pub value: f64,
    /// Position of the canonical row among the rows given to `analyse`.
    pub row: usize,
    /// How many rows reach the value, within [`TOLERANCE`].
    pub ties: usize,
}

impl Extreme {
    /// Finds one end of a column.
    ///
    /// The canonical row is the first by `НС`, `КРТ`, `Г`, `СТ`, so a second
    /// run over the same workbooks names the same row. `None` only when the
    /// column holds no value.
    pub(crate) fn find(
        force: Force,
        kind: Kind,
        records: &[&ForceRecord],
        values: &[(usize, f64)],
    ) -> Option<Self> {
        let value = match kind {
            Kind::Min => values
                .iter()
                .map(|(_, value)| *value)
                .fold(f64::INFINITY, f64::min),
            Kind::Max => values
                .iter()
                .map(|(_, value)| *value)
                .fold(f64::NEG_INFINITY, f64::max),
        };
        let mut row: Option<usize> = None;
        let mut ties = 0;
        for (index, value_of_row) in values {
            if (value_of_row - value).abs() > TOLERANCE {
                continue;
            }
            ties += 1;
            let better = match row {
                None => true,
                Some(current) => precedes(records, *index, current),
            };
            if better {
                row = Some(*index);
            }
        }
        Some(Self {
            force,
            kind,
            value,
            row: row?,
            ties,
        })
    }
}

/// The order of the rows of the report: `НС`, `КРТ`, `Г`, `СТ`.
fn order(record: &ForceRecord) -> (u32, u32, &str, u32) {
    (
        record.load_case,
        record.criterion,
        record.group.as_str(),
        record.side,
    )
}

/// Whether one row comes before another in the order of the report.
pub(crate) fn precedes(records: &[&ForceRecord], left: usize, right: usize) -> bool {
    compare(records, left, right) == std::cmp::Ordering::Less
}

/// The order of the report between two rows, by position among the rows.
pub(crate) fn compare(records: &[&ForceRecord], left: usize, right: usize) -> std::cmp::Ordering {
    match (records.get(left), records.get(right)) {
        (Some(left), Some(right)) => order(left).cmp(&order(right)),
        _ => left.cmp(&right),
    }
}
