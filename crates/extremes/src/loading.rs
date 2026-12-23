//! The rows that carry the most at once: index `S` and the elements behind it.
//!
//! The report of extremes names one force at a time, but a structure works on a
//! whole row. `S` adds the share every force holds of its own extreme, so the
//! worst row of the model is the one that is close to its extreme in several
//! forces at once, and it is usually not an extreme of any single one.

use rsu_model::{Force, ForceRecord};

use crate::TOLERANCE;
use crate::extreme::compare;

/// How many rows the report names by default.
pub const DEFAULT_TOP: usize = 5;

/// How many rows the count of the elements is taken over.
pub const DONOR_WINDOW: usize = 100;

/// How many elements the report names.
pub const TOP_DONORS: usize = 6;

/// What one force contributes to the index of a row.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Share {
    /// The force of the column.
    pub force: Force,
    /// The value of the force in the row.
    pub value: f64,
    /// The part of the extreme the value holds, `0..=1`.
    pub share: f64,
}

/// One row and what its forces add up to.
#[derive(Debug, Clone, PartialEq)]
pub struct Loaded {
    /// Position of the row among the rows given to `analyse`.
    pub row: usize,
    /// The index `S`: the sum of the shares, at most the number of forces.
    pub score: f64,
    /// The forces of the row that have an extreme to be measured against.
    pub shares: Vec<Share>,
}

/// An element and how many of the most loaded rows it holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Donor {
    /// Element number.
    pub element: u32,
    /// How many rows of the window belong to the element.
    pub rows: usize,
}

/// The most loaded rows of a set, and the elements behind them.
#[derive(Debug, Clone, PartialEq)]
pub struct Loading {
    /// The rows with the largest `S`, the worst first.
    pub rows: Vec<Loaded>,
    /// The elements that hold most of the rows of [`Loading::window`], the
    /// largest count first.
    pub donors: Vec<Donor>,
    /// How many rows the count of the elements was taken over: [`DONOR_WINDOW`],
    /// or every row of the set when the set is shorter than that.
    window: usize,
}

impl Loading {
    /// How many rows the count of the elements was taken over.
    ///
    /// A set of three rows has a window of three, not of [`DONOR_WINDOW`]: the
    /// sentence of the report that names the window must name the rows it
    /// actually counted.
    pub fn window(&self) -> usize {
        self.window
    }

    /// Scores every row and keeps the worst `top` of them.
    pub(crate) fn of(records: &[&ForceRecord], top: usize) -> Self {
        let mut extremes = [0.0_f64; 6];
        for record in records {
            for force in Force::ALL {
                if let Some(value) = record.force(force) {
                    let slot = extremes.get_mut(force.index());
                    if let Some(slot) = slot {
                        *slot = slot.max(value.abs());
                    }
                }
            }
        }
        let mut scored: Vec<Loaded> = Vec::with_capacity(records.len());
        for (index, record) in records.iter().enumerate() {
            let mut score = 0.0;
            let mut shares = Vec::new();
            for force in Force::ALL {
                let Some(value) = record.force(force) else {
                    continue;
                };
                let Some(extreme) = extremes.get(force.index()).copied() else {
                    continue;
                };
                if extreme <= TOLERANCE {
                    continue;
                }
                let share = value.abs() / extreme;
                score += share;
                shares.push(Share {
                    force,
                    value,
                    share,
                });
            }
            scored.push(Loaded {
                row: index,
                score,
                shares,
            });
        }
        scored.sort_by(|left, right| {
            right
                .score
                .total_cmp(&left.score)
                .then_with(|| compare(records, left.row, right.row))
        });
        let donors = count_donors(records, &scored);
        scored.truncate(top);
        Self {
            rows: scored,
            donors,
            window: records.len().min(DONOR_WINDOW),
        }
    }
}

/// Counts the elements of the most loaded rows.
///
/// The count is taken over [`DONOR_WINDOW`] rows rather than the whole set: a
/// model of eighteen thousand rows has elements with hundreds of rows each, and
/// the count over the whole set would name the elements with the most rows, not
/// the elements that carry the load. The original tool wrote the same claim and
/// counted every row; this port counts the window the claim names
/// and not the whole set.
fn count_donors(records: &[&ForceRecord], scored: &[Loaded]) -> Vec<Donor> {
    let mut counts: Vec<(u32, usize)> = Vec::new();
    for loaded in scored.iter().take(DONOR_WINDOW) {
        let Some(record) = records.get(loaded.row) else {
            continue;
        };
        match counts
            .iter_mut()
            .find(|(element, _)| *element == record.element)
        {
            Some((_, rows)) => *rows += 1,
            None => counts.push((record.element, 1)),
        }
    }
    counts.sort_by(|left, right| right.1.cmp(&left.1).then(left.0.cmp(&right.0)));
    counts.truncate(TOP_DONORS);
    counts
        .into_iter()
        .map(|(element, rows)| Donor { element, rows })
        .collect()
}
