//! The run: a folder of workbooks in, one document out.
//!
//! The workbooks are built by the test, so no file of a real project is read.

use std::fs;
use std::path::{Path, PathBuf};

use rsu_engine::{Error, run};
use rust_xlsxwriter::Workbook as Writer;

/// A folder of this test, under `.artifacts/` of the project.
fn folder(name: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../.artifacts/tmp/engine-tests")
        .join(name);
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).expect("a folder of the test");
    folder
}

/// The header of the reference export.
fn header() -> Vec<&'static str> {
    vec![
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
}

/// Writes one workbook of two rows, with the peak the caller names.
fn book(folder: &Path, name: &str, element: f64, peak: f64) {
    let path = folder.join(name);
    let mut writer = Writer::new();
    let sheet = writer
        .add_worksheet()
        .set_name("Стержни")
        .expect("a sheet name");
    for (column, title) in header().iter().enumerate() {
        sheet
            .write_string(0, column as u16, *title)
            .expect("a header");
    }
    for (line, (element, axial)) in [(element, peak), (element + 1.0, peak / 2.0)]
        .iter()
        .enumerate()
    {
        let line = line as u32 + 1;
        sheet.write_number(line, 0, *element).expect("an element");
        sheet.write_number(line, 1, 1.0).expect("a load case");
        sheet.write_number(line, 2, 2.0).expect("a criterion");
        sheet.write_number(line, 3, 1.0).expect("a side");
        sheet.write_string(line, 5, "A1").expect("a group");
        sheet.write_number(line, 6, *axial).expect("an axial force");
        for column in 7..12 {
            sheet
                .write_number(line, column, 1.0)
                .expect("a force of the row");
        }
        sheet
            .write_string(line, 12, "1...15")
            .expect("a set of loadings");
    }
    writer.save(&path).expect("a workbook");
}

#[test]
fn one_command_reads_the_folder_and_writes_the_document() {
    let data = folder("one-run/data");
    let out = folder("one-run/out");
    book(&data, "С3_Р3-2-1.xlsx", 3416.0, 447.08);
    book(&data, "С3_Р3-2.xlsx", 12621.0, 1056.1);
    let written = run(&data, Some(&out), "тест").expect("a run");
    assert_eq!(written.books, 2);
    assert_eq!(written.rows, 4);
    assert_eq!(written.elements, 4);
    assert_eq!(written.file, out.join("тест.docx"));
    assert!(written.file.is_file(), "the document is not there");
    let bytes = fs::read(&written.file).expect("a document");
    assert_eq!(&bytes[..2], b"PK", "the document is not a zip");
    assert!(bytes.len() > 4096, "the document is {} bytes", bytes.len());
}

#[test]
fn the_report_goes_next_to_the_data_when_no_folder_is_named() {
    let data = folder("default-out/example");
    book(&data, "С3_Р3-2.xlsx", 12621.0, 1056.1);
    let written = run(&data, None, "экстремумы_РСУ").expect("a run");
    assert_eq!(
        written.file,
        data.parent()
            .expect("a parent folder")
            .join("отчеты/экстремумы_РСУ.docx")
    );
    assert!(written.file.is_file());
}

#[test]
fn a_folder_that_is_not_there_is_an_error_with_its_path() {
    let missing = folder("missing").join("нет");
    match run(&missing, None, "тест") {
        Err(Error::Data { path }) => assert_eq!(path, missing),
        other => panic!("expected a refusal, got {other:?}"),
    }
}

#[test]
fn a_folder_of_no_workbook_is_an_error_and_writes_nothing() {
    let data = folder("empty");
    let out = folder("empty-out");
    assert!(run(&data, Some(&out), "тест").is_err());
    assert!(!out.join("тест.docx").exists());
}
