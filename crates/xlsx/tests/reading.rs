//! Reading the workbooks of the governing combinations.
//!
//! Every workbook here is built by the test: no file of a real project is
//! read, and no test needs the reference set to pass.

use std::fs;
use std::path::{Path, PathBuf};

use rsu_model::Force;
use rsu_xlsx::{Error, Wanted, read_folder, read_workbook};
use rust_xlsxwriter::Workbook as Writer;

/// A cell of a workbook a test builds.
enum Cell<'a> {
    /// Text, the way the export spells a group or a set of loadings.
    Text(&'a str),
    /// A number.
    Number(f64),
    /// A cell with nothing in it.
    Empty,
}

/// A folder of this test, under `.artifacts/` of the project.
fn folder(name: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../.artifacts/tmp/xlsx-tests")
        .join(name);
    fs::create_dir_all(&folder).expect("a folder for the test");
    folder
}

/// Writes a workbook of the given sheets and rows.
fn write(path: &Path, sheets: &[(&str, Vec<Vec<Cell<'_>>>)]) {
    let mut book = Writer::new();
    for (name, rows) in sheets {
        let sheet = book.add_worksheet().set_name(*name).expect("a sheet name");
        for (line, row) in rows.iter().enumerate() {
            for (column, cell) in row.iter().enumerate() {
                let line = line as u32;
                let column = column as u16;
                match cell {
                    Cell::Text(text) => {
                        sheet.write_string(line, column, *text).expect("a text");
                    }
                    Cell::Number(value) => {
                        sheet.write_number(line, column, *value).expect("a number");
                    }
                    Cell::Empty => {}
                }
            }
        }
    }
    book.save(path).expect("a workbook");
}

/// The header of the reference export.
fn header() -> Vec<Cell<'static>> {
    [
        "ЭЛЕМ",
        "НС",
        "КРТ",
        "СТ",
        "КС",
        "Г",
        "N, т",
        "MK, т*м",
        "MY, т*м",
        "QZ, т",
        "MZ, т*м",
        "QY, т",
        "ЗАГРУЖЕНИЯ",
    ]
    .iter()
    .map(|name| Cell::Text(name))
    .collect()
}

/// One row of the export, with the axial force given by the caller.
fn row(element: f64, axial: Cell<'_>) -> Vec<Cell<'_>> {
    vec![
        Cell::Number(element),
        Cell::Number(1.0),
        Cell::Number(2.0),
        Cell::Number(1.0),
        Cell::Empty,
        Cell::Text("A1"),
        axial,
        Cell::Number(-25.534),
        Cell::Number(12.935),
        Cell::Number(3.9023),
        Cell::Number(18.51),
        Cell::Number(4.9357),
        Cell::Text("1...15 22"),
    ]
}

/// The thirteen columns and one row of data, under the sheet `Стержни`.
fn one_row(name: &str) -> PathBuf {
    let path = folder(name).join("С3_Р3-2.xlsx");
    write(
        &path,
        &[(
            "Стержни",
            vec![header(), row(12621.0, Cell::Number(1056.1))],
        )],
    );
    path
}

#[test]
fn a_book_of_the_governing_combinations_reads_its_columns_and_rows() {
    let path = one_row("one-row");
    let book = read_workbook(&path).expect("a workbook of the export");
    assert_eq!(book.file(), "С3_Р3-2.xlsx");
    assert_eq!(book.sheet(), "Стержни");
    assert!(!book.chosen_longest());
    assert_eq!(book.header().len(), 13);
    assert_eq!(book.rows(), 1);
    let record = book.records().first().expect("one row");
    assert_eq!(record.element, 12621);
    assert_eq!(record.load_case, 1);
    assert_eq!(record.criterion, 2);
    assert_eq!(record.side, 1);
    assert_eq!(record.group, "A1");
    assert_eq!(record.loadings, "1...15 22");
    assert_eq!(record.force(Force::N), Some(1056.1));
    assert_eq!(record.force(Force::Mk), Some(-25.534));
}

#[test]
fn an_empty_force_cell_is_not_zero() {
    let path = folder("empty-force").join("С3_Р3-2.xlsx");
    write(
        &path,
        &[("Стержни", vec![header(), row(12621.0, Cell::Empty)])],
    );
    let book = read_workbook(&path).expect("a workbook of the export");
    let record = book.records().first().expect("one row");
    assert_eq!(record.force(Force::N), None);
    assert_eq!(record.force(Force::Qy), Some(4.9357));
}

#[test]
fn workbooks_are_read_in_the_numeric_order_of_their_names() {
    // A folder of workbooks is named by numbers: `book10` follows `book2`, and
    // a lexicographic order would put it first. The comparison of the report is
    // made against the first file, so the order decides which file that is.
    let folder = folder("numeric-order");
    for name in ["book10.xlsx", "book2.xlsx", "book1.xlsx"] {
        let path = folder.join(name);
        write(
            &path,
            &[("Стержни", vec![header(), row(1.0, Cell::Number(1.0))])],
        );
    }
    let books = read_folder(&folder).expect("three workbooks");
    let names: Vec<&str> = books.iter().map(|book| book.file()).collect();
    assert_eq!(names, vec!["book1.xlsx", "book2.xlsx", "book10.xlsx"]);
}

#[test]
fn a_text_cell_that_is_not_a_finite_number_is_a_refusal() {
    // `NaN` and `1e400` parse as `f64`: the first is not a number at all, the
    // second is past the largest one. Either would poison the column of every
    // statistic downstream, so the reader refuses the cell it found.
    for text in ["NaN", "1e400", "inf"] {
        let path = folder("not-finite").join(format!("С3_Р3-2-{text}.xlsx"));
        write(
            &path,
            &[("Стержни", vec![header(), row(12621.0, Cell::Text(text))])],
        );
        match read_workbook(&path) {
            Err(Error::Row(refusal)) => {
                assert_eq!(refusal.row, 2, "the refusal names the row of the sheet");
                assert_eq!(refusal.column, "N, т");
                assert_eq!(refusal.found, text, "the refusal quotes the cell");
                assert_eq!(refusal.wanted, Wanted::Number);
            }
            other => panic!("expected a refusal of the cell, got {other:?}"),
        }
    }
}

#[test]
fn a_book_without_the_named_sheet_reads_the_longest_one_and_says_so() {
    let path = folder("longest-sheet").join("С3_Р3-2.xlsx");
    write(
        &path,
        &[
            ("Итоги", vec![header()]),
            (
                "Выгрузка",
                vec![
                    header(),
                    row(1.0, Cell::Number(1.0)),
                    row(2.0, Cell::Number(2.0)),
                ],
            ),
        ],
    );
    let book = read_workbook(&path).expect("a workbook of the export");
    assert_eq!(book.sheet(), "Выгрузка");
    assert!(book.chosen_longest());
    assert_eq!(book.rows(), 2);
}

#[test]
fn a_header_without_a_force_column_is_an_error_with_the_header_it_found() {
    let path = folder("no-force-column").join("С3_Р3-2.xlsx");
    let mut short = header();
    short.remove(11);
    write(
        &path,
        &[("Стержни", vec![short, row(12621.0, Cell::Number(1056.1))])],
    );
    match read_workbook(&path) {
        Err(Error::Header { missing, found, .. }) => {
            assert_eq!(missing, vec!["QY, т".to_string()]);
            assert!(found.contains(&"N, т".to_string()));
        }
        other => panic!("expected a header error, got {other:?}"),
    }
}

#[test]
fn the_load_case_set_column_is_required_although_it_carries_nothing() {
    let path = folder("no-load-case-set").join("С3_Р3-2.xlsx");
    let mut short = header();
    short.remove(4);
    write(
        &path,
        &[("Стержни", vec![short, row(12621.0, Cell::Number(1056.1))])],
    );
    match read_workbook(&path) {
        Err(Error::Header { missing, .. }) => assert_eq!(missing, vec!["КС".to_string()]),
        other => panic!("expected a header error, got {other:?}"),
    }
}

#[test]
fn a_row_whose_element_is_not_a_whole_number_is_an_error_with_its_row() {
    let path = folder("fractional-element").join("С3_Р3-2.xlsx");
    write(
        &path,
        &[("Стержни", vec![header(), row(12.5, Cell::Number(1056.1))])],
    );
    match read_workbook(&path) {
        Err(Error::Row(refusal)) => {
            assert_eq!(refusal.row, 2);
            assert_eq!(refusal.column, "ЭЛЕМ");
            assert_eq!(refusal.found, "12.5");
            assert_eq!(refusal.wanted, Wanted::Whole);
        }
        other => panic!("expected a row error, got {other:?}"),
    }
}

#[test]
fn a_refusal_names_the_row_number_of_the_sheet_not_the_offset_of_the_range() {
    let path = folder("row-below-the-first").join("С3_Р3-2.xlsx");
    // Two empty rows above the header: the range of the sheet begins at the
    // third row, so the offset inside the range is not the row of the sheet.
    write(
        &path,
        &[(
            "Стержни",
            vec![
                Vec::new(),
                Vec::new(),
                header(),
                row(12.5, Cell::Number(1056.1)),
            ],
        )],
    );
    match read_workbook(&path) {
        Err(Error::Row(refusal)) => assert_eq!(
            refusal.row, 4,
            "the header is on row 3 of the sheet, so the row below it is row 4"
        ),
        other => panic!("expected a row error, got {other:?}"),
    }
}

#[test]
fn the_row_number_of_a_refusal_is_the_row_of_the_sheet_under_a_title() {
    let path = folder("row-under-a-title").join("С3_Р3-2.xlsx");
    write(
        &path,
        &[(
            "Стержни",
            vec![
                vec![Cell::Text("Выгрузка РСУ")],
                Vec::new(),
                header(),
                row(12.5, Cell::Number(1056.1)),
            ],
        )],
    );
    match read_workbook(&path) {
        Err(Error::Row(refusal)) => assert_eq!(refusal.row, 4, "the header is on row 3"),
        other => panic!("expected a row error, got {other:?}"),
    }
}

#[test]
fn a_text_in_a_force_column_is_an_error_with_the_text() {
    let path = folder("text-in-force").join("С3_Р3-2.xlsx");
    write(
        &path,
        &[("Стержни", vec![header(), row(12621.0, Cell::Text("н/д"))])],
    );
    match read_workbook(&path) {
        Err(Error::Row(refusal)) => {
            assert_eq!(refusal.column, "N, т");
            assert_eq!(refusal.found, "н/д");
            assert_eq!(refusal.wanted, Wanted::Number);
        }
        other => panic!("expected a row error, got {other:?}"),
    }
}

#[test]
fn a_column_of_numbers_the_contract_does_not_name_is_read_as_an_extra_force() {
    let path = folder("extra-force").join("С3_Р3-2.xlsx");
    let mut wide = header();
    wide.push(Cell::Text("QX, т"));
    let mut wide_row = row(12621.0, Cell::Number(1056.1));
    wide_row.push(Cell::Number(7.5));
    write(&path, &[("Стержни", vec![wide, wide_row])]);
    let book = read_workbook(&path).expect("a workbook of the export");
    let record = book.records().first().expect("one row");
    assert_eq!(record.extra.len(), 1);
    let extra = record.extra.first().expect("one extra column");
    assert_eq!(extra.header, "QX, т");
    assert_eq!(extra.value, Some(7.5));
}

#[test]
fn a_column_of_text_the_contract_does_not_name_is_not_a_force() {
    let path = folder("extra-text").join("С3_Р3-2.xlsx");
    let mut wide = header();
    wide.push(Cell::Text("ПРИМЕЧАНИЕ"));
    let mut wide_row = row(12621.0, Cell::Number(1056.1));
    wide_row.push(Cell::Text("низ"));
    write(&path, &[("Стержни", vec![wide, wide_row])]);
    let book = read_workbook(&path).expect("a workbook of the export");
    let record = book.records().first().expect("one row");
    assert!(record.extra.is_empty());
}

#[test]
fn the_elements_of_a_book_are_unique_and_in_order() {
    let path = folder("elements").join("С3_Р3-2.xlsx");
    write(
        &path,
        &[(
            "Стержни",
            vec![
                header(),
                row(5.0, Cell::Number(1.0)),
                row(5.0, Cell::Number(2.0)),
                row(3.0, Cell::Number(3.0)),
            ],
        )],
    );
    let book = read_workbook(&path).expect("a workbook of the export");
    assert_eq!(book.elements(), [3, 5]);
    assert_eq!(book.element_range(), Some((3, 5)));
    assert_eq!(book.rows(), 3);
}

#[test]
fn a_row_of_only_empty_cells_is_not_a_record() {
    let path = folder("blank-row").join("С3_Р3-2.xlsx");
    write(
        &path,
        &[(
            "Стержни",
            vec![
                header(),
                row(1.0, Cell::Number(1.0)),
                Vec::new(),
                row(2.0, Cell::Number(2.0)),
            ],
        )],
    );
    let book = read_workbook(&path).expect("a workbook of the export");
    assert_eq!(book.rows(), 2);
}

#[test]
fn a_row_above_the_header_is_skipped() {
    let path = folder("title-row").join("С3_Р3-2.xlsx");
    write(
        &path,
        &[(
            "Стержни",
            vec![
                vec![Cell::Text("Выгрузка РСУ")],
                header(),
                row(12621.0, Cell::Number(1056.1)),
            ],
        )],
    );
    let book = read_workbook(&path).expect("a workbook of the export");
    assert_eq!(book.rows(), 1);
    assert_eq!(book.header().len(), 13);
}

#[test]
fn a_folder_without_a_workbook_is_an_error_naming_it() {
    let empty = folder("empty-folder");
    match read_folder(&empty) {
        Err(Error::NoWorkbooks { path }) => assert_eq!(path, empty),
        other => panic!("expected a folder error, got {other:?}"),
    }
}

#[test]
fn a_folder_that_does_not_exist_is_an_error_naming_it() {
    let missing = folder("missing-folder").join("nowhere");
    match read_folder(&missing) {
        Err(Error::Folder { path, .. }) => assert_eq!(path, missing),
        other => panic!("expected a folder error, got {other:?}"),
    }
}

#[test]
fn a_file_that_is_not_a_spreadsheet_is_an_error_naming_it() {
    let path = folder("not-a-book").join("С3_Р3-2.xlsx");
    fs::write(&path, "это не книга").expect("a file");
    match read_workbook(&path) {
        Err(Error::Open { path: named, .. }) => assert_eq!(named, path),
        other => panic!("expected an open error, got {other:?}"),
    }
}

#[test]
fn the_books_of_a_folder_are_read_in_the_order_of_their_names() {
    let folder = folder("two-books");
    for name in ["б.xlsx", "а.xlsx"] {
        write(
            &folder.join(name),
            &[(
                "Стержни",
                vec![header(), row(12621.0, Cell::Number(1056.1))],
            )],
        );
    }
    fs::write(folder.join("заметка.txt"), "не книга").expect("a file");
    let books = read_folder(&folder).expect("two workbooks");
    let names: Vec<&str> = books.iter().map(|book| book.file()).collect();
    assert_eq!(names, ["а.xlsx", "б.xlsx"]);
}

#[test]
fn the_lock_file_of_an_open_workbook_is_not_a_workbook() {
    let folder = folder("lock-file");
    write(
        &folder.join("С3_Р3-2.xlsx"),
        &[(
            "Стержни",
            vec![header(), row(12621.0, Cell::Number(1056.1))],
        )],
    );
    // Excel writes this beside a workbook it has open: two bytes of the name,
    // then binary. It carries the extension of a workbook and no sheet.
    fs::write(folder.join("~$С3_Р3-2.xlsx"), [0u8, 1, 2, 3]).expect("a lock file");
    let books = read_folder(&folder).expect("one workbook");
    let names: Vec<&str> = books.iter().map(|book| book.file()).collect();
    assert_eq!(names, ["С3_Р3-2.xlsx"]);
}

#[test]
fn a_workbook_that_stops_the_folder_stops_the_run() {
    let folder = folder("one-bad-of-two");
    write(
        &folder.join("а.xlsx"),
        &[(
            "Стержни",
            vec![header(), row(12621.0, Cell::Number(1056.1))],
        )],
    );
    let mut short = header();
    short.remove(11);
    write(
        &folder.join("б.xlsx"),
        &[("Стержни", vec![short, row(12621.0, Cell::Number(1056.1))])],
    );
    match read_folder(&folder) {
        Err(Error::Header { path, .. }) => assert!(path.ends_with("б.xlsx")),
        other => panic!("expected a header error, got {other:?}"),
    }
}

/// The rows of a folder are walked in one place: the engine, the command line
/// and the report take the order of the model from the reader, so two of them
/// cannot name row 7 of the model differently.
#[test]
fn the_rows_of_a_folder_are_walked_in_one_place() {
    let mut walks = 0;
    for source in [
        include_str!("../src/book.rs"),
        include_str!("../../engine/src/lib.rs"),
        include_str!("../../../apps/rsu-tools-cli/src/lib.rs"),
    ] {
        let production = source.split("#[cfg(test)]").next().unwrap_or_default();
        walks += production.matches("flat_map").count();
    }
    assert_eq!(
        walks, 1,
        "the rows of a folder are walked in {walks} places"
    );
}

/// The headers of the contract are built once per workbook: a second call
/// would build the same thirteen strings again for every file of the folder.
#[test]
fn the_names_of_the_contract_are_built_once_per_book() {
    let production = include_str!("../src/book.rs")
        .split("#[cfg(test)]")
        .next()
        .unwrap_or_default();
    let built = production.matches("columns::required()").count();
    assert_eq!(
        built, 1,
        "the headers of the contract are built {built} times per book"
    );
}
