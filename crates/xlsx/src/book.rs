//! Reading one workbook, or a folder of them.

use std::collections::{BTreeSet, HashMap};
use std::fs;
use std::path::{Path, PathBuf};

use calamine::{Data, DataType, Range, Reader, Sheets, open_workbook_auto};
use rsu_model::{ExtraForce, Force, ForceRecord, Forces};

use crate::columns;
use crate::error::{Error, Refusal, Wanted};

/// An empty cell, borrowed where a short row has no cell in a column.
const EMPTY: Data = Data::Empty;

/// One workbook of the governing combinations, read.
///
/// The sheet is `Стержни` or, when the export has none, the longest one — and
/// [`Workbook::chosen_longest`] says which of the two happened.
#[derive(Debug, Clone, PartialEq)]
pub struct Workbook {
    path: PathBuf,
    file: String,
    sheet: String,
    chosen_longest: bool,
    header: Vec<String>,
    records: Vec<ForceRecord>,
    elements: Vec<u32>,
}

impl Workbook {
    /// File name of the workbook, as the folder spells it.
    pub fn file(&self) -> &str {
        &self.file
    }

    /// Path the workbook was read from.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Name of the sheet that was read.
    pub fn sheet(&self) -> &str {
        &self.sheet
    }

    /// Whether the sheet was chosen because `Стержни` is absent.
    pub fn chosen_longest(&self) -> bool {
        self.chosen_longest
    }

    /// The header row, as the workbook spells it.
    pub fn header(&self) -> &[String] {
        &self.header
    }

    /// The rows of the sheet, in the order of the sheet.
    pub fn records(&self) -> &[ForceRecord] {
        &self.records
    }

    /// How many rows the sheet holds below the header.
    pub fn rows(&self) -> usize {
        self.records.len()
    }

    /// Element numbers of the workbook, unique and in order.
    pub fn elements(&self) -> &[u32] {
        &self.elements
    }

    /// First and last element number, when the workbook holds a row.
    pub fn element_range(&self) -> Option<(u32, u32)> {
        let first = self.elements.first()?;
        let last = self.elements.last()?;
        Some((*first, *last))
    }
}

/// The rows of every workbook, in the order the workbooks were read.
///
/// This is the order the analysis names a row by and the order the report
/// prints it in, so it is walked here and nowhere else: a second walk of the
/// same folder could take another order and name another row.
pub fn rows(books: &[Workbook]) -> impl Iterator<Item = &ForceRecord> {
    books.iter().flat_map(Workbook::records)
}

/// Reads every workbook of a folder, in the order of their names.
///
/// A workbook that cannot be read stops the folder: a run over four of five
/// workbooks would otherwise look complete. The lock file Excel writes beside
/// an open workbook is not one of them and is skipped.
pub fn read_folder(folder: &Path) -> Result<Vec<Workbook>, Error> {
    let entries = fs::read_dir(folder).map_err(|error| Error::Folder {
        path: folder.to_path_buf(),
        message: error.to_string(),
    })?;
    let mut paths: Vec<PathBuf> = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|error| Error::Folder {
            path: folder.to_path_buf(),
            message: error.to_string(),
        })?;
        let path = entry.path();
        if path.is_file() && is_workbook(&path) {
            paths.push(path);
        }
    }
    paths.sort_by(|left, right| {
        by_number(left)
            .cmp(&by_number(right))
            .then_with(|| left.cmp(right))
    });
    if paths.is_empty() {
        return Err(Error::NoWorkbooks {
            path: folder.to_path_buf(),
        });
    }
    paths.iter().map(|path| read_workbook(path)).collect()
}

/// One run of a name: its digits as a number, the rest as text.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Part {
    /// A run of characters that are not digits, folded to lower case.
    Text(String),
    /// A run of digits.
    Number(u128),
}

/// The parts of a name, so `book2` comes before `book10`.
///
/// A folder of workbooks is named by numbers, and the order of a dictionary
/// puts `book10` before `book2`: the comparison of the report is made against
/// the first file, so the order decides which file that is. Digits are read as
/// a number and everything else as text, and the text is folded to lower case
/// because the file system compares names that way.
fn by_number(path: &Path) -> Vec<Part> {
    let name = path
        .file_name()
        .map_or_else(|| path.as_os_str(), |name| name);
    let mut parts = Vec::new();
    let mut text = String::new();
    let mut digits = String::new();
    for character in name.to_string_lossy().to_lowercase().chars() {
        if character.is_ascii_digit() {
            if !text.is_empty() {
                parts.push(Part::Text(std::mem::take(&mut text)));
            }
            digits.push(character);
        } else {
            if !digits.is_empty() {
                parts.push(Part::Number(number(&digits)));
                digits.clear();
            }
            text.push(character);
        }
    }
    if !digits.is_empty() {
        parts.push(Part::Number(number(&digits)));
    }
    if !text.is_empty() {
        parts.push(Part::Text(text));
    }
    parts
}

/// A run of digits as a number.
///
/// A run longer than `u128` is a number no workbook has, and it sorts after
/// every one that fits instead of wrapping to a small one.
fn number(digits: &str) -> u128 {
    digits.parse().unwrap_or(u128::MAX)
}

/// Reads one workbook: the sheet, the header row and the rows below it.
pub fn read_workbook(path: &Path) -> Result<Workbook, Error> {
    let mut book = open_workbook_auto(path).map_err(|error| Error::Open {
        path: path.to_path_buf(),
        message: error.to_string(),
    })?;
    let (sheet, chosen_longest, range) = choose_sheet(&mut book, path)?;
    let names = columns::required();
    let Some(header) = locate_header(&range, &names) else {
        return Err(header_error(path, &sheet, &range, &names));
    };
    let extra = extra_columns(&range, &header, &names);
    let mut records = Vec::new();
    let mut elements = BTreeSet::new();
    for (offset, row) in range.rows().enumerate().skip(header.line + 1) {
        if row.iter().all(|cell| matches!(cell, Data::Empty)) {
            continue;
        }
        let cell = Cell {
            path,
            sheet: &sheet,
            line: sheet_row(&range, offset),
        };
        let mut forces = Forces::default();
        for (force, position) in Force::ALL.into_iter().zip(header.forces) {
            forces.set(force, cell.number(row, position, &force.header())?);
        }
        let record = ForceRecord {
            element: cell.whole(row, header.element, "ЭЛЕМ")?,
            load_case: cell.whole(row, header.load_case, "НС")?,
            criterion: cell.whole(row, header.criterion, "КРТ")?,
            side: cell.whole(row, header.side, "СТ")?,
            group: text_at(row, header.group),
            loadings: text_at(row, header.loadings),
            forces,
            extra: extra
                .iter()
                .map(|(position, name)| ExtraForce {
                    header: name.clone(),
                    value: numeric(cell_at(row, *position)),
                })
                .collect(),
        };
        elements.insert(record.element);
        records.push(record);
    }
    let file = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    Ok(Workbook {
        path: path.to_path_buf(),
        file,
        sheet,
        chosen_longest,
        header: header.texts,
        records,
        elements: elements.into_iter().collect(),
    })
}

/// Where each column of the contract stands in the header row.
struct Header {
    /// Index of the header row inside the range, counted from its first row.
    line: usize,
    /// The row as the workbook spells it.
    texts: Vec<String>,
    /// Column of the element number.
    element: usize,
    /// Column of the load case.
    load_case: usize,
    /// Column of the criterion.
    criterion: usize,
    /// Column of the side.
    side: usize,
    /// Column of the load group.
    group: usize,
    /// Column of the set of loadings.
    loadings: usize,
    /// Columns of the six forces, in the order of [`Force::ALL`].
    forces: [usize; 6],
}

/// Finds the row that names every column of the contract.
fn locate_header(range: &Range<Data>, names: &[String]) -> Option<Header> {
    for (line, row) in range.rows().enumerate() {
        let mut columns: HashMap<String, usize> = HashMap::new();
        let mut texts: Vec<String> = Vec::new();
        for (position, cell) in row.iter().enumerate() {
            let text = text_of(cell).unwrap_or_default();
            if let Some(name) = text_of(cell) {
                columns.entry(name).or_insert(position);
            }
            texts.push(text);
        }
        if !names.iter().all(|name| columns.contains_key(name)) {
            continue;
        }
        let at = |name: &str| columns.get(name).copied();
        let mut forces = [0usize; 6];
        for (slot, force) in forces.iter_mut().zip(Force::ALL) {
            *slot = at(&force.header())?;
        }
        return Some(Header {
            line,
            texts,
            element: at("ЭЛЕМ")?,
            load_case: at("НС")?,
            criterion: at("КРТ")?,
            side: at("СТ")?,
            group: at("Г")?,
            loadings: at("ЗАГРУЖЕНИЯ")?,
            forces,
        });
    }
    None
}

/// Columns of numbers the contract does not name, in the order of the sheet.
///
/// A column is one when its header is not a service name and at least one cell
/// below it holds a number, so a wider export reads without a change of code.
/// `names` are the headers of the contract, built once for this book: a second
/// call would build the same thirteen strings again for every workbook.
fn extra_columns(range: &Range<Data>, header: &Header, names: &[String]) -> Vec<(usize, String)> {
    let mut extra = Vec::new();
    for (position, name) in header.texts.iter().enumerate() {
        if name.is_empty() || names.contains(name) || columns::is_service(name) {
            continue;
        }
        let holds_a_number = range
            .rows()
            .skip(header.line + 1)
            .any(|row| numeric(cell_at(row, position)).is_some());
        if holds_a_number {
            extra.push((position, name.clone()));
        }
    }
    extra
}

/// The error of a sheet whose header names no row of the contract.
fn header_error(path: &Path, sheet: &str, range: &Range<Data>, names: &[String]) -> Error {
    let found: Vec<String> = range
        .rows()
        .find(|row| row.iter().any(|cell| !matches!(cell, Data::Empty)))
        .map(|row| row.iter().filter_map(text_of).collect())
        .unwrap_or_default();
    let missing = names
        .iter()
        .filter(|name| !found.contains(name))
        .cloned()
        .collect();
    Error::Header {
        path: path.to_path_buf(),
        sheet: sheet.to_string(),
        missing,
        found,
    }
}

/// A workbook opened without a guess about its format.
type Book = Sheets<std::io::BufReader<std::fs::File>>;

/// The sheet to read: `Стержни`, or the longest one with the fact reported.
fn choose_sheet(book: &mut Book, path: &Path) -> Result<(String, bool, Range<Data>), Error> {
    let names = book.sheet_names().to_vec();
    if names.is_empty() {
        return Err(Error::NoSheet {
            path: path.to_path_buf(),
        });
    }
    if names.iter().any(|name| name == columns::SHEET) {
        let range = read_sheet(book, columns::SHEET, path)?;
        return Ok((columns::SHEET.to_string(), false, range));
    }
    let mut longest: Option<(String, Range<Data>)> = None;
    for name in names {
        let range = read_sheet(book, &name, path)?;
        let longer = longest
            .as_ref()
            .is_none_or(|(_, kept)| range.get_size().0 > kept.get_size().0);
        if longer {
            longest = Some((name, range));
        }
    }
    match longest {
        Some((name, range)) => Ok((name, true, range)),
        None => Err(Error::NoSheet {
            path: path.to_path_buf(),
        }),
    }
}

/// Reads one sheet, naming the sheet and the file when it cannot.
fn read_sheet(book: &mut Book, name: &str, path: &Path) -> Result<Range<Data>, Error> {
    book.worksheet_range(name).map_err(|error| Error::Sheet {
        path: path.to_path_buf(),
        sheet: name.to_string(),
        message: error.to_string(),
    })
}

/// The row and the place a refusal happened at.
struct Cell<'a> {
    path: &'a Path,
    sheet: &'a str,
    line: usize,
}

impl Cell<'_> {
    /// Reads a cell that must hold a whole number, the way `ЭЛЕМ` does.
    fn whole(&self, row: &[Data], position: usize, column: &str) -> Result<u32, Error> {
        match cell_at(row, position) {
            Data::Empty => Err(self.refuse(column, "an empty cell".to_string(), Wanted::Whole)),
            Data::Int(value) => self.whole_number(column, *value as f64),
            Data::Float(value) => self.whole_number(column, *value),
            Data::String(text) => match text.trim().parse::<f64>() {
                Ok(value) => self.whole_number(column, value),
                Err(_) => Err(self.refuse(column, text.clone(), Wanted::Whole)),
            },
            other => Err(self.refuse(column, other.to_string(), Wanted::Whole)),
        }
    }

    /// Reads a cell that holds a number or nothing.
    ///
    /// A cell that parses to `NaN` or to an infinity is not a number of the
    /// export: `NaN` is not a value at all and `1e400` is past the largest
    /// `f64`, and either would spread through every statistic of the column
    /// while looking like a value that came from the sheet. The refusal quotes
    /// the cell, so a reader can find it.
    fn number(&self, row: &[Data], position: usize, column: &str) -> Result<Option<f64>, Error> {
        match cell_at(row, position) {
            Data::Empty => Ok(None),
            Data::Int(value) => Ok(Some(*value as f64)),
            Data::Float(value) if value.is_finite() => Ok(Some(*value)),
            Data::Float(value) => Err(self.refuse(column, value.to_string(), Wanted::Number)),
            Data::String(text) => match text.trim().parse::<f64>() {
                Ok(value) if value.is_finite() => Ok(Some(value)),
                _ => Err(self.refuse(column, text.clone(), Wanted::Number)),
            },
            other => Err(self.refuse(column, other.to_string(), Wanted::Number)),
        }
    }

    /// Accepts a number that can be an element, a load case or a side.
    fn whole_number(&self, column: &str, value: f64) -> Result<u32, Error> {
        if value >= 0.0 && value.fract() == 0.0 && value <= f64::from(u32::MAX) {
            Ok(value as u32)
        } else {
            Err(self.refuse(column, value.to_string(), Wanted::Whole))
        }
    }

    /// The refusal of one cell, with everything a reader needs to find it.
    fn refuse(&self, column: &str, found: String, wanted: Wanted) -> Error {
        Error::Row(Box::new(Refusal {
            path: self.path.to_path_buf(),
            sheet: self.sheet.to_string(),
            row: self.line,
            column: column.to_string(),
            found,
            wanted,
        }))
    }
}

/// The row of the sheet for a row at `offset` of a range.
///
/// The rows of a range are counted from its own first row, which is not the
/// first row of the sheet when the sheet begins with empty rows. A refusal
/// names the row the spreadsheet shows, so the start of the range is added.
fn sheet_row(range: &Range<Data>, offset: usize) -> usize {
    let first = range.start().map_or(0, |(row, _)| row as usize);
    first + offset + 1
}

/// The cell of a column, or an empty cell when the row is shorter.
fn cell_at(row: &[Data], position: usize) -> &Data {
    row.get(position).unwrap_or(&EMPTY)
}

/// The number of a cell, when it holds one.
fn numeric(cell: &Data) -> Option<f64> {
    match cell {
        Data::Empty => None,
        Data::Int(value) => Some(*value as f64),
        Data::Float(value) => Some(*value),
        Data::String(text) => text.trim().parse::<f64>().ok(),
        _ => None,
    }
}

/// The text of a cell, trimmed, when it holds one.
fn text_of(cell: &Data) -> Option<String> {
    cell.as_string()
        .map(|text| text.trim().to_string())
        .filter(|text| !text.is_empty())
}

/// The text of a cell of a row, or an empty string.
fn text_at(row: &[Data], position: usize) -> String {
    text_of(cell_at(row, position)).unwrap_or_default()
}

/// The prefix of the lock file Excel writes beside a workbook it has open.
const LOCK_PREFIX: &str = "~$";

/// Whether a path names a workbook of the export.
///
/// The lock file of an open workbook carries the extension of one
/// (`~$С3_Р3-2.xlsx`) and holds no sheet, so opening it fails and takes the
/// whole folder with it. It is not data and is skipped, like any other file.
fn is_workbook(path: &Path) -> bool {
    let lock = path
        .file_name()
        .is_some_and(|name| name.to_string_lossy().starts_with(LOCK_PREFIX));
    !lock
        && path
            .extension()
            .is_some_and(|extension| extension.eq_ignore_ascii_case("xlsx"))
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use calamine::{Data, Range};
    use proptest::prelude::*;

    use super::{Cell, by_number, sheet_row};
    use crate::error::{Error, Wanted};

    #[derive(Debug)]
    enum Bad {
        Text(String),
        Float(f64),
    }

    fn a_non_finite_number() -> impl Strategy<Value = Bad> {
        let text = (
            "[ \t]{0,3}",
            prop_oneof![
                Just("NaN"),
                Just("nan"),
                Just("inf"),
                Just("-inf"),
                Just("infinity"),
                Just("1e400"),
                Just("-1e400"),
            ],
            "[ \t]{0,3}",
        )
            .prop_map(|(before, token, after)| Bad::Text(format!("{before}{token}{after}")));
        let float = prop_oneof![Just(f64::NAN), Just(f64::INFINITY), Just(f64::NEG_INFINITY)]
            .prop_map(Bad::Float);
        prop_oneof![text, float]
    }

    proptest! {
        /// A name with the same prefix is ordered by the number in it, so
        /// `book2` comes before `book10` and not after it.
        #[test]
        fn a_smaller_number_comes_before_a_larger_one_in_a_name(
            prefix in "[A-Za-z_]{0,8}",
            left in 0u32..1_000_000,
            right in 0u32..1_000_000,
        ) {
            let one = by_number(Path::new(&format!("{prefix}{left}.xlsx")));
            let two = by_number(Path::new(&format!("{prefix}{right}.xlsx")));
            prop_assert_eq!(one.cmp(&two), left.cmp(&right));
        }

        /// A cell that names a non-finite number, as text or as a float, is
        /// refused with the row, the column and the value the cell holds.
        #[test]
        fn a_non_finite_number_is_refused_with_the_cell(bad in a_non_finite_number()) {
            let cell = Cell {
                path: Path::new("книга.xlsx"),
                sheet: "Стержни",
                line: 7,
            };
            let (value, found) = match &bad {
                Bad::Text(text) => (Data::String(text.clone()), text.clone()),
                Bad::Float(value) => (Data::Float(*value), value.to_string()),
            };
            match cell.number(&[value], 0, "N, т") {
                Err(Error::Row(refusal)) => {
                    prop_assert_eq!(refusal.row, 7);
                    prop_assert_eq!(refusal.column, "N, т");
                    prop_assert_eq!(refusal.found, found);
                    prop_assert_eq!(refusal.wanted, Wanted::Number);
                }
                other => prop_assert!(false, "expected a refusal of the cell, got {other:?}"),
            }
        }

        /// A refusal names the row the spreadsheet shows, counting the rows
        /// above the range that holds the sheet.
        #[test]
        fn a_refusal_row_is_counted_from_the_first_row_of_the_sheet(
            first in 0u32..100_000,
            offset in 0usize..1_000,
        ) {
            let range: Range<Data> = Range::new((first, 0), (first.saturating_add(10), 1));
            prop_assert_eq!(sheet_row(&range, offset), first as usize + offset + 1);
        }
    }
}
