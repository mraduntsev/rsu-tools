//! The element that holds an extreme of a column, and the margin to the second.

use std::collections::BTreeMap;

use rsu_model::{Force, ForceRecord};

use crate::TOLERANCE;
use crate::extreme::{Kind, precedes};

/// The second element of a column, when the set holds more than one.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Second {
    /// Element number.
    pub element: u32,
    /// The extreme of that element.
    pub value: f64,
    /// Position of the row where the element reaches it, among the rows given to
    /// `analyse`: the first by `НС`, `КРТ`, `Г`, `СТ`, as for an extreme.
    pub row: usize,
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
    /// The distance from the extreme to the second element, in the direction of
    /// the extreme, so it is never negative.
    ///
    /// A maximum is above its second element and a minimum below it; the
    /// distance is taken the same way round in both cases. Subtracting the
    /// absolute values instead makes a maximum of `5` and a second element of
    /// `-100` look like a margin of `-95`, which is not a distance.
    pub fn margin(&self) -> Option<f64> {
        let second = self.second?;
        Some(match self.kind {
            Kind::Max => self.value - second.value,
            Kind::Min => second.value - self.value,
        })
    }

    /// How much of the extreme the second element holds, `0..=1`.
    ///
    /// `None` when there is no second element, when the extreme itself is zero
    /// and the share would be a division by it, or when the two point the other
    /// way: a value of the opposite sign is not a share of the extreme, and the
    /// ratio of the absolute values would read as one.
    pub fn share(&self) -> Option<f64> {
        let second = self.second?;
        if self.value == 0.0 {
            return None;
        }
        let opposite =
            (self.value > 0.0 && second.value < 0.0) || (self.value < 0.0 && second.value > 0.0);
        if opposite {
            return None;
        }
        Some(second.value.abs() / self.value.abs())
    }

    /// The margin to the second element as a share of the extreme, `0..=1`.
    ///
    /// This is the number the window leads with: a peak that is three per cent
    /// above the next element is a conclusion the engineer must not read as a
    /// property of the model, and one written as a share says so at a glance.
    pub fn margin_share(&self) -> Option<f64> {
        self.share().map(|share| 1.0 - share)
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
        let mut per: BTreeMap<u32, (f64, usize)> = BTreeMap::new();
        for (index, value) in values {
            let Some(record) = records.get(*index) else {
                continue;
            };
            match per.get_mut(&record.element) {
                None => {
                    per.insert(record.element, (*value, *index));
                }
                Some((held, row)) => {
                    let beyond = match kind {
                        Kind::Min => *value < *held,
                        Kind::Max => *value > *held,
                    };
                    let tied = (*value - *held).abs() <= TOLERANCE;
                    if beyond {
                        *held = *value;
                        *row = *index;
                    } else if tied && precedes(records, *index, *row) {
                        *row = *index;
                    }
                }
            }
        }
        let mut rank: Vec<(u32, f64, usize)> = per
            .into_iter()
            .map(|(element, (value, row))| (element, value, row))
            .collect();
        rank.sort_by(|left, right| {
            let by_value = left.1.total_cmp(&right.1);
            let by_value = match kind {
                Kind::Min => by_value,
                Kind::Max => by_value.reverse(),
            };
            by_value.then(left.0.cmp(&right.0))
        });
        let (element, value, _) = rank.first().copied()?;
        let second = rank.get(1).map(|(element, value, row)| Second {
            element: *element,
            value: *value,
            row: *row,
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
