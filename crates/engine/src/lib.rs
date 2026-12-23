//! The whole run: read the folder, analyse the rows, write the document.
//!
//! This crate is the only one that knows the order of a run, and the window and
//! the command line both call it: neither holds a step of its own.
//! A path comes from `rsu-config`, a number
//! from `rsu-core`, an answer from `rsu-extremes`, a document from `rsu-report`.
//!
//! A run has two halves. [`prepare`] reads the workbooks and answers what the
//! window draws — the books, the counts, the peak of the model and the sections
//! the rows can fill — and writes nothing. [`Prepared::write`] turns that answer
//! into the document of the sections the caller chose. [`run`] is the two of
//! them in a row, which is what the command line does.

use std::path::{Path, PathBuf};

use rsu_extremes::{Analysis, Extreme};
use rsu_model::{Force, ForceRecord};

pub use rsu_extremes::{DEFAULT_TOP, Error as AnalysisError};
pub use rsu_report::{DEFAULT_TITLE, Section, Sections, VERSION};
pub use rsu_xlsx::{Error as ReadError, Refusal, Wanted, Workbook};

/// The characters a file name cannot hold on Windows, plus the two separators.
///
/// A title is a claim about the content, and it becomes a file name. A title
/// with a separator in it would write the report into a folder nobody named, so
/// the run refuses it instead of guessing.
const FORBIDDEN: [char; 9] = ['\\', '/', ':', '*', '?', '"', '<', '>', '|'];

/// The names Windows keeps for its devices, whatever the extension.
///
/// A file named `CON`, `NUL` or `LPT1` — and `CON.txt` as well — cannot be
/// created: the name is a device, not a file, and the operating system answers
/// as if the write had happened. The comparison ignores case, the way the file
/// system does.
const DEVICES: [&str; 22] = [
    "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8",
    "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
];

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
    /// Size of the written document, in bytes.
    pub bytes: u64,
    /// How many tables the written document holds.
    pub tables: usize,
    /// The moment the document was formed, as a reader spells it.
    pub generated: String,
}

/// The row that carries the largest force of the model, and the element next to
/// it.
///
/// The window leads with this row because a conclusion that hangs on one row is
/// a different conclusion from one the model confirms, and the distance to
/// the second element is what tells
/// the two apart.
#[derive(Debug, Clone, PartialEq)]
pub struct Peak {
    /// The force of the row.
    pub force: Force,
    /// Its value, the largest of the model by absolute value.
    pub value: f64,
    /// Element number that carries it.
    pub element: u32,
    /// File name of the workbook the row belongs to.
    pub book: String,
    /// The element next to it, when the model holds another one.
    pub second: Option<SecondPlace>,
    /// The distance to that element, by absolute value.
    pub margin: Option<f64>,
    /// That distance as a share of the peak, `0..=1`.
    pub share: Option<f64>,
}

/// The element next to the peak, with the row where it reaches its value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SecondPlace {
    /// Element number.
    pub element: u32,
    /// How many rows of the model the element holds.
    pub rows: usize,
    /// Load case of the row where the element reaches its value.
    pub load_case: u32,
    /// Criterion of that row.
    pub criterion: u32,
    /// Load group of that row.
    pub group: String,
}

/// What a read found, before any document exists.
///
/// The rows are not stored twice: they belong to the workbooks, and
/// [`Prepared::rows`] walks them through `rsu_xlsx::rows`, the one walk of a
/// folder, in the order the workbooks were read — the order the analysis names
/// a row by.
#[derive(Debug, Clone)]
pub struct Prepared {
    books: Vec<Workbook>,
    /// The analysis of each workbook on its own, in the order of `books`.
    ///
    /// A workbook with a header and no row refuses the analysis, and that
    /// refusal is kept: the document names the file and says there is nothing
    /// to compare, instead of the file disappearing from the table.
    analyses: Vec<Result<Analysis, AnalysisError>>,
    analysis: Analysis,
    peak: Option<Peak>,
    reports: PathBuf,
}

impl Prepared {
    /// The workbooks the read found, in the order it read them.
    pub fn books(&self) -> &[Workbook] {
        &self.books
    }

    /// The analysis of each workbook on its own, in the order of [`Self::books`].
    pub fn analyses(&self) -> &[Result<Analysis, AnalysisError>] {
        &self.analyses
    }

    /// The analysis of all the rows together.
    pub fn analysis(&self) -> &Analysis {
        &self.analysis
    }

    /// The row that carries the largest force of the model.
    pub fn peak(&self) -> Option<&Peak> {
        self.peak.as_ref()
    }

    /// The rows of every workbook, in the order the analysis names them by.
    pub fn rows(&self) -> impl Iterator<Item = &ForceRecord> {
        rsu_xlsx::rows(&self.books)
    }

    /// The folder the document goes to when the caller names none.
    pub fn reports_dir(&self) -> &Path {
        &self.reports
    }

    /// Whether the rows can fill `section`.
    pub fn available(&self, section: Section) -> bool {
        rsu_report::available(section, self.books.len(), &self.analysis)
    }

    /// Writes the document of the sections the caller kept.
    ///
    /// `out` is the folder of the report; without it the report goes to
    /// [`Prepared::reports_dir`]. The answer carries what the window shows next
    /// to the file: its size and the moment it was formed.
    pub fn write(
        &self,
        out: Option<&Path>,
        title: &str,
        sections: &Sections,
    ) -> Result<Run, Error> {
        check_title(title)?;
        let rows: Vec<&ForceRecord> = self.rows().collect();
        let named: Vec<rsu_report::Book> = self
            .books
            .iter()
            .zip(&self.analyses)
            .map(|(book, analysis)| rsu_report::Book {
                file: book.file().to_string(),
                sheet: book.sheet().to_string(),
                longest: book.chosen_longest(),
                rows: book.rows(),
                elements: book.elements().len(),
                range: book.element_range(),
                analysis: analysis.clone(),
            })
            .collect();
        let folder = match out {
            Some(out) => out.to_path_buf(),
            None => self.reports.clone(),
        };
        let target = folder.join(format!("{title}.docx"));
        let generated = rsu_report::now();
        let tables = rsu_report::Report {
            books: &named,
            rows: &rows,
            analysis: &self.analysis,
            title,
            generated: &generated,
            sections,
        }
        .write(&target)?;
        let bytes = std::fs::metadata(&target)
            .map_err(|error| Error::Size {
                path: target.clone(),
                message: error.to_string(),
            })?
            .len();
        Ok(Run {
            file: target,
            books: self.books.len(),
            rows: rows.len(),
            elements: self.analysis.elements(),
            bytes,
            tables,
            generated,
        })
    }
}

/// Why a run stopped.
#[derive(Debug)]
#[non_exhaustive]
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
    /// The analysis names a row that the workbooks do not hold.
    ///
    /// The analysis names a row by its position among the rows it was made
    /// over. A position the rows do not have cannot carry a value, and the peak
    /// built from it would be missing from the window without a word.
    Missing {
        /// Force whose peak names the row.
        force: Force,
        /// Row of the model, counted from the first row of the first workbook.
        row: usize,
        /// How many rows the workbooks hold.
        rows: usize,
    },
    /// A workbook could not be read.
    ///
    /// The refusal keeps the fields of the reader — the workbook, the sheet,
    /// the row, the column, what the cell holds and what it must hold — because
    /// the window prints them one by one and a sentence would have to be taken
    /// apart again.
    Read(rsu_xlsx::Error),
    /// The rows hold nothing to analyse.
    ///
    /// The refusal of the analysis is kept as a value, not as a sentence about
    /// it: a caller that walks the cause of the run reaches the analysis, and
    /// the window keeps its own Russian sentence for the case.
    Analyse(rsu_extremes::Error),
    /// The written document cannot be measured.
    Size {
        /// The document that was written.
        path: PathBuf,
        /// What the operating system said.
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
            Error::Missing { force, row, rows } => write!(
                formatter,
                "the peak of {} names row {row} of the model, and the workbooks hold {rows} rows",
                force.name()
            ),
            Error::Read(error) => write!(formatter, "{error}"),
            Error::Analyse(error) => write!(formatter, "{error}"),
            Error::Size { path, message } => write!(
                formatter,
                "{}: the written document cannot be measured: {message}",
                path.display()
            ),
            Error::Write(error) => write!(formatter, "{error}"),
        }
    }
}

impl std::error::Error for Error {
    /// The refusal that caused this one, when there is one.
    ///
    /// A refusal of the reader, of the analysis or of the writer carries the
    /// value it came from, so a caller that prints the chain names the file,
    /// the sheet and the column without taking a sentence apart. A folder that
    /// is not there, a title that cannot name a file and a size that cannot be
    /// read have nothing behind them and answer `None`.
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::Read(error) => Some(error),
            Error::Analyse(error) => Some(error),
            Error::Write(error) => Some(error),
            Error::Data { .. }
            | Error::Title { .. }
            | Error::Missing { .. }
            | Error::Size { .. } => None,
        }
    }
}

impl From<rsu_report::Error> for Error {
    fn from(error: rsu_report::Error) -> Self {
        Error::Write(error)
    }
}

/// Reads the workbooks of `data` and answers what a document would say, without
/// writing one.
///
/// The rows of every workbook are analysed together: the report answers about
/// the model, not about one file.
pub fn prepare(data: &Path) -> Result<Prepared, Error> {
    if !data.is_dir() {
        return Err(Error::Data {
            path: data.to_path_buf(),
        });
    }
    let books = rsu_xlsx::read_folder(data).map_err(Error::Read)?;
    let analyses: Vec<Result<Analysis, AnalysisError>> = books
        .iter()
        .map(|book| rsu_extremes::analyse(book.records()))
        .collect();
    let rows: Vec<&ForceRecord> = rsu_xlsx::rows(&books).collect();
    let analysis = rsu_extremes::analyse(rows.iter().copied()).map_err(Error::Analyse)?;
    let peak = peak(&books, &rows, &analysis)?;
    Ok(Prepared {
        books,
        analyses,
        analysis,
        peak,
        reports: rsu_config::reports_dir_for(data),
    })
}

/// Reads the workbooks of `data`, analyses the rows and writes every section of
/// the document.
///
/// `out` is the folder of the report; without it the report goes next to the
/// data folder (`rsu_config::reports_dir_for`). This is [`prepare`] and
/// [`Prepared::write`] in a row, which is the whole of the command line's run.
///
/// The title is checked by [`Prepared::write`], which is the one place that
/// turns it into a file name: a second check here would be a second owner of
/// the same rule, and a folder that is not there is the fact the reader has to
/// fix first anyway.
pub fn run(data: &Path, out: Option<&Path>, title: &str) -> Result<Run, Error> {
    prepare(data)?.write(out, title, &Sections::all())
}

/// The extreme with the largest absolute value, and the element next to it.
///
/// `rows` are the rows the analysis was made over, in the same order: the
/// analysis names a row by its position among them, so a row it names that the
/// slice does not hold cannot be shown. Answering `None` there would drop the
/// peak of the window without a word, so it is a refusal.
fn peak(
    books: &[Workbook],
    rows: &[&ForceRecord],
    analysis: &Analysis,
) -> Result<Option<Peak>, Error> {
    let Some(largest) =
        analysis
            .extremes()
            .iter()
            .fold(None, |best: Option<&Extreme>, candidate| match best {
                Some(best) if best.value.abs() >= candidate.value.abs() => Some(best),
                _ => Some(candidate),
            })
    else {
        return Ok(None);
    };
    let Some(held) = analysis.held(largest.force, largest.kind) else {
        return Ok(None);
    };
    let missing = |row: usize| Error::Missing {
        force: largest.force,
        row,
        rows: rows.len(),
    };
    let record = rows
        .get(largest.row)
        .copied()
        .ok_or_else(|| missing(largest.row))?;
    let second = match held.second {
        Some(second) => {
            let at = rows
                .get(second.row)
                .copied()
                .ok_or_else(|| missing(second.row))?;
            Some(SecondPlace {
                element: second.element,
                rows: rows
                    .iter()
                    .filter(|row| row.element == second.element)
                    .count(),
                load_case: at.load_case,
                criterion: at.criterion,
                group: at.group.clone(),
            })
        }
        None => None,
    };
    Ok(Some(Peak {
        force: largest.force,
        value: largest.value,
        element: record.element,
        book: book_of(books, largest.row).ok_or_else(|| missing(largest.row))?,
        second,
        margin: held.margin(),
        share: held.margin_share(),
    }))
}

/// File name of the workbook a row belongs to.
fn book_of(books: &[Workbook], row: usize) -> Option<String> {
    let mut start = 0usize;
    for book in books {
        let end = start.saturating_add(book.rows());
        if row < end {
            return Some(book.file().to_string());
        }
        start = end;
    }
    None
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
    if let Some(character) = title.chars().find(|character| character.is_control()) {
        return Err(Error::Title {
            title: title.to_string(),
            reason: format!("it holds the control character {:#04x}", character as u32),
        });
    }
    // A device name is reserved with any extension and in any case: `CON.txt`
    // is the console as well, so the stem is what the check reads.
    let stem = title.split_once('.').map_or(title, |(stem, _)| stem);
    if DEVICES
        .iter()
        .any(|device| device.eq_ignore_ascii_case(stem))
    {
        return Err(Error::Title {
            title: title.to_string(),
            reason: "it is a name Windows keeps for a device".to_string(),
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
    use proptest::prelude::*;

    use super::check_title;

    /// One row of the model, with `N` and nothing else.
    fn row(element: u32, axial: f64) -> rsu_model::ForceRecord {
        rsu_model::ForceRecord {
            element,
            load_case: 1,
            criterion: 1,
            side: 1,
            group: "A1".to_string(),
            loadings: "1".to_string(),
            forces: rsu_model::Forces::new([Some(axial), None, None, None, None, None]),
            extra: Vec::new(),
        }
    }

    #[test]
    fn a_peak_whose_rows_are_gone_is_a_refusal() {
        // The analysis names a row by its position among the rows it was made
        // over. A slice that does not hold that position cannot carry the peak,
        // and answering `None` would drop the peak of the window without a word.
        let row = row(3465, 1056.1);
        let rows = [&row];
        let analysis = rsu_extremes::analyse(rows.iter().copied()).expect("one row");
        let missing = match super::peak(&[], &[], &analysis) {
            Err(super::Error::Missing { force, row, rows }) => Some((force, row, rows)),
            _ => None,
        };
        assert_eq!(
            missing,
            Some((rsu_model::Force::N, 0, 0)),
            "a peak without its row was accepted"
        );
    }

    /// The title is checked where the document is written, and the rows of the
    /// model are walked by one function of the reader. A second spelling of
    /// either fact is how the two drift apart: one run would check the title
    /// twice and another would collect the rows in its own order.
    #[test]
    fn the_title_and_the_rows_have_one_owner_each() {
        let source = include_str!("lib.rs");
        let production = source.split("#[cfg(test)]").next().unwrap_or_default();
        let calls = production.matches("check_title(").count()
            - production.matches("fn check_title(").count();
        assert_eq!(calls, 1, "check_title is called {calls} times in a run");
        let walks = production.matches("flat_map(Workbook::records)").count();
        assert_eq!(walks, 0, "the rows are walked here in {walks} places");
    }

    #[test]
    fn a_title_of_the_reference_report_is_accepted() {
        assert!(check_title("экстремумы_РСУ").is_ok());
    }

    #[test]
    fn a_title_that_names_a_device_or_holds_a_control_character_is_refused() {
        // `NUL` and `CON` are devices on Windows, not files, and a control
        // character is not something a reader can type into a name. Each of the
        // three is a different reason, so each answer must read differently.
        let errors: Vec<String> = ["NUL", "CON", "a\nb"]
            .iter()
            .filter_map(|title| check_title(title).err().map(|error| error.to_string()))
            .collect();
        assert_eq!(
            errors.len(),
            3,
            "a title Windows cannot use was accepted: {errors:?}"
        );
        let mut distinct = errors.clone();
        distinct.sort();
        distinct.dedup();
        assert_eq!(
            distinct.len(),
            errors.len(),
            "two refusals read alike: {errors:?}"
        );
        // The reserved name is reserved with an extension and in any case.
        for title in ["CON.txt", "nul", "Lpt9"] {
            assert!(check_title(title).is_err(), "{title:?} was accepted");
        }
    }

    #[test]
    fn a_title_that_would_write_outside_the_folder_is_refused() {
        for title in ["../чужой", "a\\b", "a/b", "", "  ", "отчёт.", "отчёт "] {
            assert!(check_title(title).is_err(), "{title:?} was accepted");
        }
    }

    proptest! {
        /// When the analysis names a row the slice does not hold, the peak is a
        /// refusal with that row and the length of the slice, not an empty answer.
        #[test]
        fn a_peak_that_names_a_missing_row_is_refused(
            values in prop::collection::vec(-1_000_000i32..=1_000_000, 1..=8),
            fraction in 0u8..=100,
        ) {
            let rows: Vec<rsu_model::ForceRecord> = values
                .iter()
                .enumerate()
                .map(|(index, value)| row(index as u32 + 1, f64::from(*value) / 100.0))
                .collect();
            let references: Vec<&rsu_model::ForceRecord> = rows.iter().collect();
            let analysis = rsu_extremes::analyse(references.iter().copied()).expect("rows");
            let largest = analysis
                .extremes()
                .iter()
                .fold(None, |best: Option<&rsu_extremes::Extreme>, candidate| {
                    match best {
                        Some(best) if best.value.abs() >= candidate.value.abs() => Some(best),
                        _ => Some(candidate),
                    }
                })
                .expect("an extreme");
            let keep = largest.row * usize::from(fraction) / 100;
            let error = super::peak(&[], &references[..keep], &analysis)
                .expect_err("a peak without its row");
            match error {
                super::Error::Missing { force, row, rows } => {
                    prop_assert_eq!(force, largest.force);
                    prop_assert_eq!(row, largest.row);
                    prop_assert_eq!(rows, keep);
                }
                other => prop_assert!(false, "expected Missing, got {other:?}"),
            }
        }
    }
}
