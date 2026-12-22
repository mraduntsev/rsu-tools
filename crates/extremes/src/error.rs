//! What the analysis refuses.

use std::fmt;

/// Why a set of rows could not be analysed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// There is nothing to analyse: no workbook gave a row.
    NoRows,
}

impl fmt::Display for Error {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::NoRows => write!(
                out,
                "the rows hold nothing to analyse: no workbook gave a row"
            ),
        }
    }
}

impl std::error::Error for Error {}

#[cfg(test)]
mod tests {
    use super::Error;

    #[test]
    fn a_set_without_rows_says_what_it_looked_for() {
        assert!(Error::NoRows.to_string().contains("no workbook gave a row"));
    }
}
