//! The report document: the eight sections of one run, written as a `.docx`.
//!
//! The document is the product of this version. Its contents are the contract
//! of `docs/contracts/report.md`;
//! the numbers come from `rsu-extremes` and are formatted by `rsu-core`, so a
//! section names a value and never computes its text.
//!
//! The package is written by hand (`docx`), because the footer must carry a
//! `PAGE` field that the reader computes: a library that cannot write a field
//! would put a number into the document that a second page invalidates.

mod docx;
mod error;
mod section;
mod sections;

use std::path::Path;

use rsu_extremes::{Analysis, Error as AnalysisError};
use rsu_model::ForceRecord;

pub use error::Error;
pub use section::{Section, Sections, available};

/// The product name the document carries in its header and its title block.
pub const PRODUCT: &str = "Анализатор экстремумов РСУ";

/// The purpose of the product, as the title block states it.
pub const PURPOSE: &str = "разбор расчётных усилий связевого контура";

/// The version of the program, as the package knows it.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// The title of a report the command did not name.
pub const DEFAULT_TITLE: &str = "экстремумы_РСУ";

/// One workbook as the document names it.
///
/// The document says which files were read and how large each one is; it does
/// not read a workbook itself, so the run maps its books to these rows.
#[derive(Debug, Clone, PartialEq)]
pub struct Book {
    /// File name of the workbook, as the folder spells it.
    pub file: String,
    /// Name of the sheet that was read.
    pub sheet: String,
    /// Whether the sheet was chosen because `Стержни` is absent.
    pub longest: bool,
    /// How many rows the workbook holds below its header.
    pub rows: usize,
    /// How many distinct elements the rows belong to.
    pub elements: usize,
    /// First and last element number, when the workbook holds a row.
    pub range: Option<(u32, u32)>,
    /// What the rows of this file say on their own, or why they say nothing.
    ///
    /// The comparison needs one analysis per file, and the run already has it.
    /// The document must not analyse the books again at the moment it writes
    /// them: a second answer to the same question is a second place to disagree,
    /// and a file whose rows are empty would be dropped without a word.
    pub analysis: Result<Analysis, AnalysisError>,
}

/// Everything the document is made of.
///
/// The rows are the rows of the books, in the order the books were read: the
/// analysis names a row by its position among them. [`Report::write`] refuses a
/// set of rows that does not match the books, because a document that put a
/// value next to the wrong element would look right.
pub struct Report<'a> {
    /// The workbooks the run read, in the order it read them.
    pub books: &'a [Book],
    /// The rows of every workbook, in the same order.
    pub rows: &'a [&'a ForceRecord],
    /// The analysis of all the rows together.
    pub analysis: &'a Analysis,
    /// The title the command was given.
    pub title: &'a str,
    /// The moment the document is formed, as a reader spells it.
    pub generated: &'a str,
    /// The sections the caller asked for.
    pub sections: &'a Sections,
}

impl Report<'_> {
    /// Whether the document holds `section`: the caller kept it and the rows can
    /// fill it.
    pub fn holds(&self, section: Section) -> bool {
        self.sections.holds(section) && available(section, self.books.len(), self.analysis)
    }

    /// Writes the document to `target`, creating the folder when it is absent.
    ///
    /// Answers how many tables the document holds: the window names that number
    /// next to the size of the file, and only the writer knows it.
    pub fn write(&self, target: &Path) -> Result<usize, Error> {
        let counted: usize = self.books.iter().map(|book| book.rows).sum();
        if counted != self.rows.len() {
            return Err(Error::Rows {
                books: counted,
                rows: self.rows.len(),
            });
        }
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent).map_err(|error| Error::Write {
                path: target.to_path_buf(),
                message: error.to_string(),
            })?;
        }
        let body = sections::body(self);
        let tables = body.tables();
        docx::save(body, PRODUCT, self.title, VERSION, target)?;
        Ok(tables)
    }
}

/// The moment the document is formed, as a reader spells it.
pub fn now() -> String {
    jiff::ZonedDateTime::now()
        .strftime("%d.%m.%Y %H:%M")
        .to_string()
}

#[cfg(test)]
mod tests {
    /// The scanner lives in `rsu-core`, next to the constants; this crate reads
    /// its own sources with it, so a number of digits written here is caught
    /// before a reader sees a column that disagrees with the contract.
    #[test]
    fn the_digits_of_a_number_come_from_the_contract_not_from_a_literal() {
        for source in [include_str!("lib.rs"), include_str!("sections.rs")] {
            let production = source.split("#[cfg(test)]").next().unwrap_or_default();
            let literals = rsu_core::literal_digits(production);
            assert!(literals.is_empty(), "literal digits: {literals:?}");
        }
    }

    /// The «размах» of a set is the span of `rsu-extremes`: a subtraction
    /// written here would be a second formula for a number the reader meets in
    /// two tables, and the two would drift apart at the first change.
    #[test]
    fn the_span_of_a_set_comes_from_rsu_extremes() {
        let production = include_str!("sections.rs")
            .split("#[cfg(test)]")
            .next()
            .unwrap_or_default();
        let inline = production.matches(".value - ").count();
        assert_eq!(inline, 0, "the span is subtracted {inline} times here");
        let called = production.matches("rsu_extremes::span(").count();
        assert_eq!(
            called, 2,
            "the span of rsu-extremes is called {called} times"
        );
    }
}
