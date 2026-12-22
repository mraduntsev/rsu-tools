//! The ends of one force inside one slice of a column: by load group and by
//! criterion.
//!
//! The export gives every row a group `Г` and a criterion `КРТ`. The report
//! answers which group the peak belongs to and which combination gives it, so
//! the same column is cut twice, once by each key.

use std::collections::BTreeMap;

use rsu_model::{Force, ForceRecord};

use crate::extreme::precedes;

/// The ends of one force inside one load group.
#[derive(Debug, Clone, PartialEq)]
pub struct GroupRange {
    /// The group as the export spells it: `A1`, `B1`, `D1`.
    pub group: String,
    /// The smallest value of the force in the group.
    pub lo: f64,
    /// The largest value of the force in the group.
    pub hi: f64,
}

impl GroupRange {
    /// The distance between the ends inside the group.
    pub fn span(&self) -> f64 {
        crate::span(self.lo, self.hi)
    }
}

/// One force by load group: which group the peak belongs to.
///
/// A group is a set of loadings, not a stiffness: one element carries a value
/// for every group, so the cut says which combination produced the peak.
#[derive(Debug, Clone, PartialEq)]
pub struct ByGroup {
    /// The force of the column.
    pub force: Force,
    /// The groups that carry the force, in the order of their names.
    pub groups: Vec<GroupRange>,
    /// Position in [`ByGroup::groups`] of the group with the smallest value.
    pub lowest: usize,
    /// Position in [`ByGroup::groups`] of the group with the largest value.
    pub highest: usize,
}

impl ByGroup {
    /// The group with the smallest value of the force.
    pub fn lowest_group(&self) -> Option<&GroupRange> {
        self.groups.get(self.lowest)
    }

    /// The group with the largest value of the force.
    pub fn highest_group(&self) -> Option<&GroupRange> {
        self.groups.get(self.highest)
    }

    /// The distance from the smallest value of one group to the largest of the
    /// other: how much the peak depends on the group.
    pub fn span(&self) -> Option<f64> {
        Some(crate::span(
            self.lowest_group()?.lo,
            self.highest_group()?.hi,
        ))
    }

    /// The range of one group, when the group carries the force.
    pub fn group(&self, group: &str) -> Option<&GroupRange> {
        self.groups.iter().find(|range| range.group == group)
    }

    /// Cuts one column by the load group.
    pub(crate) fn of(
        force: Force,
        records: &[&ForceRecord],
        values: &[(usize, f64)],
    ) -> Option<Self> {
        let mut buckets: BTreeMap<&str, (f64, f64)> = BTreeMap::new();
        for (index, value) in values {
            let Some(record) = records.get(*index) else {
                continue;
            };
            // An empty `Г` is a row the export left without a group: it carries
            // the force, but it names no group, so it widens none.
            if record.group.is_empty() {
                continue;
            }
            let ends = buckets
                .entry(record.group.as_str())
                .or_insert((*value, *value));
            ends.0 = ends.0.min(*value);
            ends.1 = ends.1.max(*value);
        }
        if buckets.is_empty() {
            return None;
        }
        let groups: Vec<GroupRange> = buckets
            .into_iter()
            .map(|(group, (lo, hi))| GroupRange {
                group: group.to_string(),
                lo,
                hi,
            })
            .collect();
        let mut lowest = 0;
        let mut highest = 0;
        let mut low = f64::INFINITY;
        let mut high = f64::NEG_INFINITY;
        for (position, range) in groups.iter().enumerate() {
            if range.lo < low {
                low = range.lo;
                lowest = position;
            }
            if range.hi > high {
                high = range.hi;
                highest = position;
            }
        }
        Some(Self {
            force,
            groups,
            lowest,
            highest,
        })
    }
}

/// The ends of one force inside one criterion.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CriterionRange {
    /// The criterion `КРТ`.
    pub criterion: u32,
    /// The smallest value of the force under the criterion.
    pub lo: f64,
    /// The largest value of the force under the criterion.
    pub hi: f64,
    /// Position of the row that holds `hi`, among the rows given to `analyse`.
    pub row: usize,
}

impl CriterionRange {
    /// The distance between the ends under the criterion.
    pub fn span(&self) -> f64 {
        crate::span(self.lo, self.hi)
    }
}

/// One force by criterion, the worst combinations first.
#[derive(Debug, Clone, PartialEq)]
pub struct ByCriterion {
    /// The force of the column.
    pub force: Force,
    /// The criteria with the largest `hi`, at most `top` of them.
    pub top: Vec<CriterionRange>,
}

impl ByCriterion {
    /// Cuts one column by the criterion and keeps the worst `top` of them.
    ///
    /// The order is by the largest value, and two criteria that reach the same
    /// value are ordered by the number of the criterion, so two runs name the
    /// same rows.
    pub(crate) fn of(
        force: Force,
        records: &[&ForceRecord],
        values: &[(usize, f64)],
        top: usize,
    ) -> Option<Self> {
        let mut buckets: BTreeMap<u32, (f64, f64, usize)> = BTreeMap::new();
        for (index, value) in values {
            let Some(record) = records.get(*index) else {
                continue;
            };
            let slot = buckets
                .entry(record.criterion)
                .or_insert((*value, *value, *index));
            slot.0 = slot.0.min(*value);
            if *value > slot.1 {
                slot.1 = *value;
                slot.2 = *index;
            } else if (*value - slot.1).abs() <= crate::TOLERANCE
                && precedes(records, *index, slot.2)
            {
                slot.2 = *index;
            }
        }
        if buckets.is_empty() {
            return None;
        }
        let mut ranges: Vec<CriterionRange> = buckets
            .into_iter()
            .map(|(criterion, (lo, hi, row))| CriterionRange {
                criterion,
                lo,
                hi,
                row,
            })
            .collect();
        ranges.sort_by(|left, right| {
            right
                .hi
                .total_cmp(&left.hi)
                .then(left.criterion.cmp(&right.criterion))
        });
        ranges.truncate(top);
        Some(Self { force, top: ranges })
    }
}
