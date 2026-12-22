//! Where the inputs and the outputs live.
//!
//! No path is written into a reader, a screen or a report: they all ask this
//! module. The names below are the only place that knows the layout of an
//! export folder.

use std::path::{Path, PathBuf};

/// Folder for the generated reports, next to the data directory.
const REPORTS: &str = "отчеты";

/// Directory for the reports that belong to `data_dir`.
///
/// The reports sit next to the data, not inside it: a second run would
/// otherwise pick up its own output as input.
pub fn reports_dir_for(data_dir: &Path) -> PathBuf {
    match data_dir.parent() {
        Some(parent) => parent.join(REPORTS),
        None => PathBuf::from(REPORTS),
    }
}

#[cfg(test)]
mod tests {
    use super::reports_dir_for;
    use std::path::Path;

    #[test]
    fn the_reports_sit_next_to_the_data() {
        let reports = reports_dir_for(Path::new("C:/work/project/data"));
        assert!(reports.ends_with("отчеты"));
        assert!(reports.parent().is_some_and(|dir| dir.ends_with("project")));
    }
}
