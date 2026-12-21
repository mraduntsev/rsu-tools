//! The element that holds an extreme of a column, and the margin to the second.

use std::collections::BTreeMap;

use rsu_model::{Force, ForceRecord};

use crate::extreme::Kind;

/// The second element of a column, when the set holds more than one.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Second {
    /// Element number.
    pub element: u32,
    /// The extreme of that element.
    pub value: f64,
}

/// The element that holds an extreme of one column, and the next one.
///
/// A large margin means one element governs the column; a margin near zero
/// means several elements share the extreme, and the report must say so
/// instead of naming a single donor.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Held {
    /// The force of the column.
    pub force: Force,
    /// The end of the column.
    pub kind: Kind,
    /// Element number that holds the extreme.
    pub element: u32,
    /// The extreme of that element.
    pub value: f64,
    /// The next element, when the set holds another one.
    pub second: Option<Second>,
}

impl Held {
    /// The distance from the extreme to the second element, by absolute value.
    pub fn margin(&self) -> Option<f64> {
        self.second
            .map(|second| self.value.abs() - second.value.abs())
    }

    /// How much of the extreme the second element holds, `0..=1`.
    ///
    /// `None` when there is no second element, or when the extreme itself is
    /// zero and the share would be a division by it.
    pub fn share(&self) -> Option<f64> {
        let second = self.second?;
        if self.value == 0.0 {
            return None;
        }
        Some(second.value.abs() / self.value.abs())
    }

    /// Finds the element that holds one end of a column.
    ///
    /// Every element is reduced to its own extreme, the elements are ranked by
    /// that extreme, and an equal extreme is ordered by element number, so the
    /// answer does not depend on the order of the rows.
    pub(crate) fn find(
        force: Force,
        kind: Kind,
        records: &[&ForceRecord],
        values: &[(usize, f64)],
    ) -> Option<Self> {
        let mut per: BTreeMap<u32, f64> = BTreeMap::new();
        for (index, value) in values {
            let Some(record) = records.get(*index) else {
                continue;
            };
            let held = per.entry(record.element).or_insert(*value);
            let next = match kind {
                Kind::Min => held.min(*value),
                Kind::Max => held.max(*value),
            };
            *held = next;
        }
        let mut rank: Vec<(u32, f64)> = per.into_iter().collect();
        rank.sort_by(|left, right| {
            let by_value = left.1.total_cmp(&right.1);
            let by_value = match kind {
                Kind::Min => by_value,
                Kind::Max => by_value.reverse(),
            };
            by_value.then(left.0.cmp(&right.0))
        });
        let (element, value) = rank.first().copied()?;
        let second = rank.get(1).map(|(element, value)| Second {
            element: *element,
            value: *value,
        });
        Some(Self {
            force,
            kind,
            element,
            value,
            second,
        })
    }
}
