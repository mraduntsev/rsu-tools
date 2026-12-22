//! Why a document was not written.

use std::path::PathBuf;

/// A document that could not be written.
#[derive(Debug)]
#[non_exhaustive]
pub enum Error {
    /// The file could not be written, or the package could not be built.
    Write {
        /// Where the document was going.
        path: PathBuf,
        /// What the system or the writer said.
        message: String,
    },
    /// The rows handed to the document are not the rows of its books.
    ///
    /// The document names the books it read and reads the row of an extreme by
    /// its position among those rows. A caller that passes another set would
    /// put a value next to the wrong element, so the run stops instead.
    Rows {
        /// How many rows the books say they hold.
        books: usize,
        /// How many rows the caller passed.
        rows: usize,
    },
}

impl std::fmt::Display for Error {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::Write { path, message } => {
                write!(formatter, "cannot write {}: {message}", path.display())
            }
            Error::Rows { books, rows } => write!(
                formatter,
                "the books name {books} rows but {rows} were given: the document would name the wrong element"
            ),
        }
    }
}

impl std::error::Error for Error {}
