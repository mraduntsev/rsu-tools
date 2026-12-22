//! The lines of the window, built from what the engine answered.
//!
//! A screen draws these strings; it does not build one itself. Every number here
//! comes from `rsu-core` and every name from the set of sections, so the window
//! and the document cannot disagree about a value or a heading.

use rsu_core::{COUNT_DIGITS, SCREEN_DIGITS, format_bytes, format_number, format_share};
use rsu_engine::{Error, Peak, Prepared, ReadError, Run, Section, Sections, Wanted};
use rsu_model::Force;

use crate::screens::Busy;
use crate::text::t;

/// The peak as the window leads with it: `N 1 056,10 т`.
pub fn peak(peak: &Peak) -> String {
    format!(
        "{} {}",
        peak.force.name(),
        force(peak.value, peak.force.unit())
    )
}

/// The line under the peak, or nothing when the model holds one element.
///
/// `до второго 34,20 т (3,2 %) · элемент 3 453, 96 строк · НС 10 · КРТ 1 · Г B1`
pub fn margin(peak: &Peak) -> Option<String> {
    let second = peak.second.as_ref()?;
    let margin = peak.margin?;
    let share = peak.share?;
    let rows = format_number(second.rows as f64, COUNT_DIGITS);
    Some(format!(
        "{} {} ({}) · элемент {}, {} {} · НС {} · КРТ {} · Г {}",
        t("report.margin"),
        force(margin, peak.force.unit()),
        format_share(share),
        whole(second.element),
        rows,
        plural(second.rows, "строка", "строки", "строк"),
        second.load_case,
        second.criterion,
        second.group
    ))
}

/// The row of one workbook in the left dock: the name, the rows and the elements.
pub fn book(book: &rsu_engine::Workbook) -> (String, String) {
    (
        book.file().to_string(),
        format!(
            "{} {} · {} {}",
            format_number(book.rows() as f64, COUNT_DIGITS),
            plural(book.rows(), "строка", "строки", "строк"),
            format_number(book.elements().len() as f64, COUNT_DIGITS),
            plural(book.elements().len(), "элемент", "элемента", "элементов")
        ),
    )
}

/// The totals under the list of workbooks.
pub fn totals(prepared: &Prepared) -> String {
    let books = prepared.books().len();
    let rows: usize = prepared
        .books()
        .iter()
        .map(rsu_engine::Workbook::rows)
        .sum();
    let elements = prepared.analysis().elements();
    format!(
        "{} {} · {} {} · {} {}",
        format_number(books as f64, COUNT_DIGITS),
        plural(books, "файл", "файла", "файлов"),
        format_number(rows as f64, COUNT_DIGITS),
        plural(rows, "строка", "строки", "строк"),
        format_number(elements as f64, COUNT_DIGITS),
        plural(elements, "элемент", "элемента", "элементов")
    )
}

/// The file row of the built document: `экстремумы_РСУ.docx · 71,0 КБ · 21.12.2026 14:32`.
pub fn file(run: &Run) -> String {
    format!(
        "{} · {} · {}",
        name(run),
        format_bytes(run.bytes),
        run.generated
    )
}

/// The name of the written document.
pub fn name(run: &Run) -> String {
    run.file
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// How many sections the document will hold: `Включено 8 из 8 разделов`.
///
/// `fills` answers what the rows can fill — only the prepared set knows it — and
/// every label of the window counts through [`held_count`], so the header, the
/// card of the file and the line of the built document name one number.
pub fn sections(sections: &Sections, fills: impl Fn(Section) -> bool) -> String {
    format!(
        "{} {} из {} разделов",
        t("report.enabled"),
        held_count(sections, &fills),
        Section::ALL.len()
    )
}

/// The sections that are on: `8`.
pub fn held(sections: &Sections, fills: impl Fn(Section) -> bool) -> String {
    count(held_count(sections, &fills))
}

/// What the document will hold, before it is written: `8 разделов · DOCX`.
pub fn planned(sections: &Sections, fills: impl Fn(Section) -> bool) -> String {
    let held = held_count(sections, &fills);
    format!(
        "{} {} · DOCX",
        held,
        plural(held, "раздел", "раздела", "разделов")
    )
}

/// The note under the file in the docks: `не собран · DOCX`, `8 разделов ·
/// 71,0 КБ · DOCX`.
pub fn file_note(
    run: Option<&Run>,
    sections: &Sections,
    fills: impl Fn(Section) -> bool,
) -> String {
    match run {
        Some(run) => {
            let held = held_count(sections, &fills);
            format!(
                "{} {} · {} · DOCX",
                held,
                plural(held, "раздел", "раздела", "разделов"),
                format_bytes(run.bytes)
            )
        }
        None => format!("{} · DOCX", t("dock.not_built")),
    }
}

/// How many sections of the set are on: the one answer of the window.
///
/// The row `W06`: the header of the sections counted what the rows can fill, the
/// card of the file and the line of the built document counted what the caller
/// left on, and on a folder of one workbook the two answers were 7 and 8. There
/// is one count, and it takes both halves of the question.
fn held_count(sections: &Sections, fills: &impl Fn(Section) -> bool) -> usize {
    Section::ALL
        .iter()
        .filter(|section| sections.holds(**section) && fills(**section))
        .count()
}

/// A count as the docks write it: `5`.
pub fn count(value: usize) -> String {
    format_number(value as f64, COUNT_DIGITS)
}

/// How many workbooks the read found: `5`.
pub fn files(prepared: &Prepared) -> String {
    count(prepared.books().len())
}

/// The same, when there may be no read yet.
pub fn files_of(prepared: Option<&Prepared>) -> String {
    prepared
        .map(files)
        .unwrap_or_else(|| t("value.none").to_string())
}

/// How many rows the workbooks hold together: `18 438`.
pub fn rows(prepared: &Prepared) -> String {
    let rows: usize = prepared
        .books()
        .iter()
        .map(rsu_engine::Workbook::rows)
        .sum();
    count(rows)
}

/// How many distinct elements the rows belong to: `291`.
pub fn elements(prepared: &Prepared) -> String {
    count(prepared.analysis().elements())
}

/// The size of the written document: `71,0 КБ`.
pub fn size(run: &Run) -> String {
    format_bytes(run.bytes)
}

/// The moment of formation, or a dash before the document exists.
pub fn time(run: Option<&Run>) -> String {
    match run {
        Some(run) => run.generated.clone(),
        None => t("value.none").to_string(),
    }
}

/// The version of the program, as the document writes it.
pub fn version() -> &'static str {
    rsu_engine::VERSION
}

/// The number of rows the tables of the document hold: `5`.
pub fn top() -> String {
    count(rsu_engine::DEFAULT_TOP)
}

/// The digits after the comma of a force in the document: `4`.
pub fn digits() -> String {
    count(rsu_core::FORCE_DIGITS)
}

/// How many sections the document has: `8`.
pub fn sections_total() -> String {
    count(Section::ALL.len())
}

/// The folder the document goes to, or a dash before a read.
pub fn folder_of(prepared: Option<&Prepared>) -> String {
    match prepared {
        Some(prepared) => folder(prepared.reports_dir()),
        None => t("value.none").to_string(),
    }
}

/// The folder of the written document, with its parent:
/// `…\rs-3-6\out`.
pub fn folder_of_run(run: &Run) -> String {
    let parent = run.file.parent().unwrap_or(&run.file);
    match (parent.parent(), parent.file_name()) {
        (Some(grand), Some(name)) => match grand.file_name() {
            Some(grand) => format!("…\\{}\\{}", grand.to_string_lossy(), name.to_string_lossy()),
            None => name.to_string_lossy().into_owned(),
        },
        (_, Some(name)) => name.to_string_lossy().into_owned(),
        _ => parent.display().to_string(),
    }
}

/// The state segment of the status bar.
///
/// A job in flight comes first: while a folder is read or a document is
/// written, the window says so instead of naming the state it had before.
pub fn state(
    prepared: Option<&Prepared>,
    run: Option<&Run>,
    failed: bool,
    busy: Option<Busy>,
) -> String {
    match busy {
        Some(Busy::Reading) => return t("status.reading").to_string(),
        Some(Busy::Building) => return t("status.building").to_string(),
        None => {}
    }
    if failed {
        return t("status.failed").to_string();
    }
    if run.is_some() {
        return t("status.built").to_string();
    }
    match prepared {
        Some(_) => t("status.ready").to_string(),
        None => t("status.no_folder").to_string(),
    }
}

/// What the status bar says after a run: the state and the file.
pub fn status(
    prepared: Option<&Prepared>,
    run: Option<&Run>,
    failed: bool,
    busy: Option<Busy>,
) -> String {
    let state = state(prepared, run, failed, busy);
    if let Some(run) = run {
        return format!("{state} · {} · {}", name(run), format_bytes(run.bytes));
    }
    match prepared {
        Some(prepared) => format!("{state} · {}", totals(prepared)),
        None => state,
    }
}

/// How many errors the run reported: `Ошибок 0`.
pub fn errors(failed: bool) -> String {
    let count = if failed { 1_u8 } else { 0_u8 };
    format!(
        "{} {}",
        t("status.errors"),
        format_number(f64::from(count), COUNT_DIGITS)
    )
}

/// What the built document holds: `8 разделов · 114 таблиц · 71,0 КБ · собран
/// 21.12.2026 14:32`.
pub fn built(run: &Run, sections: &Sections, fills: impl Fn(Section) -> bool) -> String {
    let held = held_count(sections, &fills);
    let sections = format!("{} {}", held, plural(held, "раздел", "раздела", "разделов"));
    format!(
        "{} · {} · {} · {} {}",
        sections,
        tables(run),
        format_bytes(run.bytes),
        t("file.built_lower"),
        run.generated
    )
}

/// How many tables the document holds: `114 таблиц`.
pub fn tables(run: &Run) -> String {
    let tables = run.tables;
    format!(
        "{} {}",
        count(tables),
        plural(tables, "таблица", "таблицы", "таблиц")
    )
}

/// The folder of the document, shortened from the left so the name fits the
/// dock: `…\out`.
pub fn folder(path: &std::path::Path) -> String {
    match path.file_name() {
        Some(name) => format!("…\\{}", name.to_string_lossy()),
        None => path.display().to_string(),
    }
}

/// The heading of the peak card, by the force that governs: `Пик модели по
/// продольной силе`.
pub fn peak_title(peak: &Peak) -> String {
    format!("{} {}", t("report.peak"), force_about(peak.force))
}

/// The Russian name of the force in the case the heading needs.
///
/// The match is on the enumeration, not on the name the force spells: a string
/// can hold any value, and the fallback of a string match labelled a force it
/// did not know as the longitudinal one.
fn force_about(force: Force) -> &'static str {
    match force {
        Force::N => t("force.n"),
        Force::Mk => t("force.mk"),
        Force::My => t("force.my"),
        Force::Qz => t("force.qz"),
        Force::Mz => t("force.mz"),
        Force::Qy => t("force.qy"),
    }
}

/// A refusal of the engine, as the labels and values the screen prints.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Failure {
    /// The heading of the block.
    pub title: String,
    /// One line per fact: the label and what it holds.
    pub lines: Vec<(String, String)>,
}

/// Turns a refusal into lines: the path, the file, the line and what was expected.
///
/// A refusal that names no file — the rows hold no forces, the title cannot
/// become a file name — still says which folder was read: the reader has to
/// know what to change.
pub fn failure(error: &Error, folder: Option<&std::path::Path>) -> Failure {
    let mut lines = Vec::new();
    match error {
        Error::Data { path } => {
            lines.push(line(t("failed.folder"), path.display().to_string()));
            lines.push(line(t("failed.reason"), t("failed.not_folder").to_string()));
        }
        Error::Title { .. } => {
            lines.push(line(
                t("failed.reason"),
                t("failed.title_reason").to_string(),
            ));
        }
        Error::Analyse { .. } => {
            lines.push(line(t("failed.reason"), t("failed.no_rows").to_string()));
        }
        Error::Size { path, message } => {
            lines.push(line(t("failed.file"), path.display().to_string()));
            lines.push(line(
                t("failed.reason"),
                format!("{}: {message}", t("failed.measure")),
            ));
        }
        Error::Write(write) => {
            lines.push(line(
                t("failed.reason"),
                format!("{}: {write}", t("failed.write")),
            ));
        }
        Error::Read(read) => read_failure(read, &mut lines),
        // A refusal added after this screen was written. Its own text is the
        // only line that is still true, and a window that said nothing would be
        // worse than one that says it in the words of the engine.
        other => lines.push(line(t("failed.reason"), other.to_string())),
    }
    let named = lines
        .iter()
        .any(|(label, _)| label == t("failed.folder") || label == t("failed.file"));
    if !named && let Some(folder) = folder {
        lines.insert(0, line(t("failed.folder"), folder.display().to_string()));
    }
    Failure {
        title: t("failed.title").to_string(),
        lines,
    }
}

/// The lines of a read that was refused.
fn read_failure(read: &ReadError, lines: &mut Vec<(String, String)>) {
    match read {
        ReadError::Folder { path, message } => {
            lines.push(line(t("failed.folder"), path.display().to_string()));
            lines.push(line(
                t("failed.reason"),
                format!("{}: {message}", t("failed.sheet_broken")),
            ));
        }
        ReadError::NoWorkbooks { path } => {
            lines.push(line(t("failed.folder"), path.display().to_string()));
            lines.push(line(
                t("failed.reason"),
                t("failed.folder_empty").to_string(),
            ));
        }
        ReadError::Open { path, message } => {
            lines.push(line(t("failed.file"), path.display().to_string()));
            lines.push(line(
                t("failed.reason"),
                format!("{}: {message}", t("failed.open")),
            ));
        }
        ReadError::NoSheet { path } => {
            lines.push(line(t("failed.file"), path.display().to_string()));
            lines.push(line(
                t("failed.reason"),
                t("failed.sheet_missing").to_string(),
            ));
        }
        ReadError::Sheet {
            path,
            sheet,
            message,
        } => {
            lines.push(line(t("failed.file"), path.display().to_string()));
            lines.push(line(t("failed.sheet"), sheet.clone()));
            lines.push(line(
                t("failed.reason"),
                format!("{}: {message}", t("failed.sheet_broken")),
            ));
        }
        ReadError::Header {
            path,
            sheet,
            missing,
            found,
        } => {
            lines.push(line(t("failed.file"), path.display().to_string()));
            lines.push(line(t("failed.sheet"), sheet.clone()));
            lines.push(line(
                t("failed.expected"),
                format!("{}: {}", t("failed.header"), missing.join(", ")),
            ));
            lines.push(line(t("failed.found"), found.join(" · ")));
        }
        ReadError::Row(refusal) => {
            lines.push(line(t("failed.file"), refusal.path.display().to_string()));
            lines.push(line(t("failed.sheet"), refusal.sheet.clone()));
            lines.push(line(
                t("failed.line"),
                format_number(refusal.row as f64, COUNT_DIGITS),
            ));
            lines.push(line(t("failed.column"), refusal.column.clone()));
            lines.push(line(t("failed.value"), refusal.found.clone()));
            lines.push(line(t("failed.expected"), wanted(refusal.wanted)));
        }
        // The same rule as in `failure`: a refusal added after this screen was
        // written says itself.
        other => lines.push(line(t("failed.reason"), other.to_string())),
    }
}

/// What a cell must hold, in Russian.
fn wanted(wanted: Wanted) -> String {
    match wanted {
        Wanted::Whole => t("failed.whole").to_string(),
        Wanted::Number => t("failed.number").to_string(),
    }
}

/// One line of the failure block.
fn line(label: &str, value: String) -> (String, String) {
    (label.to_string(), value)
}

/// A force with its unit: `1 056,10 т`.
fn force(value: f64, unit: &str) -> String {
    format!("{} {unit}", format_number(value, SCREEN_DIGITS))
}

/// A whole number, grouped the way the document groups it.
fn whole(value: u32) -> String {
    format_number(f64::from(value), COUNT_DIGITS)
}

/// The Russian form of a count.
fn plural(count: usize, one: &'static str, few: &'static str, many: &'static str) -> &'static str {
    let last_two = count % 100;
    let last = count % 10;
    if (11..=14).contains(&last_two) {
        many
    } else if last == 1 {
        one
    } else if (2..=4).contains(&last) {
        few
    } else {
        many
    }
}

#[cfg(test)]
mod tests {
    use super::{Failure, margin, peak, plural};
    use rsu_engine::{Peak, SecondPlace, Section, Sections};
    use rsu_model::Force;

    /// A peak of the reference model: `N 1056.1` at element 12621.
    fn reference() -> Peak {
        Peak {
            force: Force::N,
            value: 1056.1,
            element: 12621,
            book: "С3_Р3-2.xlsx".to_string(),
            second: Some(SecondPlace {
                element: 3453,
                rows: 96,
                load_case: 10,
                criterion: 1,
                group: "B1".to_string(),
            }),
            margin: Some(34.2),
            share: Some(0.032_383_3),
        }
    }

    #[test]
    fn force_about_labels_every_force_by_its_own_key() {
        // A force is an enumeration value, and its label is chosen by the value.
        // A string can hold anything, and a match on it needs a fallback that
        // names some force for a value it does not know.
        let mut labels: Vec<&str> = Force::ALL
            .iter()
            .map(|force| super::force_about(*force))
            .collect();
        labels.sort();
        labels.dedup();
        assert_eq!(
            labels.len(),
            Force::ALL.len(),
            "two forces read alike: {labels:?}"
        );
        assert_eq!(super::force_about(Force::Mk), super::t("force.mk"));
        assert_ne!(super::force_about(Force::Mk), super::t("force.n"));
    }

    #[test]
    fn the_peak_is_written_with_two_digits_and_the_unit_of_the_export() {
        assert_eq!(peak(&reference()), "N 1\u{00A0}056,10 т");
    }

    #[test]
    fn the_margin_line_names_the_second_element_and_its_row() {
        let text = margin(&reference()).unwrap_or_default();
        assert!(
            text.starts_with("до второго 34,20 т (3,2\u{00A0}%)"),
            "{text}"
        );
        assert!(text.contains("элемент 3\u{00A0}453"), "{text}");
        assert!(text.contains("96 строк"), "{text}");
        assert!(text.contains("НС 10 · КРТ 1 · Г B1"), "{text}");
    }

    #[test]
    fn a_model_of_one_element_has_no_margin_line() {
        let mut single = reference();
        single.second = None;
        single.margin = None;
        single.share = None;
        assert_eq!(margin(&single), None);
    }

    #[test]
    fn one_held_count_answers_for_every_label() {
        let all = Sections::all();
        // A folder of one workbook fills every section but the comparison, and
        // the document of it holds seven.
        let mut run = a_run();
        run.books = 1;
        assert_eq!(
            super::held(&all, |section| section != Section::Comparison),
            "7",
            "the card of the file counts what the document holds"
        );
        let built = super::built(&run, &all, |section| section != Section::Comparison);
        assert!(
            built.starts_with("7 разделов"),
            "the line of the built document counts 7, not 8: {built}"
        );
    }

    #[test]
    fn the_sections_are_counted_from_the_set_the_engine_answers() {
        let sections = Sections::all();
        assert!(sections.holds(Section::Files));
        assert_eq!(Section::ALL.len(), 8);
        assert!(!sections.without(Section::ByGroup).holds(Section::ByGroup));
    }

    #[test]
    fn a_count_takes_the_russian_form_of_its_number() {
        assert_eq!(plural(1, "файл", "файла", "файлов"), "файл");
        assert_eq!(plural(2, "файл", "файла", "файлов"), "файла");
        assert_eq!(plural(5, "файл", "файла", "файлов"), "файлов");
        assert_eq!(plural(11, "файл", "файла", "файлов"), "файлов");
        assert_eq!(plural(21, "файл", "файла", "файлов"), "файл");
    }

    #[test]
    fn a_failure_of_a_title_says_what_to_remove() {
        let failure = super::failure(
            &rsu_engine::Error::Title {
                title: "a/b".to_string(),
                reason: "it holds '/'".to_string(),
            },
            None,
        );
        assert_eq!(
            failure,
            Failure {
                title: "Не удалось прочитать".to_string(),
                lines: vec![(
                    "Причина".to_string(),
                    "имя не может стать именем файла: уберите \\ / : * ? \" < > | и точку в конце"
                        .to_string()
                )],
            }
        );
    }

    #[test]
    fn a_refusal_without_a_file_still_names_the_folder() {
        let folder = std::path::Path::new("data").join("example");
        let failure = super::failure(
            &rsu_engine::Error::Analyse(rsu_engine::AnalysisError::NoRows),
            Some(&folder),
        );
        assert_eq!(
            failure.lines.first().map(|(label, _)| label.as_str()),
            Some("Папка")
        );
        assert_eq!(
            failure.lines.first().map(|(_, value)| value.clone()),
            Some(folder.display().to_string())
        );
    }

    #[test]
    fn the_built_line_names_the_sections_the_tables_and_the_size() {
        let run = a_run();
        let line = super::built(&run, &rsu_engine::Sections::all(), |_| true);
        assert_eq!(
            line,
            "8 разделов · 114 таблиц · 69,3 КБ · собран 21.12.2026 14:32"
        );
    }

    #[test]
    fn the_dock_shows_the_last_folder_and_the_card_its_parent() {
        let mut run = a_run();
        run.file = std::path::Path::new("rs-3-6")
            .join("out")
            .join("extremes_rsu.docx");
        assert_eq!(super::folder(&run.file), "…\\extremes_rsu.docx");
        assert_eq!(super::folder_of_run(&run), "…\\rs-3-6\\out");
    }

    /// A run of the reference model, for the lines that need one.
    fn a_run() -> rsu_engine::Run {
        rsu_engine::Run {
            file: std::path::Path::new("out").join("extremes_rsu.docx"),
            bytes: 71_000,
            tables: 114,
            generated: "21.12.2026 14:32".to_string(),
            books: 5,
            rows: 18_438,
            elements: 291,
        }
    }
}
