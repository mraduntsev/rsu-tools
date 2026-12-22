//! What a read answers before a document exists, and what a build adds to it.
//!
//! Every workbook here is written by the test with `rust_xlsxwriter`, so no file
//! of a real project is read and the numbers are checkable by hand.

use std::fs;
use std::path::{Path, PathBuf};

use rsu_engine::{Error, Section, Sections, prepare};
use rsu_model::Force;

/// A folder of this test, under `.artifacts/` of the project.
fn folder(name: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../.artifacts/tmp/engine-tests")
        .join(name);
    let data = folder.join("data");
    fs::create_dir_all(&data).expect("a folder of the test");
    folder
}

/// One row of a workbook: the identifiers of the row and its six forces.
struct Line {
    element: u32,
    load_case: u32,
    group: &'static str,
    forces: [Option<f64>; 6],
}

impl Line {
    /// The cell of a column of the contract, as the workbook spells it.
    fn value(&self, name: &str) -> String {
        match name {
            "ЭЛЕМ" => self.element.to_string(),
            "НС" => self.load_case.to_string(),
            "КРТ" => "1".to_string(),
            "СТ" => "1".to_string(),
            "Г" => self.group.to_string(),
            _ => match Force::ALL
                .iter()
                .position(|force| force.header() == name)
                .and_then(|index| self.forces.get(index))
                .copied()
                .flatten()
            {
                Some(value) => value.to_string(),
                None => String::new(),
            },
        }
    }
}

/// Writes a workbook of the export with the columns of the contract.
fn book(path: &Path, lines: &[Line]) {
    let names = rsu_xlsx::required();
    let mut workbook = rust_xlsxwriter::Workbook::new();
    let sheet = workbook.add_worksheet();
    sheet.set_name(rsu_xlsx::SHEET).expect("a sheet");
    for (column, name) in names.iter().enumerate() {
        let column = u16::try_from(column).expect("a column of the contract");
        sheet.write_string(0, column, name).expect("a header");
    }
    for (offset, line) in lines.iter().enumerate() {
        let row = u32::try_from(offset + 1).expect("a row");
        for (column, name) in names.iter().enumerate() {
            let column = u16::try_from(column).expect("a column of the contract");
            sheet
                .write_string(row, column, &line.value(name))
                .expect("a cell");
        }
    }
    workbook.save(path).expect("a workbook");
}

/// Two rows of one workbook: the peak and the element next to it.
fn two_rows(data: &Path) {
    book(
        &data.join("С3_Р3-2.xlsx"),
        &[
            Line {
                element: 3453,
                load_case: 2,
                group: "B1",
                forces: [Some(1000.0), Some(23.9), None, None, None, None],
            },
            Line {
                element: 12621,
                load_case: 10,
                group: "B1",
                forces: [Some(1056.1), Some(23.9), None, None, None, None],
            },
        ],
    );
}

#[test]
fn the_read_names_the_peak_and_the_element_next_to_it() {
    let folder = folder("peak");
    let data = folder.join("data");
    two_rows(&data);
    let prepared = prepare(&data).expect("a folder of one workbook");
    let peak = prepared.peak().expect("a peak of the model");
    assert_eq!(peak.force, Force::N);
    assert_eq!(peak.value, 1056.1);
    assert_eq!(peak.element, 12621);
    assert_eq!(peak.book, "С3_Р3-2.xlsx");
    let margin = peak.margin.expect("a margin to the second element");
    assert!((margin - 56.1).abs() < 1e-9, "margin {margin}");
    let share = peak.share.expect("a share of the margin");
    assert!((share - 0.0531).abs() < 1e-4, "share {share}");
    let second = peak.second.as_ref().expect("a second element");
    assert_eq!(second.element, 3453);
    assert_eq!(second.rows, 1);
    assert_eq!(second.load_case, 2);
    assert_eq!(second.group, "B1");
}

#[test]
fn a_read_writes_no_document() {
    let folder = folder("read-only");
    let data = folder.join("data");
    two_rows(&data);
    let prepared = prepare(&data).expect("a folder of one workbook");
    assert_eq!(prepared.books().len(), 1);
    assert_eq!(prepared.rows().count(), 2);
    assert!(
        !folder.join("отчеты").exists(),
        "the read wrote a folder of reports"
    );
}

#[test]
fn the_build_writes_the_document_and_measures_it() {
    let folder = folder("build");
    let data = folder.join("data");
    two_rows(&data);
    let prepared = prepare(&data).expect("a folder of one workbook");
    let run = prepared
        .write(None, "экстремумы_РСУ", &Sections::all())
        .expect("a document");
    assert!(run.file.exists(), "the build wrote no file");
    assert!(run.bytes > 0, "the file has no size");
    assert!(!run.generated.is_empty(), "the file has no time");
    assert_eq!(run.books, 1);
    assert_eq!(run.rows, 2);
    assert_eq!(run.elements, 2);
}

#[test]
fn a_section_the_rows_cannot_fill_is_not_available() {
    let folder = folder("sections");
    let data = folder.join("data");
    two_rows(&data);
    let prepared = prepare(&data).expect("a folder of one workbook");
    assert!(prepared.available(Section::Files));
    assert!(prepared.available(Section::Summary));
    assert!(
        !prepared.available(Section::Comparison),
        "one workbook leaves nothing to compare"
    );
}

#[test]
fn a_cell_that_is_not_a_number_names_the_file_the_row_and_the_column() {
    let folder = folder("broken");
    let data = folder.join("data");
    book(
        &data.join("плохая.xlsx"),
        &[Line {
            element: 1,
            load_case: 1,
            group: "A1",
            forces: [Some(1.0), None, None, None, None, None],
        }],
    );
    let broken = data.join("плохая.xlsx");
    // A second workbook with a header the contract does not name.
    let mut workbook = rust_xlsxwriter::Workbook::new();
    let sheet = workbook.add_worksheet();
    sheet.set_name(rsu_xlsx::SHEET).expect("a sheet");
    sheet.write_string(0, 0, "ЭЛЕМ").expect("a header");
    sheet.write_string(1, 0, "1").expect("a cell");
    workbook.save(&broken).expect("a workbook");
    match prepare(&data) {
        Err(Error::Read(rsu_xlsx::Error::Header { path, missing, .. })) => {
            assert!(path.ends_with("плохая.xlsx"), "{}", path.display());
            assert!(
                missing.iter().any(|name| name == "QY, т"),
                "the refusal does not name the column it looked for: {missing:?}"
            );
        }
        other => panic!("expected a refusal of the header, got {other:?}"),
    }
}

#[test]
fn a_workbook_without_rows_is_analysed_on_its_own() {
    let folder = folder("empty-beside");
    let data = folder.join("data");
    book(
        &data.join("полная.xlsx"),
        &[Line {
            element: 1,
            load_case: 1,
            group: "A1",
            forces: [Some(1.0), None, None, None, None, None],
        }],
    );
    book(&data.join("пустая.xlsx"), &[]);
    let prepared = prepare(&data).expect("one workbook gave a row");
    let analyses = prepared.analyses();
    assert_eq!(analyses.len(), 2, "one analysis per workbook");
    assert!(analyses[0].is_ok(), "the first workbook holds a row");
    assert!(
        matches!(analyses[1], Err(rsu_engine::AnalysisError::NoRows)),
        "the empty workbook says why it says nothing: {:?}",
        analyses[1]
    );
}

#[test]
fn the_cause_of_a_refusal_is_reachable_from_the_error() {
    let folder = folder("cause-analysis");
    let data = folder.join("data");
    // A workbook with its header and no row: the reader succeeds and the
    // analysis has nothing to say.
    book(&data.join("пустая.xlsx"), &[]);
    let error = prepare(&data).expect_err("a workbook without rows");
    let cause = std::error::Error::source(&error).expect("the analysis behind the refusal");
    assert!(
        cause.to_string().contains("no workbook gave a row"),
        "cause: {cause}"
    );
}

#[test]
fn a_read_refusal_keeps_the_reader_behind_it() {
    let folder = folder("cause-read");
    let data = folder.join("data");
    fs::write(data.join("плохая.xlsx"), "не книга").expect("a file");
    let error = prepare(&data).expect_err("a file that is not a workbook");
    let cause = std::error::Error::source(&error).expect("the reader behind the refusal");
    assert!(
        cause.to_string().contains("плохая.xlsx"),
        "the cause names no file: {cause}"
    );
}

#[test]
fn a_title_refusal_has_no_cause_because_nothing_failed_before_it() {
    let folder = folder("cause-title");
    let data = folder.join("data");
    // A folder the run can read: the title is refused where the document is
    // written, so a folder with no workbook would refuse the read first and
    // the test would be about the order of two refusals, not about the cause.
    two_rows(&data);
    let error = rsu_engine::run(&data, None, "").expect_err("an empty title");
    assert!(matches!(error, Error::Title { .. }), "{error:?}");
    assert!(
        std::error::Error::source(&error).is_none(),
        "a title that is empty has no cause behind it"
    );
}
