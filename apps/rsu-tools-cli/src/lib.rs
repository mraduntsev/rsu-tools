//! Guard rails and commands of the headless interface.

use std::path::Path;

/// Checks the roots the automation interface may read and write.
///
/// The interface must not start without both roots: a process that can read
/// any file on the machine cannot be handed to another program safely.
pub fn require_roots(read: Option<&Path>, write: Option<&Path>) -> Result<(), String> {
    match (read, write) {
        (Some(read), Some(write)) => {
            if read.as_os_str().is_empty() {
                return Err("--automation-read-root must not be empty".to_string());
            }
            if write.as_os_str().is_empty() {
                return Err("--automation-write-root must not be empty".to_string());
            }
            Ok(())
        }
        (None, _) => Err("--automation-read-root is required".to_string()),
        (_, None) => Err("--automation-write-root is required".to_string()),
    }
}

/// Prints what the reader finds in a folder of workbooks, and writes nothing.
///
/// This is how a person checks a folder before a report and how the reader is
/// measured against the reference set: one line per workbook, then the totals.
pub fn read(folder: &Path) -> Result<(), String> {
    let books = rsu_xlsx::read_folder(folder).map_err(|error| error.to_string())?;
    let mut rows = 0;
    let mut elements = 0;
    for book in &books {
        rows += book.rows();
        elements += book.elements().len();
        let sheet = match book.chosen_longest() {
            true => format!("{} (the longest sheet)", book.sheet()),
            false => book.sheet().to_string(),
        };
        let range = match book.element_range() {
            Some((first, last)) => format!("{}..{}", whole(first), whole(last)),
            None => "—".to_string(),
        };
        println!(
            "{}: sheet {sheet}, {} rows, {} elements, {range}",
            book.file(),
            count(book.rows()),
            count(book.elements().len())
        );
    }
    println!(
        "{} workbooks, {} rows, {} elements",
        count(books.len()),
        count(rows),
        count(elements)
    );
    Ok(())
}

/// Prints the governing values of a folder and the summary of the six columns,
/// and writes nothing.
///
/// The rows of every workbook are analysed together: the report answers about
/// the model, not about one file.
pub fn extremes(folder: &Path) -> Result<(), String> {
    let books = rsu_xlsx::read_folder(folder).map_err(|error| error.to_string())?;
    let rows: Vec<&rsu_model::ForceRecord> = books.iter().flat_map(|book| book.records()).collect();
    let analysis =
        rsu_extremes::analyse(rows.iter().copied()).map_err(|error| error.to_string())?;
    println!(
        "{} rows, {} elements",
        count(analysis.rows()),
        count(analysis.elements())
    );
    println!("== governing values");
    for extreme in analysis.extremes() {
        println!(
            "{}: {} {} at {}, {} at the value",
            extreme.force.header(),
            extreme.kind.name(),
            force_value(extreme.value),
            context(rows.get(extreme.row).copied()),
            rows_word(extreme.ties)
        );
    }
    println!("== who holds the extreme");
    for held in analysis.held_all() {
        let head = format!(
            "{} {}: element {} {}",
            held.force.header(),
            held.kind.name(),
            whole(held.element),
            force_value(held.value)
        );
        match held.second {
            Some(second) => {
                let margin = held.margin().unwrap_or(f64::NAN);
                let tail = match held.share() {
                    Some(share) => format!(", {}", rsu_core::format_share(1.0 - share)),
                    None => String::new(),
                };
                println!(
                    "{head}, second {} {}, margin {} {}{tail}",
                    whole(second.element),
                    force_value(second.value),
                    force_value(margin),
                    held.force.unit()
                );
            }
            None => println!("{head}, no second element"),
        }
    }
    println!("== summary");
    for summary in analysis.statistics_all() {
        println!(
            "{}: {} values, {}..{}, mean {}, σ {}, p01 {}, p25 {}, p50 {}, p75 {}, p99 {}, zeros {}",
            summary.force.header(),
            count(summary.count),
            force_value(summary.lo),
            force_value(summary.hi),
            force_value(summary.mean),
            force_value(summary.sigma),
            force_value(summary.p01),
            force_value(summary.p25),
            force_value(summary.p50),
            force_value(summary.p75),
            force_value(summary.p99),
            count(summary.zeros)
        );
    }
    Ok(())
}

/// The row an extreme is read from, the way the report names it.
fn context(row: Option<&rsu_model::ForceRecord>) -> String {
    match row {
        Some(record) => format!(
            "element {} (НС {}, КРТ {}, {}, СТ {})",
            whole(record.element),
            whole(record.load_case),
            whole(record.criterion),
            record.group,
            whole(record.side)
        ),
        None => "a row the analysis does not hold".to_string(),
    }
}

/// A force with the precision of the report.
fn force_value(value: f64) -> String {
    rsu_core::format_number(value, rsu_core::FORCE_DIGITS)
}

/// A count of rows, with the word that agrees with it.
fn rows_word(value: usize) -> String {
    match value {
        1 => "1 row".to_string(),
        other => format!("{} rows", count(other)),
    }
}

/// A count the way a reader expects it: grouped, with no decimals.
fn count(value: usize) -> String {
    rsu_core::format_number(value as f64, rsu_core::COUNT_DIGITS)
}

/// A whole number, grouped the same way.
fn whole(value: u32) -> String {
    rsu_core::format_number(f64::from(value), rsu_core::COUNT_DIGITS)
}

/// Finds calls of `format_number` whose digits are a literal.
///
/// The precision is written in `docs/contracts/report.md` and held by
/// [`rsu_core`]; a number of digits written at the call site is a second copy
/// of the contract, and the test below reports it with its value.
pub fn literal_digits(source: &str) -> Vec<String> {
    let mut found = Vec::new();
    for (index, _) in source.match_indices("format_number(") {
        let Some(rest) = source.get(index + "format_number(".len()..) else {
            continue;
        };
        let Some((arguments, _)) = rest.split_once(')') else {
            continue;
        };
        let Some((_, digits)) = arguments.rsplit_once(',') else {
            continue;
        };
        let digits = digits.trim();
        if digits.starts_with(|character: char| character.is_ascii_digit()) {
            found.push(digits.to_string());
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::literal_digits;

    #[test]
    fn the_digits_of_a_number_come_from_the_contract_not_from_a_literal() {
        let source = include_str!("lib.rs");
        let production = source.split("#[cfg(test)]").next().unwrap_or_default();
        let literals = literal_digits(production);
        assert!(literals.is_empty(), "literal digits: {literals:?}");
    }

    #[test]
    fn a_planted_literal_is_found() {
        assert_eq!(
            literal_digits("rsu_core::format_number(value, 4)"),
            vec!["4".to_string()]
        );
        assert!(
            literal_digits("rsu_core::format_number(value, rsu_core::FORCE_DIGITS)").is_empty()
        );
    }
}
