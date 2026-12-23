//! The eight sections of the document, in the order a reader meets them.
//!
//! Every value is written by `rsu-core` and every count by the same function,
//! so a column of the document cannot disagree with a column of the screen.

use rsu_core::{
    COUNT_DIGITS, FORCE_DIGITS, RATIO_DIGITS, SCORE_DIGITS, format_delta, format_number,
    format_share,
};
use rsu_extremes::{Analysis, Error as AnalysisError, Kind, TOLERANCE};
use rsu_model::{Force, ForceRecord};

use crate::docx::{Align, Body, Level};
use crate::{Book, PRODUCT, PURPOSE, Report, Section};

/// The blocks of the document, in the order of `docs/contracts/report.md`.
///
/// A section is written when the caller kept it and the rows can fill it
/// ([`Report::holds`]); the second answer is the same one the window greys a
/// check box by, so the two cannot disagree.
///
/// The numbers of a file are the numbers of that file. The run reads several
/// workbooks, and an extreme of the set is not an extreme of any one of them: a
/// document that named the largest `N` of five files under the heading of one
/// file would answer about the model while claiming to answer about the file.
/// The reference tool writes one block per dataset for the same reason
/// (`build_markdown` of the original tool: `md_head` and
/// the sections of every dataset in turn). The files table and the comparison
/// are about the set, and they are written once.
pub(crate) fn body(report: &Report<'_>) -> Body {
    let mut body = Body::new();
    title_block(&mut body, report);
    if report.holds(Section::Files) {
        files(&mut body, report);
    }
    for part in parts(report) {
        file_block(&mut body, report, &part);
    }
    if report.holds(Section::Comparison) {
        comparison(&mut body, report);
    }
    body
}

/// One file of the document: its rows and the analysis of those rows.
struct Part<'a> {
    book: &'a Book,
    rows: &'a [&'a ForceRecord],
    analysis: Result<&'a Analysis, &'a AnalysisError>,
}

/// The files, each with the rows and the analysis that belong to it.
///
/// The rows of the report are the rows of the books in the order the books were
/// read, and [`Report::write`] refuses a set that does not match, so a book's
/// rows are the next `book.rows` of them.
fn parts<'a>(report: &'a Report<'_>) -> Vec<Part<'a>> {
    let mut first: usize = 0;
    report
        .books
        .iter()
        .map(|book| {
            let end = first.saturating_add(book.rows);
            let rows = report.rows.get(first..end).unwrap_or_default();
            first = end;
            Part {
                book,
                rows,
                analysis: book.analysis.as_ref(),
            }
        })
        .collect()
}

/// One file: what it holds, and every section about it.
///
/// The section headings are the same words as in the contract, at the level
/// below the file, so the document reads as a list of files, each with its own
/// sections, and the comparison of the set closes it.
fn file_block(body: &mut Body, report: &Report<'_>, part: &Part<'_>) {
    body.rule();
    body.heading(Level::One, &format!("Файл: {}", part.book.file));
    body.bullet(&format!("Лист: {}", sheet(part.book)));
    body.bullet(&format!("Строк: {}", count(part.book.rows)));
    body.bullet(&format!("Элементов: {}", with_range(part.book)));
    let analysis = match part.analysis {
        Ok(analysis) => analysis,
        Err(error) => {
            body.paragraph(&format!("Не разобран: {}.", reason(error)));
            return;
        }
    };
    body.bullet(&format!("Усилия: {}", forces(analysis)));
    if report.holds(Section::Extremes) {
        governing(body, analysis, part.rows);
    }
    if report.holds(Section::ByGroup) {
        by_group(body, analysis);
    }
    if report.holds(Section::ByCriterion) {
        by_criterion(body, analysis, part.rows);
    }
    if report.holds(Section::Held) {
        held(body, analysis);
    }
    if report.holds(Section::Loading) {
        loading(body, analysis, part.rows);
    }
    if report.holds(Section::Summary) {
        summary(body, analysis);
    }
}

/// The elements of a file, with the range of their numbers when it has one.
fn with_range(book: &Book) -> String {
    match book.range {
        Some(_) => format!("{} (диапазон {})", count(book.elements), range(book.range)),
        None => count(book.elements),
    }
}

/// The forces a file carries, as the export spells them: `N [т], MK [т*м]`.
fn forces(analysis: &Analysis) -> String {
    let named: Vec<String> = Force::ALL
        .iter()
        .filter(|force| {
            analysis.extreme(**force, Kind::Min).is_some()
                || analysis.extreme(**force, Kind::Max).is_some()
        })
        .map(|force| format!("{} [{}]", force.name(), force.unit()))
        .collect();
    if named.is_empty() {
        return "—".to_string();
    }
    named.join(", ")
}

/// The title, the requisites of the report and what it holds.
fn title_block(body: &mut Body, report: &Report<'_>) {
    body.heading(Level::One, report.title);
    body.heading(Level::Three, PRODUCT);
    let requisites = [
        ("Программа", PRODUCT.to_string()),
        ("Назначение", PURPOSE.to_string()),
        ("Версия", crate::VERSION.to_string()),
        ("Отчёт", report.title.to_string()),
        ("Сформирован", report.generated.to_string()),
        ("Разобрано файлов", count(report.books.len())),
    ];
    let rows: Vec<Vec<String>> = requisites
        .iter()
        .map(|(name, value)| vec![(*name).to_string(), value.clone()])
        .collect();
    body.table(
        &["реквизит", "значение"],
        &rows,
        &[Align::Left, Align::Left],
    );
    body.rule();
    body.heading(Level::Two, "Что в отчёте");
    // The list is the selection, not a text about it: a section that is turned
    // off, or that the rows cannot fill, is not promised to the reader.
    let held: Vec<Section> = Section::ALL
        .into_iter()
        .filter(|section| report.holds(*section))
        .collect();
    for (index, section) in held.iter().enumerate() {
        let end = if index + 1 == held.len() { "." } else { ";" };
        body.bullet(&format!("{} — {}{end}", section.name(), section.about()));
    }
    if report.holds(Section::Comparison) {
        body.paragraph("В конце — сводное сравнение с процентами от первого файла.");
    }
}

/// 1. The files the run read.
fn files(body: &mut Body, report: &Report<'_>) {
    body.heading(Level::Two, Section::Files.name());
    let rows: Vec<Vec<String>> = report
        .books
        .iter()
        .map(|book| {
            vec![
                book.file.clone(),
                sheet(book),
                count(book.rows),
                count(book.elements),
                range(book.range),
            ]
        })
        .collect();
    body.table(
        &["файл", "лист", "строк", "элементов", "диапазон"],
        &rows,
        &[
            Align::Left,
            Align::Left,
            Align::Right,
            Align::Right,
            Align::Left,
        ],
    );
    body.paragraph(&format!(
        "Всего книг: {}, строк: {}, элементов: {}.",
        count(report.books.len()),
        count(report.rows.len()),
        count(report.analysis.elements())
    ));
}

/// 2. The governing values and the row they come from.
fn governing(body: &mut Body, analysis: &Analysis, rows: &[&ForceRecord]) {
    if analysis.extremes().is_empty() {
        return;
    }
    body.heading(Level::Two, Section::Extremes.name());
    body.paragraph(
        "Для каждого усилия — его концы, строка, где они достигнуты, и сколько строк их достигают.",
    );
    for force in Force::ALL {
        let (Some(low), Some(high)) = (
            analysis.extreme(force, Kind::Min),
            analysis.extreme(force, Kind::Max),
        ) else {
            continue;
        };
        body.heading(Level::Three, &force.header());
        if let Some(statistics) = analysis.statistics(force) {
            body.paragraph(&format!(
                "min {} · max {} · размах {} · среднее {} · |max| {}",
                force_value(low.value),
                force_value(high.value),
                force_value(rsu_extremes::span(low.value, high.value)),
                force_value(statistics.mean),
                force_value(low.value.abs().max(high.value.abs()))
            ));
        }
        let rows_of_extreme: Vec<Vec<String>> = [low, high]
            .iter()
            .map(|extreme| {
                vec![
                    extreme.kind.name().to_string(),
                    force_value(extreme.value),
                    context(rows.get(extreme.row).copied()),
                    count(extreme.ties),
                ]
            })
            .collect();
        body.table(
            &["", "значение", "где достигнуто", "строк-совпадений"],
            &rows_of_extreme,
            &[Align::Left, Align::Right, Align::Left, Align::Right],
        );
        adjacent(
            body,
            rows.get(low.row).copied(),
            rows.get(high.row).copied(),
        );
    }
}

/// The six forces of the two rows that hold the ends of one force.
///
/// A peak of `N` comes from a row where the other five forces have their own
/// values, and a section is checked against those, not against the peak alone
/// (`md_by_force` of the original tool: «Смежные усилия
/// в этих строках»).
fn adjacent(body: &mut Body, low: Option<&ForceRecord>, high: Option<&ForceRecord>) {
    body.paragraph("Смежные усилия в этих строках:");
    let rows: Vec<Vec<String>> = Force::ALL
        .iter()
        .map(|force| {
            let at_low = low.and_then(|record| record.forces.get(*force));
            let at_high = high.and_then(|record| record.forces.get(*force));
            vec![
                force.name().to_string(),
                optional_value(at_low),
                optional_value(at_high),
                match (at_low, at_high) {
                    (Some(at_low), Some(at_high)) => force_value(at_high - at_low),
                    _ => "—".to_string(),
                },
            ]
        })
        .collect();
    body.table(
        &["усилие", "при MIN", "при MAX", "Δ"],
        &rows,
        &[Align::Left, Align::Right, Align::Right, Align::Right],
    );
}

/// 3. The ends of every force inside every load group.
fn by_group(body: &mut Body, analysis: &Analysis) {
    let groups = analysis.groups();
    if groups.is_empty() || analysis.groups_all().is_empty() {
        return;
    }
    body.heading(
        Level::Two,
        &format!("{} (от чего зависит пик)", Section::ByGroup.name()),
    );
    body.paragraph(
        "Г — это группа (объединение) нагрузок, а не жёсткость: каждый элемент имеет значение \
в каждой группе, поэтому разбивка говорит, какая комбинация даёт пик.",
    );
    let mut header: Vec<String> = vec!["усилие".to_string()];
    header.extend(groups.iter().map(|group| format!("Г={group}")));
    header.push("группа min".to_string());
    header.push("группа max".to_string());
    header.push("перепад".to_string());
    let mut rows: Vec<Vec<String>> = Vec::new();
    for sliced in analysis.groups_all() {
        let mut cells = vec![sliced.force.name().to_string()];
        for group in groups {
            cells.push(match sliced.group(group) {
                Some(range) => format!("{}…{}", force_value(range.lo), force_value(range.hi)),
                None => "—".to_string(),
            });
        }
        cells.push(name_of(
            sliced.lowest_group().map(|range| range.group.as_str()),
        ));
        cells.push(name_of(
            sliced.highest_group().map(|range| range.group.as_str()),
        ));
        cells.push(match sliced.span() {
            Some(span) => force_value(span),
            None => "—".to_string(),
        });
        rows.push(cells);
    }
    let mut align = vec![Align::Left];
    align.extend(std::iter::repeat_n(Align::Right, groups.len()));
    align.push(Align::Center);
    align.push(Align::Center);
    align.push(Align::Right);
    let header: Vec<&str> = header.iter().map(String::as_str).collect();
    body.table(&header, &rows, &align);
}

/// 4. The worst criteria of every force.
fn by_criterion(body: &mut Body, analysis: &Analysis, rows: &[&ForceRecord]) {
    if analysis.criteria_all().is_empty() {
        return;
    }
    body.heading(Level::Two, Section::ByCriterion.name());
    body.paragraph(
        "Для каждого усилия — критерии с наибольшим значением, размах внутри критерия и строка, \
где максимум достигнут.",
    );
    for criteria in analysis.criteria_all() {
        // The count sits on the table it describes: a force with fewer criteria
        // than the default keeps a heading that says how many rows it has.
        body.heading(
            Level::Three,
            &format!("{} (топ-{})", criteria.force.header(), criteria.top.len()),
        );
        let rows: Vec<Vec<String>> = criteria
            .top
            .iter()
            .map(|range| {
                vec![
                    whole(range.criterion),
                    force_value(range.lo),
                    force_value(range.hi),
                    force_value(range.span()),
                    context(rows.get(range.row).copied()),
                ]
            })
            .collect();
        body.table(
            &["КРТ", "min", "max", "размах", "где max"],
            &rows,
            &[
                Align::Left,
                Align::Right,
                Align::Right,
                Align::Right,
                Align::Left,
            ],
        );
    }
}

/// 5. The element that holds each end, and the margin to the second one.
fn held(body: &mut Body, analysis: &Analysis) {
    if analysis.held_all().is_empty() {
        return;
    }
    body.heading(Level::Two, Section::Held.name());
    body.paragraph(
        "Большой запас — экстремум держит один элемент; запас около нуля — его делят несколько \
элементов, и отбрасывать «недонагруженный» нельзя.",
    );
    let rows: Vec<Vec<String>> = analysis
        .held_all()
        .iter()
        .map(|holder| {
            vec![
                holder.force.name().to_string(),
                holder.kind.name().to_uppercase(),
                whole(holder.element),
                force_value(holder.value),
                holder
                    .second
                    .map(|second| whole(second.element))
                    .unwrap_or_else(|| "—".to_string()),
                holder
                    .second
                    .map(|second| force_value(second.value))
                    .unwrap_or_else(|| "—".to_string()),
                match holder.margin() {
                    Some(margin) => format!("{} {}", force_value(margin), holder.force.unit()),
                    None => "—".to_string(),
                },
                holder
                    .share()
                    .map(format_share)
                    .unwrap_or_else(|| "—".to_string()),
            ]
        })
        .collect();
    body.table(
        &[
            "усилие",
            "вид",
            "элемент-донор",
            "его экстремум",
            "2-й элемент",
            "его экстремум",
            "запас",
            "2-й/1-й",
        ],
        &rows,
        &[
            Align::Left,
            Align::Left,
            Align::Left,
            Align::Right,
            Align::Left,
            Align::Right,
            Align::Right,
            Align::Right,
        ],
    );
}

/// 6. The rows that carry the most at once, and the elements behind them.
fn loading(body: &mut Body, analysis: &Analysis, rows: &[&ForceRecord]) {
    let loading = analysis.loading();
    if loading.rows.is_empty() {
        return;
    }
    body.heading(Level::Two, Section::Loading.name());
    body.paragraph(&format!(
        "Индекс S = Σ |компонента| / |экстремум|, максимум {}. Конструкция работает на строку, а \
не на отдельную компоненту: худшая строка обычно не является экстремумом ни по одному усилию.",
        count(Force::ALL.len())
    ));
    let cells: Vec<Vec<String>> = loading
        .rows
        .iter()
        .map(|loaded| {
            let composition = loaded
                .shares
                .iter()
                .filter(|share| share.value.abs() > TOLERANCE)
                .map(|share| {
                    format!(
                        "{} {} ({})",
                        share.force.name(),
                        force_value(share.value),
                        format_share(share.share)
                    )
                })
                .collect::<Vec<_>>()
                .join("  ");
            vec![
                format_number(loaded.score, SCORE_DIGITS),
                context(rows.get(loaded.row).copied()),
                composition,
            ]
        })
        .collect();
    body.table(
        &["S", "строка", "состав"],
        &cells,
        &[Align::Right, Align::Left, Align::Left],
    );
    if !loading.donors.is_empty() {
        let named = loading
            .donors
            .iter()
            .map(|donor| format!("{} ({})", whole(donor.element), count(donor.rows)))
            .collect::<Vec<_>>()
            .join(", ");
        body.paragraph(&format!(
            "Элементы с наибольшим числом строк в топ-{}: {named}.",
            count(loading.window())
        ));
    }
}

/// 7. The spread of every column.
fn summary(body: &mut Body, analysis: &Analysis) {
    if analysis.statistics_all().is_empty() {
        return;
    }
    body.heading(Level::Two, Section::Summary.name());
    body.paragraph(
        "~0 — доля строк, где усилие ≈ 0: разреженность компонента, а не его значимость.",
    );
    let rows: Vec<Vec<String>> = analysis
        .statistics_all()
        .iter()
        .map(|statistics| {
            vec![
                statistics.force.name().to_string(),
                statistics.force.unit().to_string(),
                count(statistics.count),
                force_value(statistics.lo),
                force_value(statistics.hi),
                force_value(statistics.range()),
                force_value(statistics.mean),
                force_value(statistics.sigma),
                ratio(statistics.sigma, statistics.mean),
                force_value(statistics.p25),
                force_value(statistics.p50),
                force_value(statistics.p75),
                force_value(statistics.p01),
                force_value(statistics.p99),
                count(statistics.zeros),
            ]
        })
        .collect();
    body.table(
        &[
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
        ],
        &rows,
        &[
            Align::Left,
            Align::Left,
            Align::Right,
            Align::Right,
            Align::Right,
            Align::Right,
            Align::Right,
            Align::Right,
            Align::Right,
            Align::Right,
            Align::Right,
            Align::Right,
            Align::Right,
            Align::Right,
            Align::Right,
        ],
    );
}

/// 8. The files against the first one, in percentages.
///
/// The section is absent when one file was read: a comparison of a file with
/// itself is a table of zeroes, and a zero that means "no other file" reads as
/// a zero the export gave.
///
/// The analysis of a file is made once, by the run, and travels with the file.
/// A file whose rows say nothing keeps its place in the section as a sentence
/// with the reason: a file that silently left the table would read as a file
/// the run never read.
fn comparison(body: &mut Body, report: &Report<'_>) {
    let compared: Vec<(&Book, &Analysis)> = report
        .books
        .iter()
        .filter_map(|book| book.analysis.as_ref().ok().map(|analysis| (book, analysis)))
        .collect();
    let refused: Vec<(&Book, &AnalysisError)> = report
        .books
        .iter()
        .filter_map(|book| book.analysis.as_ref().err().map(|error| (book, error)))
        .collect();
    if compared.len() < 2 {
        body.heading(Level::Two, "Сравнение файлов");
        body.paragraph("Для сравнения нужно два файла со строками.");
        refuse(body, &refused);
        return;
    }
    let base = report
        .books
        .first()
        .and_then(|book| book.analysis.as_ref().ok());
    body.heading(
        Level::Two,
        &format!("Сравнение по {} файлам", count(compared.len())),
    );
    let first = name_of(report.books.first().map(|book| book.file.as_str()));
    match base {
        Some(_) => body.paragraph(&format!(
            "Δ — отличие от первого файла ({first}), в процентах."
        )),
        None => body.paragraph(&format!(
            "Δ не считается: первый файл ({first}) строк не дал."
        )),
    }
    let mut rows: Vec<Vec<String>> = Vec::new();
    for (book, analysis) in &compared {
        for force in Force::ALL {
            let (Some(low), Some(high)) = (
                analysis.extreme(force, Kind::Min),
                analysis.extreme(force, Kind::Max),
            ) else {
                continue;
            };
            rows.push(vec![
                book.file.clone(),
                force.name().to_string(),
                count(analysis.rows()),
                force_value(low.value),
                force_value(high.value),
                force_value(rsu_extremes::span(low.value, high.value)),
                change(
                    high.value,
                    base.and_then(|base| base.extreme(force, Kind::Max))
                        .map(|end| end.value),
                ),
                change(
                    low.value,
                    base.and_then(|base| base.extreme(force, Kind::Min))
                        .map(|end| end.value),
                ),
            ]);
        }
    }
    body.table(
        &[
            "файл",
            "усилие",
            "строк",
            "min",
            "max",
            "размах",
            "Δmax",
            "Δmin",
        ],
        &rows,
        &[
            Align::Left,
            Align::Left,
            Align::Right,
            Align::Right,
            Align::Right,
            Align::Right,
            Align::Right,
            Align::Right,
        ],
    );
    refuse(body, &refused);
}

/// Names every file that gave no comparison, with the reason.
fn refuse(body: &mut Body, refused: &[(&Book, &AnalysisError)]) {
    for (book, error) in refused {
        body.paragraph(&format!("{} — {}", book.file, reason(error)));
    }
}

/// Why a file gave no comparison, in the words of the document.
///
/// The refusal is a value, and the document is Russian: its sentence is written
/// here rather than taken from the text of the code.
fn reason(error: &AnalysisError) -> &'static str {
    match error {
        AnalysisError::NoRows => "строк нет, сравнивать нечего",
        _ => "строки не дали анализа",
    }
}

/// The change of a value against the value of the first file, as a share.
fn change(value: f64, base: Option<f64>) -> String {
    match base {
        // A base within the tolerance of zero is a zero: a share of it is not a
        // change of the value but a division by noise, and it prints as millions
        // of percent. The dash is the answer `Share` and `Held` already give.
        Some(base) if base.abs() > TOLERANCE => format_delta((value - base) / base.abs()),
        _ => "—".to_string(),
    }
}

/// The row an extreme is read from, the way the document names it.
fn context(row: Option<&ForceRecord>) -> String {
    let Some(record) = row else {
        return "—".to_string();
    };
    let mut text = format!(
        "элемент {} · НС {} · КРТ {} · Г {} · СТ {}",
        whole(record.element),
        whole(record.load_case),
        whole(record.criterion),
        name_of(Some(record.group.as_str())),
        whole(record.side)
    );
    if !record.loadings.is_empty() {
        text.push_str(&format!(" · загрузки «{}»", record.loadings));
    }
    text
}

/// A name of the export, or a dash when it is not there.
fn name_of(name: Option<&str>) -> String {
    match name {
        Some(name) if !name.is_empty() => name.to_string(),
        _ => "—".to_string(),
    }
}

/// The sheet of a workbook, with the fact that it was chosen as the longest.
fn sheet(book: &crate::Book) -> String {
    match book.longest {
        true => format!("{} (самый длинный лист)", book.sheet),
        false => book.sheet.clone(),
    }
}

/// The range of element numbers of a workbook.
fn range(range: Option<(u32, u32)>) -> String {
    match range {
        Some((first, last)) => format!("{}…{}", whole(first), whole(last)),
        None => "—".to_string(),
    }
}

/// The ratio of two values, as `σ/ср`.
///
/// A mean within [`TOLERANCE`] of zero is a zero: the ratio of the spread to it
/// is the noise of the sum, not a property of the column.
fn ratio(top: f64, bottom: f64) -> String {
    if bottom.abs() <= TOLERANCE {
        return "—".to_string();
    }
    format_number(top / bottom.abs(), RATIO_DIGITS)
}

/// A force with the precision of the report.
fn force_value(value: f64) -> String {
    format_number(value, FORCE_DIGITS)
}

/// A value of the export, or a dash when the cell was empty.
fn optional_value(value: Option<f64>) -> String {
    match value {
        Some(value) => force_value(value),
        None => "—".to_string(),
    }
}

/// A count of rows or elements.
fn count(value: usize) -> String {
    format_number(value as f64, COUNT_DIGITS)
}

/// A whole number, grouped the same way.
fn whole(value: u32) -> String {
    format_number(f64::from(value), COUNT_DIGITS)
}
