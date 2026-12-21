//! The governing values of the six forces and the summary of their columns.
//!
//! The report answers two questions about one set of rows: which value of a
//! force governs, and how the column is spread. This crate computes both and
//! holds no formatting: a number leaves the tool through `rsu-core`.
//!
//! The rules are the rules of the original tool
//! (`the original tool`): the row of an extreme is the
//! first by `НС`, `КРТ`, `Г`, `СТ`, so two runs over the same workbooks name the
//! same row; a tie and a zero are counted within [`TOLERANCE`]; the deviation is
//! the population one; a percentile interpolates between neighbours.

mod error;
mod extreme;
mod held;
mod statistics;

use std::collections::BTreeSet;

use rsu_model::{Force, ForceRecord};

pub use error::Error;
pub use extreme::{Extreme, Kind};
pub use held::{Held, Second};
pub use statistics::Statistics;

/// The distance within which two values are the same value.
///
/// A tie and a zero are counted with it: the export writes decimal numbers, and
/// `1056.1` written twice is one force, not two. Taken from the original tool
/// (`TOL = 1e-6`, `the original tool`).
pub const TOLERANCE: f64 = 1e-6;

/// What one set of rows says about the six forces.
#[derive(Debug, Clone, PartialEq)]
pub struct Analysis {
    rows: usize,
    elements: usize,
    extremes: Vec<Extreme>,
    statistics: Vec<Statistics>,
    held: Vec<Held>,
}

impl Analysis {
    /// How many rows were analysed.
    pub fn rows(&self) -> usize {
        self.rows
    }

    /// How many distinct elements the rows belong to.
    pub fn elements(&self) -> usize {
        self.elements
    }

    /// The smallest or largest value of a force, when the rows carry it.
    pub fn extreme(&self, force: Force, kind: Kind) -> Option<&Extreme> {
        self.extremes
            .iter()
            .find(|extreme| extreme.force == force && extreme.kind == kind)
    }

    /// The summary of a force, when the rows carry it.
    pub fn statistics(&self, force: Force) -> Option<&Statistics> {
        self.statistics
            .iter()
            .find(|statistics| statistics.force == force)
    }

    /// The element that holds an extreme, when the rows carry the force.
    pub fn held(&self, force: Force, kind: Kind) -> Option<&Held> {
        self.held
            .iter()
            .find(|held| held.force == force && held.kind == kind)
    }

    /// Every extreme, in the order of the columns: min and max of `N`, then of `MK`, …
    pub fn extremes(&self) -> &[Extreme] {
        &self.extremes
    }

    /// Every summary, in the order of the columns.
    pub fn statistics_all(&self) -> &[Statistics] {
        &self.statistics
    }

    /// Every element that holds an extreme, in the order of the columns.
    pub fn held_all(&self) -> &[Held] {
        &self.held
    }
}

/// Analyses the rows of a run.
///
/// The rows are the workbooks read one after another. A force that no row
/// carries is left out of the answer rather than reported as zero: the report
/// has nothing to say about it, and a zero would be a number no export gave.
pub fn analyse<'a, I>(rows: I) -> Result<Analysis, Error>
where
    I: IntoIterator<Item = &'a ForceRecord>,
{
    let records: Vec<&ForceRecord> = rows.into_iter().collect();
    if records.is_empty() {
        return Err(Error::NoRows);
    }
    let elements: BTreeSet<u32> = records.iter().map(|record| record.element).collect();
    let mut extremes = Vec::new();
    let mut statistics = Vec::new();
    let mut held = Vec::new();
    for force in Force::ALL {
        let values: Vec<(usize, f64)> = records
            .iter()
            .enumerate()
            .filter_map(|(index, record)| record.force(force).map(|value| (index, value)))
            .collect();
        if values.is_empty() {
            continue;
        }
        for kind in Kind::ALL {
            if let Some(extreme) = Extreme::find(force, kind, &records, &values) {
                extremes.push(extreme);
            }
            if let Some(holder) = Held::find(force, kind, &records, &values) {
                held.push(holder);
            }
        }
        statistics.push(Statistics::of(force, &values));
    }
    Ok(Analysis {
        rows: records.len(),
        elements: elements.len(),
        extremes,
        statistics,
        held,
    })
}
