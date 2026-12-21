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
            Some((first, last)) => format!("{}..{}", element(first), element(last)),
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

/// A count the way a reader expects it: grouped, with no decimals.
fn count(value: usize) -> String {
    rsu_core::format_number(value as f64, 0)
}

/// An element number, grouped the same way.
fn element(value: u32) -> String {
    rsu_core::format_number(f64::from(value), 0)
}
