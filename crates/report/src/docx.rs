//! The parts of a Word package, written by hand.
//!
//! A `.docx` is a zip of XML parts. The document is written here rather than by
//! a library because the footer must carry a `PAGE` field — the number is
//! computed by the reader, not stored by the writer — and the footer is the part
//! a reader checks. Seven parts are enough for a document of headings, text and
//! tables (`docs/contracts/report.md`).

use std::io::Write as _;
use std::path::Path;

use crate::error::Error;

/// The width of the page that a table may use, in twentieths of a point.
///
/// A4 is 11 906 twips wide and the margins are two centimetres, so 9 638 remain
/// for the text.
const USABLE: i32 = 9638;

/// The rules of a table, and of a header line: a thin grey line.
const RULES: &str = "<w:tblBorders>\
<w:top w:val=\"single\" w:sz=\"4\" w:space=\"0\" w:color=\"BFBFBF\"/>\
<w:left w:val=\"single\" w:sz=\"4\" w:space=\"0\" w:color=\"BFBFBF\"/>\
<w:bottom w:val=\"single\" w:sz=\"4\" w:space=\"0\" w:color=\"BFBFBF\"/>\
<w:right w:val=\"single\" w:sz=\"4\" w:space=\"0\" w:color=\"BFBFBF\"/>\
<w:insideH w:val=\"single\" w:sz=\"4\" w:space=\"0\" w:color=\"BFBFBF\"/>\
<w:insideV w:val=\"single\" w:sz=\"4\" w:space=\"0\" w:color=\"BFBFBF\"/>\
</w:tblBorders>";

/// The type of the body of the document.
const BODY_FONT: &str = "Calibri";

/// The size of a cell of a table, in half-points: 8.5 pt.
const CELL_SIZE: u32 = 17;

/// The size of the header line, in half-points: 8.5 pt.
const HEADER_SIZE: u32 = 17;

/// The size of the footer line, in half-points: 8 pt.
const FOOTER_SIZE: u32 = 16;

/// Where a cell of a table puts its text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Align {
    /// Against the left edge: a name or a sentence.
    Left,
    /// Against the right edge: a number.
    Right,
    /// In the middle: a group or a criterion.
    Center,
}

impl Align {
    /// The value of the alignment for the document.
    fn xml(self) -> &'static str {
        match self {
            Align::Left => "left",
            Align::Right => "right",
            Align::Center => "center",
        }
    }
}

/// The body of a document: the blocks between the first heading and the section
/// properties, in the order a reader meets them.
#[derive(Debug, Default)]
pub(crate) struct Body {
    xml: String,
    tables: usize,
}

/// A heading of level one, two or three.
///
/// The level is an enumeration rather than a number: the document has three
/// styles, and a fourth number would be written with the style of the third
/// without a word.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Level {
    /// The title of the document, or the heading of a file.
    One,
    /// A section of the document.
    Two,
    /// A force or a block inside a section.
    Three,
}

impl Body {
    /// An empty body.
    pub(crate) fn new() -> Self {
        Self::default()
    }

    /// How many tables the document holds, for the window and the title block.
    pub(crate) fn tables(&self) -> usize {
        self.tables
    }

    /// A heading of `level`.
    pub(crate) fn heading(&mut self, level: Level, text: &str) {
        let style = match level {
            Level::One => "Heading1",
            Level::Two => "Heading2",
            Level::Three => "Heading3",
        };
        self.xml.push_str(&format!(
            "<w:p><w:pPr><w:pStyle w:val=\"{style}\"/></w:pPr>{}</w:p>",
            run(text)
        ));
    }

    /// A paragraph of body text.
    pub(crate) fn paragraph(&mut self, text: &str) {
        self.xml.push_str(&format!("<w:p>{}</w:p>", run(text)));
    }

    /// An item of a list, with its bullet written out.
    ///
    /// The bullet is a character rather than a numbering definition: a list of
    /// six items does not need a numbering part, and a part that is missing
    /// leaves the items unmarked.
    pub(crate) fn bullet(&mut self, text: &str) {
        self.xml.push_str(&format!(
            "<w:p><w:pPr><w:ind w:left=\"284\" w:hanging=\"284\"/>\
<w:spacing w:after=\"60\"/></w:pPr>{}</w:p>",
            run(&format!("•  {text}"))
        ));
    }

    /// A rule across the page.
    pub(crate) fn rule(&mut self) {
        self.xml.push_str(
            "<w:p><w:pPr><w:pBdr>\
<w:bottom w:val=\"single\" w:sz=\"4\" w:space=\"1\" w:color=\"BFBFBF\"/>\
</w:pBdr><w:spacing w:before=\"120\" w:after=\"120\"/></w:pPr></w:p>",
        );
    }

    /// A table with a header row, the cells aligned column by column.
    pub(crate) fn table(&mut self, header: &[&str], rows: &[Vec<String>], align: &[Align]) {
        self.tables += 1;
        let columns = rows
            .iter()
            .map(Vec::len)
            .chain(std::iter::once(header.len()))
            .max()
            .unwrap_or(1)
            .max(1);
        let width = USABLE / columns as i32;
        self.xml.push_str(
            "<w:tbl><w:tblPr><w:tblW w:w=\"5000\" w:type=\"pct\"/>\
<w:tblLayout w:type=\"autofit\"/>",
        );
        self.xml.push_str(RULES);
        self.xml.push_str(
            "<w:tblCellMar><w:top w:w=\"40\" w:type=\"dxa\"/>\
<w:left w:w=\"80\" w:type=\"dxa\"/><w:bottom w:w=\"40\" w:type=\"dxa\"/>\
<w:right w:w=\"80\" w:type=\"dxa\"/></w:tblCellMar></w:tblPr><w:tblGrid>",
        );
        for _ in 0..columns {
            self.xml.push_str(&format!("<w:gridCol w:w=\"{width}\"/>"));
        }
        self.xml.push_str("</w:tblGrid>");
        let header: Vec<String> = header.iter().map(|text| (*text).to_string()).collect();
        self.xml.push_str(&row(&header, columns, true, align));
        for cells in rows {
            self.xml.push_str(&row(cells, columns, false, align));
        }
        self.xml.push_str("</w:tbl>");
    }

    /// The blocks as the body of `word/document.xml`.
    fn into_xml(self) -> String {
        let mut xml = String::from(
            "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n\
<w:document xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\" \
xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\"><w:body>",
        );
        xml.push_str(&self.xml);
        xml.push_str(
            "<w:sectPr><w:headerReference w:type=\"default\" r:id=\"rId2\"/>\
<w:footerReference w:type=\"default\" r:id=\"rId3\"/>\
<w:pgSz w:w=\"11906\" w:h=\"16838\"/>\
<w:pgMar w:top=\"1134\" w:right=\"1134\" w:bottom=\"1134\" w:left=\"1134\" \
w:header=\"567\" w:footer=\"567\" w:gutter=\"0\"/>\
<w:cols w:space=\"708\"/><w:docGrid w:linePitch=\"360\"/></w:sectPr>",
        );
        xml.push_str("</w:body></w:document>");
        xml
    }
}

/// One row of a table, padded to the number of columns.
fn row(cells: &[String], columns: usize, header: bool, align: &[Align]) -> String {
    let mut xml = String::from("<w:tr>");
    if header {
        xml.push_str("<w:trPr><w:tblHeader/></w:trPr>");
    }
    for index in 0..columns {
        let text = cells.get(index).map(String::as_str).unwrap_or_default();
        let where_to = align.get(index).copied().unwrap_or(Align::Left);
        xml.push_str("<w:tc><w:tcPr><w:tcW w:w=\"0\" w:type=\"auto\"/></w:tcPr><w:p><w:pPr>");
        xml.push_str(&format!(
            "<w:spacing w:before=\"20\" w:after=\"20\"/><w:jc w:val=\"{}\"/>",
            where_to.xml()
        ));
        xml.push_str("</w:pPr>");
        xml.push_str(&styled_run(text, header, CELL_SIZE, ""));
        xml.push_str("</w:p></w:tc>");
    }
    xml.push_str("</w:tr>");
    xml
}

/// A run of text with the type the document uses.
fn styled_run(text: &str, bold: bool, size: u32, color: &str) -> String {
    let mut properties = String::from("<w:rPr>");
    if bold {
        properties.push_str("<w:b/>");
    }
    properties.push_str(&format!("<w:sz w:val=\"{size}\"/>"));
    if !color.is_empty() {
        properties.push_str(&format!("<w:color w:val=\"{color}\"/>"));
    }
    properties.push_str("</w:rPr>");
    format!(
        "<w:r>{properties}<w:t xml:space=\"preserve\">{}</w:t></w:r>",
        run_text(text)
    )
}

/// A run of text that takes its type from the style of its paragraph.
fn run(text: &str) -> String {
    format!(
        "<w:r><w:t xml:space=\"preserve\">{}</w:t></w:r>",
        run_text(text)
    )
}

/// A line break of the text of a run, as a sibling of the text.
///
/// A line feed inside `<w:t>` is a space to a reader: the standard says that
/// white space is collapsed unless it is preserved, and preserving it does not
/// turn it into a break. A break is the element `<w:br/>`, which lives in the
/// run and not in the text, so the text of a run is closed and reopened around
/// it.
const BREAK: &str = "</w:t><w:br/><w:t xml:space=\"preserve\">";

/// The text of a run, with the characters XML reserves and with its breaks.
///
/// Two characters of a cell need more than a substitution:
///
/// - A character XML 1.0 forbids — `0x00`–`0x08`, `0x0B`, `0x0C`,
///   `0x0E`–`0x1F`, `0xFFFE`, `0xFFFF` — makes the part invalid, so a reader
///   refuses the whole document while the run reports that it wrote one. Such a
///   character carries no text and is dropped.
/// - A line feed is a break, not a space: a set of loadings pasted from two
///   lines would otherwise read as one.
///
/// The function answers the *content* of a run, so a caller must place it
/// between `<w:t>` and `</w:t>`.
fn run_text(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut characters = text.chars().peekable();
    while let Some(character) = characters.next() {
        match character {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\r' => {
                out.push_str(BREAK);
                if characters.peek() == Some(&'\n') {
                    characters.next();
                }
            }
            '\n' => out.push_str(BREAK),
            other if !forbidden(other) => out.push(other),
            _ => {}
        }
    }
    out
}

/// Whether XML 1.0 forbids the character, so a reader refuses a part that holds
/// it.
///
/// The list is the one of the standard, not a guess: a tab, a line feed and a
/// carriage return are allowed, and a line feed is handled before this test.
fn forbidden(character: char) -> bool {
    matches!(
        character,
        '\u{0}'..='\u{8}' | '\u{b}' | '\u{c}' | '\u{e}'..='\u{1f}' | '\u{fffe}' | '\u{ffff}'
    )
}

/// The seven parts of the package, in the order they are written.
///
/// The header carries the product name on the left and the title of the report
/// on the right, and nothing else: a name of another program in the header is a
/// claim about what produced the numbers (`docs/contracts/report.md`).
fn parts(body: Body, product: &str, title: &str, version: &str) -> Vec<(&'static str, String)> {
    let types = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n\
<Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\">\
<Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/>\
<Default Extension=\"xml\" ContentType=\"application/xml\"/>\
<Override PartName=\"/word/document.xml\" \
ContentType=\"application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml\"/>\
<Override PartName=\"/word/styles.xml\" \
ContentType=\"application/vnd.openxmlformats-officedocument.wordprocessingml.styles+xml\"/>\
<Override PartName=\"/word/header1.xml\" \
ContentType=\"application/vnd.openxmlformats-officedocument.wordprocessingml.header+xml\"/>\
<Override PartName=\"/word/footer1.xml\" \
ContentType=\"application/vnd.openxmlformats-officedocument.wordprocessingml.footer+xml\"/>\
</Types>";
    let root = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n\
<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">\
<Relationship Id=\"rId1\" \
Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument\" \
Target=\"word/document.xml\"/></Relationships>";
    let rels = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n\
<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">\
<Relationship Id=\"rId1\" \
Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles\" \
Target=\"styles.xml\"/>\
<Relationship Id=\"rId2\" \
Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/header\" \
Target=\"header1.xml\"/>\
<Relationship Id=\"rId3\" \
Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/footer\" \
Target=\"footer1.xml\"/></Relationships>";
    vec![
        ("[Content_Types].xml", types.to_string()),
        ("_rels/.rels", root.to_string()),
        ("word/_rels/document.xml.rels", rels.to_string()),
        ("word/styles.xml", styles()),
        ("word/header1.xml", header(product, title)),
        ("word/footer1.xml", footer(product, version)),
        ("word/document.xml", body.into_xml()),
    ]
}

/// The styles of the document: the body type and three levels of heading.
fn styles() -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n\
<w:styles xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\">\
<w:docDefaults><w:rPrDefault><w:rPr>\
<w:rFonts w:ascii=\"{BODY_FONT}\" w:hAnsi=\"{BODY_FONT}\" w:cs=\"{BODY_FONT}\"/>\
<w:sz w:val=\"20\"/><w:szCs w:val=\"20\"/><w:lang w:val=\"ru-RU\"/>\
</w:rPr></w:rPrDefault>\
<w:pPrDefault><w:pPr><w:spacing w:after=\"120\" w:line=\"240\" w:lineRule=\"auto\"/>\
</w:pPr></w:pPrDefault></w:docDefaults>\
<w:style w:type=\"paragraph\" w:default=\"1\" w:styleId=\"Normal\">\
<w:name w:val=\"Normal\"/><w:qFormat/></w:style>\
<w:style w:type=\"paragraph\" w:styleId=\"Heading1\"><w:name w:val=\"heading 1\"/>\
<w:basedOn w:val=\"Normal\"/><w:next w:val=\"Normal\"/><w:qFormat/>\
<w:pPr><w:keepNext/><w:spacing w:before=\"240\" w:after=\"120\"/>\
<w:outlineLvl w:val=\"0\"/></w:pPr><w:rPr><w:b/><w:sz w:val=\"32\"/></w:rPr></w:style>\
<w:style w:type=\"paragraph\" w:styleId=\"Heading2\"><w:name w:val=\"heading 2\"/>\
<w:basedOn w:val=\"Normal\"/><w:next w:val=\"Normal\"/><w:qFormat/>\
<w:pPr><w:keepNext/><w:spacing w:before=\"240\" w:after=\"100\"/>\
<w:outlineLvl w:val=\"1\"/></w:pPr><w:rPr><w:b/><w:sz w:val=\"26\"/></w:rPr></w:style>\
<w:style w:type=\"paragraph\" w:styleId=\"Heading3\"><w:name w:val=\"heading 3\"/>\
<w:basedOn w:val=\"Normal\"/><w:next w:val=\"Normal\"/><w:qFormat/>\
<w:pPr><w:keepNext/><w:spacing w:before=\"160\" w:after=\"60\"/>\
<w:outlineLvl w:val=\"2\"/></w:pPr><w:rPr><w:b/><w:sz w:val=\"22\"/></w:rPr></w:style>\
</w:styles>"
    )
}

/// The header: the product name on the left, the title of the report on the
/// right, and a rule under both.
fn header(product: &str, title: &str) -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n\
<w:hdr xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\">\
<w:p><w:pPr><w:tabs><w:tab w:val=\"right\" w:pos=\"{USABLE}\"/></w:tabs>\
<w:pBdr><w:bottom w:val=\"single\" w:sz=\"4\" w:space=\"1\" w:color=\"BFBFBF\"/></w:pBdr>\
<w:spacing w:after=\"0\"/></w:pPr>{}{}{}</w:p></w:hdr>",
        styled_run(product, true, HEADER_SIZE, "333333"),
        "<w:r><w:tab/></w:r>",
        styled_run(title, false, HEADER_SIZE, "777777")
    )
}

/// The footer: the product and its version on the left, the page number on the
/// right. The number is a field, so the reader computes it.
fn footer(product: &str, version: &str) -> String {
    let small = |text: &str| styled_run(text, false, FOOTER_SIZE, "999999");
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n\
<w:ftr xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\">\
<w:p><w:pPr><w:tabs><w:tab w:val=\"right\" w:pos=\"{USABLE}\"/></w:tabs>\
<w:spacing w:after=\"0\"/></w:pPr>{}{}{}{}</w:p></w:ftr>",
        small(&format!("{product} · {version}")),
        "<w:r><w:tab/></w:r>",
        small("стр. "),
        page_field()
    )
}

/// The page number as a field.
///
/// The number is not stored: the reader computes it, so a document that grows
/// to a second page is numbered without the writer knowing how many pages there
/// are. A stored number would be right for the first page and wrong for the
/// rest.
fn page_field() -> String {
    let properties =
        format!("<w:rPr><w:sz w:val=\"{FOOTER_SIZE}\"/><w:color w:val=\"999999\"/></w:rPr>");
    format!(
        "<w:r>{properties}<w:fldChar w:fldCharType=\"begin\"/></w:r>\
<w:r>{properties}<w:instrText xml:space=\"preserve\"> PAGE </w:instrText></w:r>\
<w:r>{properties}<w:fldChar w:fldCharType=\"end\"/></w:r>"
    )
}

/// Writes the package to `target`.
///
/// The package is built in memory and put in place by a rename: a run that
/// stops halfway through leaves the previous document whole, and a target that
/// did not exist is never left truncated.
pub(crate) fn save(
    body: Body,
    product: &str,
    title: &str,
    version: &str,
    target: &Path,
) -> Result<(), Error> {
    let mut buffer = std::io::Cursor::new(Vec::new());
    let mut archive = zip::ZipWriter::new(&mut buffer);
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    for (name, text) in parts(body, product, title, version) {
        archive
            .start_file(name, options)
            .map_err(|error| Error::Write {
                path: target.to_path_buf(),
                message: error.to_string(),
            })?;
        archive
            .write_all(text.as_bytes())
            .map_err(|error| Error::Write {
                path: target.to_path_buf(),
                message: error.to_string(),
            })?;
    }
    archive.finish().map_err(|error| Error::Write {
        path: target.to_path_buf(),
        message: error.to_string(),
    })?;
    // The package goes to a file beside the document and is put in place by a
    // rename, which replaces the old document in one step: a write that stops
    // halfway through leaves the previous report whole.
    let temporary = target.with_extension("tmp");
    std::fs::write(&temporary, buffer.into_inner()).map_err(|error| Error::Write {
        path: target.to_path_buf(),
        message: error.to_string(),
    })?;
    std::fs::rename(&temporary, target).map_err(|error| {
        // A package that could not be put in place is not left beside the
        // document: the next run would find it and a reader would not know
        // which of the two is the report.
        let _ = std::fs::remove_file(&temporary);
        Error::Write {
            path: target.to_path_buf(),
            message: error.to_string(),
        }
    })
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::{Path, PathBuf};

    use proptest::prelude::*;

    use crate::PRODUCT;

    use super::{Body, save};

    /// A folder of this test, under `.artifacts/` of the project.
    fn folder(name: &str) -> PathBuf {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../.artifacts/tmp/report-tests")
            .join(name);
        fs::create_dir_all(&folder).expect("a folder of the test");
        folder
    }

    /// A document that cannot be written leaves the one before it whole: the
    /// package goes to a file beside the target and is put in place by a
    /// rename, so a run that stops halfway through never truncates the report
    /// a reader already has.
    #[test]
    fn a_write_is_atomic_so_a_failed_one_keeps_the_old_document() {
        let folder = folder("atomic");
        let target = folder.join("отчёт.docx");
        fs::write(&target, b"the old document").expect("an old document");
        // A folder stands where the package would go: the write cannot happen,
        // and the old document has to survive it.
        fs::create_dir_all(target.with_extension("tmp")).expect("a folder in the way");
        let error = save(Body::new(), PRODUCT, "отчёт", "0.0.0", &target)
            .expect_err("a write that cannot happen");
        assert!(matches!(error, crate::Error::Write { .. }), "{error:?}");
        assert_eq!(
            fs::read(&target).expect("the old document"),
            b"the old document",
            "a failed write changed the document"
        );
    }

    proptest! {
        /// Every text of a cell reaches the XML with no character XML forbids,
        /// and with one `<w:br/>` for each line break of the cell.
        #[test]
        fn run_text_keeps_xml_valid_and_turns_each_line_feed_into_a_break(
            characters in prop::collection::vec(
                prop_oneof![
                    any::<char>(),
                    Just('\u{0}'),
                    Just('\u{7}'),
                    Just('\u{b}'),
                    Just('\u{1b}'),
                    Just('\u{fffe}'),
                    Just('\u{ffff}'),
                    Just('\n'),
                    Just('\r'),
                    Just('&'),
                    Just('<'),
                    Just('>'),
                    Just('"'),
                ],
                0..40,
            )
        ) {
            let text: String = characters.into_iter().collect();
            let content = super::run_text(&text);
            prop_assert!(
                !content.chars().any(super::forbidden),
                "XML forbids a character of {content:?}"
            );
            let mut breaks = 0usize;
            let mut chars = text.chars().peekable();
            while let Some(character) = chars.next() {
                match character {
                    '\r' => {
                        breaks += 1;
                        if chars.peek() == Some(&'\n') {
                            chars.next();
                        }
                    }
                    '\n' => breaks += 1,
                    _ => {}
                }
            }
            prop_assert_eq!(content.matches("<w:br/>").count(), breaks);
        }
    }
}
