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
mod grouped;
mod held;
mod loading;
mod statistics;

use std::collections::BTreeSet;

use rsu_model::{Force, ForceRecord};

pub use error::Error;
pub use extreme::{Extreme, Kind};
pub use grouped::{ByCriterion, ByGroup, CriterionRange, GroupRange};
pub use held::{Held, Second};
pub use loading::{DEFAULT_TOP, Donor, Loaded, Loading, Share, TOP_DONORS};
pub use statistics::Statistics;

/// The distance within which two values are the same value.
///
/// A tie and a zero are counted with it: the export writes decimal numbers, and
/// `1056.1` written twice is one force, not two. Taken from the original tool
/// (`TOL = 1e-6`, `the original tool`).
pub const TOLERANCE: f64 = 1e-6;

/// The distance between the smallest and the largest value of a set.
///
/// The ends of a column, of a group and of a criterion are the same fact, and
/// the report prints it as «размах»: one formula here, so two tables of one
/// document cannot disagree about one number.
pub fn span(lo: f64, hi: f64) -> f64 {
    hi - lo
}

/// What one set of rows says about the six forces.
#[derive(Debug, Clone, PartialEq)]
pub struct Analysis {
    rows: usize,
    elements: usize,
    groups: Vec<String>,
    extremes: Vec<Extreme>,
    statistics: Vec<Statistics>,
    held: Vec<Held>,
    by_group: Vec<ByGroup>,
    by_criterion: Vec<ByCriterion>,
    loading: Loading,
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

    /// The load groups of the rows, in the order of their names.
    ///
    /// A group that no force of the report carries is still here: the document
    /// prints a dash for it rather than dropping a column, so two reports of
    /// one model have the same shape.
    pub fn groups(&self) -> &[String] {
        &self.groups
    }

    /// The ends of a force by load group, when the rows carry the force.
    pub fn by_group(&self, force: Force) -> Option<&ByGroup> {
        self.by_group.iter().find(|group| group.force == force)
    }

    /// Every force by load group, in the order of the columns.
    pub fn groups_all(&self) -> &[ByGroup] {
        &self.by_group
    }

    /// The worst criteria of a force, when the rows carry the force.
    pub fn by_criterion(&self, force: Force) -> Option<&ByCriterion> {
        self.by_criterion
            .iter()
            .find(|criterion| criterion.force == force)
    }

    /// Every force by criterion, in the order of the columns.
    pub fn criteria_all(&self) -> &[ByCriterion] {
        &self.by_criterion
    }

    /// The most loaded rows and the elements behind them.
    pub fn loading(&self) -> &Loading {
        &self.loading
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
    analyse_top(rows, DEFAULT_TOP)
}

/// Analyses the rows of a run and keeps the worst `top` criteria and rows.
///
/// The same as [`analyse`], with the length of the tables of the document. A
/// `top` of zero is read as one: a table with no rows says nothing.
pub fn analyse_top<'a, I>(rows: I, top: usize) -> Result<Analysis, Error>
where
    I: IntoIterator<Item = &'a ForceRecord>,
{
    let top = top.max(1);
    let records: Vec<&ForceRecord> = rows.into_iter().collect();
    if records.is_empty() {
        return Err(Error::NoRows);
    }
    let elements: BTreeSet<u32> = records.iter().map(|record| record.element).collect();
    let groups: BTreeSet<String> = records
        .iter()
        .filter(|record| !record.group.is_empty())
        .map(|record| record.group.clone())
        .collect();
    let mut extremes = Vec::new();
    let mut statistics = Vec::new();
    let mut held = Vec::new();
    let mut by_group = Vec::new();
    let mut by_criterion = Vec::new();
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
        if let Some(sliced) = ByGroup::of(force, &records, &values) {
            by_group.push(sliced);
        }
        if let Some(criteria) = ByCriterion::of(force, &records, &values, top) {
            by_criterion.push(criteria);
        }
        statistics.push(Statistics::of(force, &values));
    }
    Ok(Analysis {
        rows: records.len(),
        elements: elements.len(),
        groups: groups.into_iter().collect(),
        extremes,
        statistics,
        held,
        by_group,
        by_criterion,
        loading: Loading::of(&records, top),
    })
}

#[cfg(test)]
mod tests {
    /// The distance between the smallest and the largest value of a set is one
    /// formula: the column, the group, the criterion and the report print the
    /// same «размах», and two subtractions of the same ends drift apart at the
    /// first change.
    #[test]
    fn the_span_of_a_set_is_computed_in_one_place() {
        let mut formulas = 0;
        for source in [
            include_str!("lib.rs"),
            include_str!("grouped.rs"),
            include_str!("statistics.rs"),
        ] {
            let production = source.split("#[cfg(test)]").next().unwrap_or_default();
            formulas += production.matches("hi - ").count();
        }
        assert_eq!(
            formulas, 1,
            "the span of a set is computed by {formulas} formulas"
        );
    }
}
