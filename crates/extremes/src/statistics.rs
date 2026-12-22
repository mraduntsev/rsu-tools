//! The spread of one column: count, ends, mean, deviation, percentiles, zeros.

use rsu_model::Force;

use crate::TOLERANCE;

/// The summary of one column of the export.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Statistics {
    /// The force of the column.
    pub force: Force,
    /// How many rows carry a value.
    pub count: usize,
    /// The smallest value.
    pub lo: f64,
    /// The largest value.
    pub hi: f64,
    /// The arithmetic mean.
    pub mean: f64,
    /// The population standard deviation.
    pub sigma: f64,
    /// The 1 % percentile, by linear interpolation.
    pub p01: f64,
    /// The 25 % percentile.
    pub p25: f64,
    /// The median.
    pub p50: f64,
    /// The 75 % percentile.
    pub p75: f64,
    /// The 99 % percentile.
    pub p99: f64,
    /// How many values are zero within [`TOLERANCE`].
    pub zeros: usize,
}

impl Statistics {
    /// The distance between the ends.
    pub fn range(&self) -> f64 {
        crate::span(self.lo, self.hi)
    }

    /// Summarises a column.
    pub(crate) fn of(force: Force, values: &[(usize, f64)]) -> Self {
        let mut sorted: Vec<f64> = values.iter().map(|(_, value)| *value).collect();
        sorted.sort_by(f64::total_cmp);
        let count = sorted.len();
        let mean = sorted.iter().sum::<f64>() / count as f64;
        let variance = sorted
            .iter()
            .map(|value| (value - mean).powi(2))
            .sum::<f64>()
            / count as f64;
        Self {
            force,
            count,
            lo: sorted.first().copied().unwrap_or(f64::NAN),
            hi: sorted.last().copied().unwrap_or(f64::NAN),
            mean,
            sigma: variance.sqrt(),
            p01: percentile(&sorted, 0.01),
            p25: percentile(&sorted, 0.25),
            p50: percentile(&sorted, 0.50),
            p75: percentile(&sorted, 0.75),
            p99: percentile(&sorted, 0.99),
            zeros: sorted
                .iter()
                .filter(|value| value.abs() <= TOLERANCE)
                .count(),
        }
    }
}

/// A percentile of a sorted column, by linear interpolation between neighbours.
///
/// The same rule as the original tool: the position is `(n - 1) * p`, and the
/// value is read between the two neighbours of that position.
fn percentile(sorted: &[f64], p: f64) -> f64 {
    let Some(last) = sorted.len().checked_sub(1) else {
        return f64::NAN;
    };
    let position = last as f64 * p;
    let below = position.floor() as usize;
    let above = (below + 1).min(last);
    let low = sorted.get(below).copied().unwrap_or(f64::NAN);
    let high = sorted.get(above).copied().unwrap_or(low);
    low + (high - low) * (position - below as f64)
}
