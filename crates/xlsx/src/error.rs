//! What a reader refuses, as a value the caller decides about.

use std::fmt;
use std::path::PathBuf;

/// What a cell of a row must hold.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Wanted {
    /// An element number, a load case, a criterion or a side.
    Whole,
    /// A force, or nothing.
    Number,
}

impl fmt::Display for Wanted {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Wanted::Whole => write!(out, "a whole number from 0 to 4294967295"),
            Wanted::Number => write!(out, "a finite number or an empty cell"),
        }
    }
}

/// Why a folder or a workbook could not be read.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// The folder does not exist or cannot be listed.
    Folder {
        /// Folder that was asked for.
        path: PathBuf,
        /// What the operating system said.
        message: String,
    },
    /// The folder holds no workbook.
    NoWorkbooks {
        /// Folder that was asked for.
        path: PathBuf,
    },
    /// The workbook could not be opened as a spreadsheet.
    Open {
        /// Workbook that was asked for.
        path: PathBuf,
        /// What the reader said.
        message: String,
    },
    /// The workbook holds no sheet.
    NoSheet {
        /// Workbook that was asked for.
        path: PathBuf,
    },
    /// A sheet of the workbook could not be read.
    Sheet {
        /// Workbook that was asked for.
        path: PathBuf,
        /// Sheet that was asked for.
        sheet: String,
        /// What the reader said.
        message: String,
    },
    /// No row of the sheet names every column the contract requires.
    Header {
        /// Workbook that was asked for.
        path: PathBuf,
        /// Sheet that was read.
        sheet: String,
        /// Columns of the contract the header does not name.
        missing: Vec<String>,
        /// The first non-empty row, as the workbook spells it.
        found: Vec<String>,
    },
    /// A row of the sheet is not a row of the governing combinations.
    Row(Box<Refusal>),
}

/// One cell of one row that is not what the contract requires.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusal {
    /// Workbook that was asked for.
    pub path: PathBuf,
    /// Sheet that was read.
    pub sheet: String,
    /// Row of the sheet, counted as the spreadsheet counts it.
    pub row: usize,
    /// Column of the sheet, as the workbook spells its header.
    pub column: String,
    /// What the cell holds.
    pub found: String,
    /// What the cell must hold.
    pub wanted: Wanted,
}

impl fmt::Display for Error {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Folder { path, message } => {
                write!(
                    out,
                    "{}: the folder cannot be listed: {message}",
                    path.display()
                )
            }
            Error::NoWorkbooks { path } => {
                write!(
                    out,
                    "{}: the folder holds no workbook (*.xlsx)",
                    path.display()
                )
            }
            Error::Open { path, message } => {
                write!(
                    out,
                    "{}: not a readable spreadsheet: {message}",
                    path.display()
                )
            }
            Error::NoSheet { path } => {
                write!(out, "{}: the workbook holds no sheet", path.display())
            }
            Error::Sheet {
                path,
                sheet,
                message,
            } => write!(
                out,
                "{}: sheet {sheet}: cannot be read: {message}",
                path.display()
            ),
            Error::Header {
                path,
                sheet,
                missing,
                found,
            } => write!(
                out,
                "{}: sheet {sheet}: the header does not name {}. The first row holds {}",
                path.display(),
                missing.join(", "),
                if found.is_empty() {
                    "nothing".to_string()
                } else {
                    found.join(" | ")
                }
            ),
            Error::Row(refusal) => write!(out, "{refusal}"),
        }
    }
}

impl fmt::Display for Refusal {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            out,
            "{}: sheet {}, row {}: column {} holds {}, wants {}",
            self.path.display(),
            self.sheet,
            self.row,
            self.column,
            self.found,
            self.wanted
        )
    }
}

impl std::error::Error for Error {}

#[cfg(test)]
mod tests {
    use super::{Error, Refusal, Wanted};
    use std::path::PathBuf;

    #[test]
    fn a_header_error_names_the_column_and_the_row_it_found() {
        let error = Error::Header {
            path: PathBuf::from("С3_Р3-2.xlsx"),
            sheet: "Стержни".to_string(),
            missing: vec!["QY, т".to_string()],
            found: vec!["ЭЛЕМ".to_string(), "N, т".to_string()],
        };
        let text = error.to_string();
        assert!(text.contains("QY, т"), "{text}");
        assert!(text.contains("ЭЛЕМ | N, т"), "{text}");
    }

    #[test]
    fn a_row_error_names_the_row_the_column_and_both_values() {
        let error = Error::Row(Box::new(Refusal {
            path: PathBuf::from("С3_Р3-2.xlsx"),
            sheet: "Стержни".to_string(),
            row: 42,
            column: "ЭЛЕМ".to_string(),
            found: "12.5".to_string(),
            wanted: Wanted::Whole,
        }));
        let text = error.to_string();
        assert!(text.contains("row 42"), "{text}");
        assert!(text.contains("12.5"), "{text}");
        assert!(text.contains("a whole number"), "{text}");
    }

    #[test]
    fn a_folder_without_a_workbook_says_what_it_looked_for() {
        let error = Error::NoWorkbooks {
            path: PathBuf::from("data"),
        };
        assert!(error.to_string().contains("*.xlsx"));
    }
}
