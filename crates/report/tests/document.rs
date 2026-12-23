//! The document the report writes: the eight sections a reader checks, the page
//! field in the footer, and a header that names only the product and the title.
//!
//! Every book and every row here is built by the test, so the numbers are
//! checkable by hand and no file of a real project is read.

use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

use rsu_extremes::analyse;
use rsu_model::{Force, ForceRecord, Forces};
use rsu_report::{Book, DEFAULT_TITLE, Error, PRODUCT, Report, Section, Sections};

/// A folder of this test, under `.artifacts/` of the project.
fn folder(name: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../.artifacts/tmp/report-tests")
        .join(name);
    fs::create_dir_all(&folder).expect("a folder of the test");
    folder
}

/// One row with the forces the caller names and nothing else.
fn row(
    element: u32,
    load_case: u32,
    criterion: u32,
    group: &str,
    forces: &[(Force, f64)],
) -> ForceRecord {
    let mut values = Forces::default();
    for (force, value) in forces {
        values.set(*force, Some(*value));
    }
    ForceRecord {
        element,
        load_case,
        criterion,
        side: 1,
        group: group.to_string(),
        loadings: String::new(),
        forces: values,
        extra: Vec::new(),
    }
}

/// The six rows of two workbooks, three each.
fn rows() -> Vec<ForceRecord> {
    vec![
        row(
            3416,
            1,
            1,
            "A1",
            &[(Force::N, 447.08), (Force::Mk, -25.516)],
        ),
        row(3453, 2, 2, "B1", &[(Force::N, 1000.0), (Force::Mk, 23.924)]),
        row(3465, 3, 3, "D1", &[(Force::N, 203.3), (Force::Mk, -15.47)]),
        row(
            12621,
            10,
            1,
            "B1",
            &[(Force::N, 1056.1), (Force::Mk, 23.944)],
        ),
        row(11971, 7, 5, "A1", &[(Force::N, 649.09), (Force::Mk, 12.9)]),
        row(11966, 4, 7, "D1", &[(Force::N, 404.05), (Force::Mk, -18.4)]),
    ]
}

/// A workbook as the document names it, made of the rows the caller gives.
///
/// The analysis of the rows travels with the book: the document compares the
/// files and does not analyse them again.
fn book(file: &str, records: &[&ForceRecord]) -> Book {
    let mut elements: Vec<u32> = records.iter().map(|record| record.element).collect();
    elements.sort_unstable();
    elements.dedup();
    let range = match (elements.first(), elements.last()) {
        (Some(first), Some(last)) => Some((*first, *last)),
        _ => None,
    };
    Book {
        file: file.to_string(),
        sheet: "Стержни".to_string(),
        longest: false,
        rows: records.len(),
        elements: elements.len(),
        range,
        analysis: analyse(records.iter().copied()),
    }
}

/// The two workbooks the rows belong to, as the document names them.
fn books() -> Vec<Book> {
    let rows = rows();
    let references: Vec<&ForceRecord> = rows.iter().collect();
    vec![
        book("С3_Р3-2-1.xlsx", &references[0..3]),
        book("С3_Р3-2.xlsx", &references[3..6]),
    ]
}

/// Writes the document of the rows and returns its path.
fn document(name: &str) -> PathBuf {
    let books = books();
    let rows = rows();
    let references: Vec<&ForceRecord> = rows.iter().collect();
    let analysis = analyse(references.iter().copied()).expect("six rows");
    let target = folder(name).join(format!("{DEFAULT_TITLE}.docx"));
    let report = Report {
        books: &books,
        rows: &references,
        analysis: &analysis,
        title: DEFAULT_TITLE,
        generated: "21.12.2026 10:00",
        sections: &Sections::all(),
    };
    report.write(&target).expect("a document");
    target
}

/// Writes the document of the rows with the sections the caller chose.
fn document_of(name: &str, sections: &Sections) -> PathBuf {
    let books = books();
    let rows = rows();
    let references: Vec<&ForceRecord> = rows.iter().collect();
    let analysis = analyse(references.iter().copied()).expect("six rows");
    let target = folder(name).join(format!("{DEFAULT_TITLE}.docx"));
    let report = Report {
        books: &books,
        rows: &references,
        analysis: &analysis,
        title: DEFAULT_TITLE,
        generated: "21.12.2026 10:00",
        sections,
    };
    report.write(&target).expect("a document");
    target
}

/// One part of the package, as text.
fn part(path: &Path, name: &str) -> String {
    let file = fs::File::open(path).expect("a document");
    let mut archive = zip::ZipArchive::new(file).expect("a zip of parts");
    let mut entry = archive.by_name(name).expect("a part of the package");
    let mut text = String::new();
    entry.read_to_string(&mut text).expect("text of a part");
    text
}

/// The text of every run of a part, in the order of the part.
fn runs(xml: &str) -> Vec<String> {
    let mut texts = Vec::new();
    for chunk in xml.split("<w:t").skip(1) {
        let Some((_, rest)) = chunk.split_once('>') else {
            continue;
        };
        let Some((text, _)) = rest.split_once("</w:t>") else {
            continue;
        };
        texts.push(text.to_string());
    }
    texts
}

#[test]
fn the_document_opens_as_a_zip_and_holds_the_eight_sections() {
    let path = document("sections");
    let body = part(&path, "word/document.xml");
    for section in [
        "Прочитанные файлы",
        "Экстремумы и контекст строк",
        "Экстремумы по группам Г",
        "Экстремумы по критериям КРТ",
        "Кто держит экстремум",
        "Суммарная нагруженность строк",
        "Сводка по группе",
        "Сравнение по",
    ] {
        assert!(
            body.contains(section),
            "the document has no section {section}"
        );
    }
    for name in [
        "[Content_Types].xml",
        "_rels/.rels",
        "word/_rels/document.xml.rels",
        "word/styles.xml",
        "word/header1.xml",
        "word/footer1.xml",
    ] {
        assert!(!part(&path, name).is_empty(), "the part {name} is empty");
    }
}

#[test]
fn the_footer_holds_a_page_field_that_the_reader_computes() {
    let path = document("footer");
    let footer = part(&path, "word/footer1.xml");
    assert!(footer.contains("PAGE"), "the footer has no page field");
    assert!(
        footer.contains("w:fldCharType=\"begin\""),
        "the page number is not a field"
    );
    assert!(
        !footer.contains("стр. 1"),
        "the footer stores a page number instead of computing it"
    );
}

#[test]
fn the_header_names_the_product_and_the_title_and_nothing_else() {
    let path = document("header");
    let header = part(&path, "word/header1.xml");
    let texts = runs(&header);
    assert_eq!(texts, [PRODUCT.to_string(), DEFAULT_TITLE.to_string()]);
}

#[test]
fn a_number_carries_the_comma_and_the_grouping_of_the_contract() {
    let path = document("numbers");
    let body = part(&path, "word/document.xml");
    assert!(
        body.contains("1\u{00A0}056,1000"),
        "the peak is not written with the comma of the contract"
    );
    assert!(
        !body.contains("1056.1"),
        "the document holds a number with a dot"
    );
}

#[test]
fn every_file_has_its_own_block_of_sections() {
    let path = document("per-file");
    let body = part(&path, "word/document.xml");
    let blocks: Vec<&str> = body.split("Файл: ").skip(1).collect();
    assert_eq!(blocks.len(), 2, "the document names one block per file");
    for block in &blocks {
        assert!(
            block.contains(Section::Extremes.name()),
            "a file has no section of its extremes"
        );
        assert!(
            block.contains(Section::Summary.name()),
            "a file has no summary"
        );
        assert!(
            block.contains("Усилия:"),
            "a file does not name the forces it carries"
        );
    }
    // The first file holds 1 000,0000 as its largest N; the 1 056,1000 belongs to
    // the second one and must not be read as the peak of the first.
    assert!(
        blocks[0].contains("1\u{00A0}000,0000"),
        "the first block does not carry the peak of the first file"
    );
    assert!(
        !blocks[0].contains("1\u{00A0}056,1000"),
        "the first block carries the peak of another file"
    );
    assert!(
        blocks[1].contains("1\u{00A0}056,1000"),
        "the second block does not carry the peak of the second file"
    );
}

#[test]
fn the_row_of_a_peak_carries_all_six_forces_with_their_change() {
    let path = document("adjacent");
    let body = part(&path, "word/document.xml");
    let rows = table_rows(&body, &["усилие", "при MIN", "при MAX", "Δ"]);
    let Some(first) = rows.first() else {
        panic!("the document has no table of the adjacent forces");
    };
    // The first file holds N 447,0800, 1 000,0000 and 203,3000: its own ends are
    // 203,3000 at element 3465 and 1 000,0000 at 3453, and the change is 796,7000.
    // The 1 056,1000 of the second file is not a number of the first one, so the
    // table of the first file must not name it.
    assert_eq!(first, &["N", "203,3000", "1\u{00A0}000,0000", "796,7000"]);
    let second: Vec<String> = ["MK", "-15,4700", "23,9240", "39,3940"]
        .iter()
        .map(|cell| (*cell).to_string())
        .collect();
    assert_eq!(rows.get(1), Some(&second));
    assert_eq!(rows.len(), 6, "not every force of the row is named");
}

/// The data rows of the first table whose header is `header`.
fn table_rows(body: &str, header: &[&str]) -> Vec<Vec<String>> {
    for table in body.split("<w:tbl>").skip(1) {
        let Some((first, rest)) = table.split_once("</w:tr>") else {
            continue;
        };
        if texts(first) != header {
            continue;
        }
        let mut rows = Vec::new();
        for row in rest.split("</w:tr>") {
            if !row.contains("<w:tc>") {
                continue;
            }
            rows.push(texts(row));
        }
        return rows;
    }
    Vec::new()
}

/// The text of every cell of one row, in the order of the row.
fn texts(row: &str) -> Vec<String> {
    row.split("<w:tc>")
        .skip(1)
        .map(|cell| runs(cell).join(""))
        .collect()
}

#[test]
fn a_section_that_is_turned_off_is_not_written() {
    let sections = Sections::all().without(Section::ByGroup);
    let path = document_of("without-group", &sections);
    let body = part(&path, "word/document.xml");
    assert!(
        !body.contains("Экстремумы по группам Г"),
        "the document holds a section that was turned off"
    );
    assert!(
        body.contains("Сводка по группе"),
        "the document lost a section that was left on"
    );
}

#[test]
fn a_base_within_the_tolerance_of_zero_gives_no_share() {
    let base_rows = vec![row(1, 1, 1, "A1", &[(Force::N, 1e-12)])];
    let base_references: Vec<&ForceRecord> = base_rows.iter().collect();
    let rows = vec![row(1, 1, 1, "A1", &[(Force::N, 1.0)])];
    let references: Vec<&ForceRecord> = rows.iter().collect();
    let books = vec![
        book("С3_Р3-2-1.xlsx", &base_references),
        book("С3_Р3-2.xlsx", &references),
    ];
    let all: Vec<&ForceRecord> = base_references
        .iter()
        .chain(references.iter())
        .copied()
        .collect();
    let analysis = analyse(all.iter().copied()).expect("two rows");
    let target = folder("tolerance-share").join(format!("{DEFAULT_TITLE}.docx"));
    let report = Report {
        books: &books,
        rows: &all,
        analysis: &analysis,
        title: DEFAULT_TITLE,
        generated: "22.12.2026 10:00",
        sections: &Sections::all(),
    };
    report.write(&target).expect("a document");
    let body = part(&target, "word/document.xml");
    let header = [
        "файл",
        "усилие",
        "строк",
        "min",
        "max",
        "размах",
        "Δmax",
        "Δmin",
    ];
    let row = table_rows(&body, &header)
        .into_iter()
        .find(|cells| cells.first().map(String::as_str) == Some("С3_Р3-2.xlsx"))
        .expect("the second file in the comparison");
    assert_eq!(
        row.get(6).map(String::as_str),
        Some("—"),
        "a base of 1e-12 is a zero, so there is no share to write"
    );
}

#[test]
fn a_mean_within_the_tolerance_of_zero_gives_no_ratio() {
    let rows = vec![
        row(1, 1, 1, "A1", &[(Force::N, -1.0)]),
        row(2, 1, 2, "A1", &[(Force::N, 1.0)]),
        row(3, 1, 3, "A1", &[(Force::N, 1e-9)]),
    ];
    let references: Vec<&ForceRecord> = rows.iter().collect();
    let analysis = analyse(references.iter().copied()).expect("three rows");
    let books = vec![book("С3_Р3-2-1.xlsx", &references)];
    let target = folder("tolerance-ratio").join(format!("{DEFAULT_TITLE}.docx"));
    let report = Report {
        books: &books,
        rows: &references,
        analysis: &analysis,
        title: DEFAULT_TITLE,
        generated: "22.12.2026 10:00",
        sections: &Sections::all(),
    };
    report.write(&target).expect("a document");
    let body = part(&target, "word/document.xml");
    let header = [
        "усилие",
        "ед",
        "n",
        "min",
        "max",
        "размах",
        "среднее",
        "σ",
        "σ/ср",
        "p25",
        "p50",
        "p75",
        "p01",
        "p99",
        "~0",
    ];
    let row = table_rows(&body, &header)
        .into_iter()
        .find(|cells| cells.first().map(String::as_str) == Some("N"))
        .expect("the axial force in the summary");
    assert_eq!(
        row.get(8).map(String::as_str),
        Some("—"),
        "a mean of 3e-10 is a zero, so the ratio has nothing to divide by"
    );
}

#[test]
fn the_numbers_of_the_prose_come_from_the_rows_they_describe() {
    let rows = rows();
    let three: Vec<&ForceRecord> = rows.iter().take(3).collect();
    let analysis = analyse(three.iter().copied()).expect("three rows");
    let books = vec![book("С3_Р3-2-1.xlsx", &three)];
    let target = folder("prose-numbers").join(format!("{DEFAULT_TITLE}.docx"));
    let report = Report {
        books: &books,
        rows: &three,
        analysis: &analysis,
        title: DEFAULT_TITLE,
        generated: "22.12.2026 10:00",
        sections: &Sections::all(),
    };
    report.write(&target).expect("a document");
    let body = part(&target, "word/document.xml");
    assert!(
        body.contains("топ-3"),
        "three rows are a window of three criteria and three rows"
    );
    assert!(
        !body.contains("топ-100"),
        "the window of the donors is the rows it counted, not the largest it can be"
    );
    assert!(
        !body.contains("топ-5"),
        "five is the default length of a table, not the count of this set"
    );
}

#[test]
fn the_numbers_in_the_criteria_headings_count_their_own_tables() {
    let rows = vec![
        row(1, 1, 1, "A1", &[(Force::N, -5.0), (Force::Mk, 1.0)]),
        row(2, 1, 2, "A1", &[(Force::N, 3.0)]),
        row(3, 1, 3, "A1", &[(Force::N, 10.0)]),
    ];
    let references: Vec<&ForceRecord> = rows.iter().collect();
    let analysis = analyse(references.iter().copied()).expect("three rows");
    let books = vec![book("С3_Р3-2-1.xlsx", &references)];
    let target = folder("numbers-per-force").join(format!("{DEFAULT_TITLE}.docx"));
    let report = Report {
        books: &books,
        rows: &references,
        analysis: &analysis,
        title: DEFAULT_TITLE,
        generated: "22.12.2026 10:00",
        sections: &Sections::all(),
    };
    report.write(&target).expect("a document");
    let body = part(&target, "word/document.xml");
    assert!(
        body.contains("(топ-3)"),
        "the axial force has three criteria"
    );
    assert!(
        body.contains("(топ-1)"),
        "the bending moment has one criterion, and its heading says so"
    );
}

#[test]
fn the_list_of_sections_in_the_title_block_names_only_the_sections_it_holds() {
    let sections = Sections::all().without(Section::Held);
    let path = document_of("list-without-held", &sections);
    let body = part(&path, "word/document.xml");
    assert!(
        !body.contains("Кто держит экстремум"),
        "the list of the title block names a section that was turned off"
    );
    assert!(
        body.contains("Суммарная нагруженность строк"),
        "the list of the title block lost a section that was left on"
    );
}

#[test]
fn the_note_about_the_comparison_follows_the_sections_it_names() {
    let sections = Sections::all().without(Section::Comparison);
    let path = document_of("without-comparison", &sections);
    let body = part(&path, "word/document.xml");
    assert!(
        !body.contains("сводное сравнение"),
        "the title block promises a comparison that the document does not hold"
    );
}

#[test]
fn the_list_of_sections_of_a_single_file_has_no_comparison() {
    let books = books();
    let rows = rows();
    let references: Vec<&ForceRecord> = rows.iter().collect();
    let one: Vec<Book> = books.iter().take(1).cloned().collect();
    let only: Vec<&ForceRecord> = references.iter().take(3).copied().collect();
    let analysis = analyse(only.iter().copied()).expect("three rows");
    let target = folder("list-of-one-book").join(format!("{DEFAULT_TITLE}.docx"));
    let report = Report {
        books: &one,
        rows: &only,
        analysis: &analysis,
        title: DEFAULT_TITLE,
        generated: "22.12.2026 10:00",
        sections: &Sections::all(),
    };
    report.write(&target).expect("a document");
    let body = part(&target, "word/document.xml");
    assert!(
        !body.contains("Сравнение по файлам"),
        "one file leaves nothing to compare, so the list must not name it"
    );
}

#[test]
fn the_files_and_the_peak_are_written_even_when_the_selection_omits_them() {
    let sections = Sections::all()
        .without(Section::Files)
        .without(Section::Extremes);
    let path = document_of("always", &sections);
    let body = part(&path, "word/document.xml");
    for section in ["Прочитанные файлы", "Экстремумы и контекст строк"]
    {
        assert!(
            body.contains(section),
            "the document lost the section {section}, which cannot be turned off"
        );
    }
}

#[test]
fn the_group_section_of_rows_with_an_empty_group_is_not_available() {
    let rows = vec![
        row(1, 1, 1, "", &[(Force::N, -5.0)]),
        row(2, 1, 1, "", &[(Force::N, 3.0)]),
    ];
    let references: Vec<&ForceRecord> = rows.iter().collect();
    let analysis = analyse(references.iter().copied()).expect("two rows");
    let books = vec![book("С3_Р3-2-1.xlsx", &references)];
    let report = Report {
        books: &books,
        rows: &references,
        analysis: &analysis,
        title: DEFAULT_TITLE,
        generated: "22.12.2026 10:00",
        sections: &Sections::all(),
    };
    assert!(
        !report.holds(Section::ByGroup),
        "an empty Г names no group, so the section has nothing to show"
    );
}

#[test]
fn a_section_with_nothing_to_say_is_not_available() {
    let books = books();
    let rows = rows();
    let references: Vec<&ForceRecord> = rows.iter().collect();
    let analysis = analyse(references.iter().copied()).expect("six rows");
    let report = Report {
        books: &books,
        rows: &references,
        analysis: &analysis,
        title: DEFAULT_TITLE,
        generated: "21.12.2026 10:00",
        sections: &Sections::all(),
    };
    assert!(report.holds(Section::Files));
    assert!(report.holds(Section::Summary));
    assert!(
        report.holds(Section::Comparison),
        "two books make a comparison possible"
    );
    let one: Vec<Book> = books.iter().take(1).cloned().collect();
    let only: Vec<&ForceRecord> = references.iter().take(3).copied().collect();
    let small = analyse(only.iter().copied()).expect("three rows");
    let single = Report {
        books: &one,
        rows: &only,
        analysis: &small,
        title: DEFAULT_TITLE,
        generated: "21.12.2026 10:00",
        sections: &Sections::all(),
    };
    assert!(
        !single.holds(Section::Comparison),
        "one book leaves nothing to compare"
    );
}

#[test]
fn a_report_of_one_book_has_no_comparison() {
    let books = books();
    let rows = rows();
    let references: Vec<&ForceRecord> = rows.iter().take(3).collect();
    let analysis = analyse(references.iter().copied()).expect("three rows");
    let target = folder("one-book").join("один.docx");
    let one: Vec<Book> = books.iter().take(1).cloned().collect();
    let report = Report {
        books: &one,
        rows: &references,
        analysis: &analysis,
        title: "один",
        generated: "21.12.2026 10:00",
        sections: &Sections::all(),
    };
    report.write(&target).expect("a document");
    let body = part(&target, "word/document.xml");
    assert!(!body.contains("Сравнение по"));
}

#[test]
fn a_file_without_rows_is_named_and_does_not_count_in_the_heading() {
    let rows = rows();
    let references: Vec<&ForceRecord> = rows.iter().collect();
    let analysis = analyse(references.iter().copied()).expect("six rows");
    let books = [
        book("первый.xlsx", &references[0..2]),
        book("второй.xlsx", &references[2..4]),
        book("пустой-1.xlsx", &[]),
        book("третий.xlsx", &references[4..6]),
        book("пустой-2.xlsx", &[]),
    ];
    let target = folder("empty-book").join("сравнение.docx");
    let report = Report {
        books: &books,
        rows: &references,
        analysis: &analysis,
        title: "сравнение",
        generated: "21.12.2026 10:00",
        sections: &Sections::all(),
    };
    report.write(&target).expect("a document");
    let body = part(&target, "word/document.xml");
    assert!(
        body.contains("Сравнение по 3 файлам"),
        "the heading counts the files of the table, not the files read"
    );
    assert!(
        !body.contains("Сравнение по 5 файлам"),
        "five files were read and three gave a comparison"
    );
    for file in ["пустой-1.xlsx", "пустой-2.xlsx"] {
        assert!(
            body.contains(&format!("{file} — строк нет")),
            "the file {file} left the table without a word"
        );
    }
}

#[test]
fn rows_that_are_not_the_rows_of_the_books_are_refused() {
    let books = books();
    let rows = rows();
    let references: Vec<&ForceRecord> = rows.iter().take(5).collect();
    let analysis = analyse(references.iter().copied()).expect("five rows");
    let target = folder("mismatch").join("ошибка.docx");
    let report = Report {
        books: &books,
        rows: &references,
        analysis: &analysis,
        title: "ошибка",
        generated: "21.12.2026 10:00",
        sections: &Sections::all(),
    };
    assert!(matches!(
        report.write(&target),
        Err(Error::Rows { books: 6, rows: 5 })
    ));
    assert!(!target.exists(), "a refused run wrote a file");
}

#[test]
fn a_name_of_the_export_cannot_break_the_document() {
    let rows = [row(
        1,
        1,
        1,
        "A&B <группа>",
        &[(Force::N, 1.0), (Force::Mk, 2.0)],
    )];
    let references: Vec<&ForceRecord> = rows.iter().collect();
    let analysis = analyse(references.iter().copied()).expect("one row");
    let books = [book("книга.xlsx", &references)];
    let target = folder("escaping").join("экранирование.docx");
    let report = Report {
        books: &books,
        rows: &references,
        analysis: &analysis,
        title: "экранирование",
        generated: "21.12.2026 10:00",
        sections: &Sections::all(),
    };
    report.write(&target).expect("a document");
    let body = part(&target, "word/document.xml");
    assert!(body.contains("A&amp;B &lt;группа&gt;"));
    assert!(!body.contains("A&B <группа>"));
}

#[test]
fn a_control_character_and_a_line_feed_do_not_break_the_document() {
    let mut record = row(
        1,
        1,
        1,
        "A1\u{0}\u{7}\u{1b}",
        &[(Force::N, 1.0), (Force::Mk, 2.0)],
    );
    record.loadings = "1...15\n22".to_string();
    let rows = [record];
    let references: Vec<&ForceRecord> = rows.iter().collect();
    let analysis = analyse(references.iter().copied()).expect("one row");
    let books = [book("книга.xlsx", &references)];
    let target = folder("control").join("управляющие.docx");
    let report = Report {
        books: &books,
        rows: &references,
        analysis: &analysis,
        title: "управляющие",
        generated: "21.12.2026 10:00",
        sections: &Sections::all(),
    };
    report.write(&target).expect("a document");
    let body = part(&target, "word/document.xml");
    let forbidden: Vec<char> = body
        .chars()
        .filter(|character| matches!(character, '\u{0}'..='\u{8}' | '\u{b}' | '\u{c}' | '\u{e}'..='\u{1f}' | '\u{fffe}' | '\u{ffff}'))
        .collect();
    assert!(
        forbidden.is_empty(),
        "characters XML 1.0 forbids: {forbidden:?}"
    );
    assert!(body.contains("A1"), "the text around them is kept");
    assert!(
        body.contains("<w:br/>"),
        "the line feed is a break, not a space"
    );
}

#[test]
fn the_writer_answers_with_the_number_of_tables_the_package_carries() {
    let books = books();
    let rows = rows();
    let references: Vec<&ForceRecord> = rows.iter().collect();
    let analysis = analyse(references.iter().copied()).expect("six rows");
    let target = folder("tables").join(format!("{DEFAULT_TITLE}.docx"));
    let report = Report {
        books: &books,
        rows: &references,
        analysis: &analysis,
        title: DEFAULT_TITLE,
        generated: "21.12.2026 10:00",
        sections: &Sections::all(),
    };
    let tables = report.write(&target).expect("a document");
    let body = part(&target, "word/document.xml");
    assert!(tables > 0, "a document of no tables");
    assert_eq!(tables, body.matches("<w:tbl>").count());
}

/// The text of every paragraph of the body, one line per paragraph, in the
/// order a reader meets them.
///
/// A snapshot of this text changes when a heading, a sentence, a number or the
/// order of the sections changes, and it holds no XML that a reader cannot read.
fn paragraphs(xml: &str) -> String {
    let mut lines = Vec::new();
    for chunk in xml.split("<w:p>").skip(1) {
        let Some((paragraph, _)) = chunk.split_once("</w:p>") else {
            continue;
        };
        let text = runs(paragraph).join("");
        if !text.is_empty() {
            lines.push(text);
        }
    }
    lines.join("\n")
}

#[test]
fn the_text_of_the_document_matches_its_snapshot() {
    let path = document("snapshot");
    let body = part(&path, "word/document.xml");
    insta::assert_snapshot!(paragraphs(&body));
}

#[test]
fn the_text_of_a_document_of_one_file_matches_its_snapshot() {
    let rows = rows();
    let references: Vec<&ForceRecord> = rows[0..3].iter().collect();
    let analysis = analyse(references.iter().copied()).expect("three rows");
    let books = [book("РЎ3_Р 3-2-1.xlsx", &references)];
    let target = folder("snapshot-one-file").join(format!("{DEFAULT_TITLE}.docx"));
    let report = Report {
        books: &books,
        rows: &references,
        analysis: &analysis,
        title: DEFAULT_TITLE,
        generated: "21.12.2026 10:00",
        sections: &Sections::all(),
    };
    report.write(&target).expect("a document");
    let body = part(&target, "word/document.xml");
    insta::assert_snapshot!(paragraphs(&body));
}
