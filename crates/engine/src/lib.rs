//! The whole run: read the folder, analyse the rows, write the document.
//!
//! This crate is the only one that knows the order of a run, and the window and
//! the command line both call it: neither holds a step of its own
//! from `rsu-core`, an answer from `rsu-extremes`, a document from `rsu-report`.

use std::path::{Path, PathBuf};

use rsu_model::ForceRecord;

pub use rsu_report::DEFAULT_TITLE;

/// The characters a file name cannot hold on Windows, plus the two separators.
///
/// A title is a claim about the content, and it becomes a file name. A title
/// with a separator in it would write the report into a folder nobody named, so
/// the run refuses it instead of guessing.
const FORBIDDEN: [char; 9] = ['\\', '/', ':', '*', '?', '"', '<', '>', '|'];

/// What a run wrote and what it read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Run {
    /// The document that was written.
    pub file: PathBuf,
    /// How many workbooks were read.
    pub books: usize,
    /// How many rows they hold together.
    pub rows: usize,
    /// How many distinct elements the rows belong to.
    pub elements: usize,
}

/// Why a run stopped.
#[derive(Debug)]
pub enum Error {
    /// The folder of the workbooks is not there.
    Data {
        /// The path the command was given.
        path: PathBuf,
    },
    /// The title cannot become a file name.
    Title {
        /// The title the command was given.
        title: String,
        /// What is wrong with it.
        reason: String,
    },
    /// A workbook could not be read.
    Read {
        /// What the reader said, with the file and the cell.
        message: String,
    },
    /// The rows hold nothing to analyse.
    Analyse {
        /// What the analysis said.
        message: String,
    },
    /// The document could not be written.
    Write(rsu_report::Error),
}

impl std::fmt::Display for Error {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::Data { path } => {
                write!(formatter, "{} is not a folder of workbooks", path.display())
            }
            Error::Title { title, reason } => {
                write!(
                    formatter,
                    "the title {title:?} cannot name a file: {reason}"
                )
            }
            Error::Read { message } => write!(formatter, "{message}"),
            Error::Analyse { message } => write!(formatter, "{message}"),
            Error::Write(error) => write!(formatter, "{error}"),
        }
    }
}

impl std::error::Error for Error {}

impl From<rsu_report::Error> for Error {
    fn from(error: rsu_report::Error) -> Self {
        Error::Write(error)
    }
}

/// Reads the workbooks of `data`, analyses the rows and writes the document.
///
/// `out` is the folder of the report; without it the report goes next to the
/// data folder (`rsu-config::Config::reports_dir_for`). The rows of every
/// workbook are analysed together: the report answers about the model, not
/// about one file.
pub fn run(data: &Path, out: Option<&Path>, title: &str) -> Result<Run, Error> {
    if !data.is_dir() {
        return Err(Error::Data {
            path: data.to_path_buf(),
        });
    }
    check_title(title)?;
    let books = rsu_xlsx::read_folder(data).map_err(|error| Error::Read {
        message: error.to_string(),
    })?;
    let rows: Vec<&ForceRecord> = books.iter().flat_map(|book| book.records()).collect();
    let analysis = rsu_extremes::analyse(rows.iter().copied()).map_err(|error| Error::Analyse {
        message: error.to_string(),
    })?;
    let named: Vec<rsu_report::Book> = books
        .iter()
        .map(|book| rsu_report::Book {
            file: book.file().to_string(),
            sheet: book.sheet().to_string(),
            longest: book.chosen_longest(),
            rows: book.rows(),
            elements: book.elements().len(),
            range: book.element_range(),
        })
        .collect();
    let folder = match out {
        Some(out) => out.to_path_buf(),
        None => rsu_config::Config::reports_dir_for(data),
    };
    let target = folder.join(format!("{title}.docx"));
    let generated = rsu_report::now();
    rsu_report::Report {
        books: &named,
        rows: &rows,
        analysis: &analysis,
        title,
        generated: &generated,
    }
    .write(&target)?;
    Ok(Run {
        file: target,
        books: books.len(),
        rows: rows.len(),
        elements: analysis.elements(),
    })
}

/// Refuses a title that cannot become a file name of the report.
fn check_title(title: &str) -> Result<(), Error> {
    if title.trim().is_empty() {
        return Err(Error::Title {
            title: title.to_string(),
            reason: "it is empty".to_string(),
        });
    }
    if let Some(character) = title
        .chars()
        .find(|character| FORBIDDEN.contains(character))
    {
        return Err(Error::Title {
            title: title.to_string(),
            reason: format!("it holds {character:?}"),
        });
    }
    if title.trim() != title || title.ends_with('.') {
        return Err(Error::Title {
            title: title.to_string(),
            reason: "it ends with a dot or a space, which Windows drops".to_string(),
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::check_title;

    #[test]
    fn a_title_of_the_reference_report_is_accepted() {
        assert!(check_title("экстремумы_РСУ").is_ok());
    }

    #[test]
    fn a_title_that_would_write_outside_the_folder_is_refused() {
        for title in ["../чужой", "a\\b", "a/b", "", "  ", "отчёт.", "отчёт "] {
            assert!(check_title(title).is_err(), "{title:?} was accepted");
        }
    }
}
