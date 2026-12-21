//! Where the inputs and the outputs live.
//!
//! No path is written into a reader, a screen or a report: they all ask this
//! module. The names below are the only place that knows the layout of an
//! export folder.

use std::path::{Path, PathBuf};

/// Folder under the project root that holds the exports.
const DATA: &str = "data";
/// Folder under the data directory that holds the tab exports.
const TAB: &str = "lira_tab";
/// File with the element marks.
const MARKS: &str = "марки_элементы.csv";
/// Folder for the generated reports, next to the data directory.
const REPORTS: &str = "отчёты";

/// Paths of one project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    data_dir: PathBuf,
}

impl Config {
    /// Builds the paths from the project root, the folder that holds `data/`.
    pub fn from_root(root: &Path) -> Self {
        Self {
            data_dir: root.join(DATA),
        }
    }

    /// Directory with the exports.
    pub fn data_dir(&self) -> &Path {
        &self.data_dir
    }

    /// Directory with the tab exports.
    pub fn tab_dir(&self) -> PathBuf {
        self.data_dir.join(TAB)
    }

    /// File with the element marks.
    pub fn marks_csv(&self) -> PathBuf {
        self.tab_dir().join(MARKS)
    }

    /// Directory for the generated reports.
    pub fn reports_dir(&self) -> PathBuf {
        Self::reports_dir_for(&self.data_dir)
    }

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
}

#[cfg(test)]
mod tests {
    use super::Config;
    use std::path::Path;

    #[test]
    fn the_tab_folder_sits_under_the_data_folder() {
        let config = Config::from_root(Path::new("C:/work/project"));
        assert!(config.tab_dir().ends_with("lira_tab"));
        assert!(
            config
                .tab_dir()
                .parent()
                .is_some_and(|dir| dir.ends_with("data"))
        );
    }

    #[test]
    fn the_marks_file_has_a_name_of_its_own() {
        let config = Config::from_root(Path::new("C:/work/project"));
        assert!(config.marks_csv().ends_with("марки_элементы.csv"));
    }

    #[test]
    fn the_reports_sit_next_to_the_data() {
        let reports = Config::reports_dir_for(Path::new("C:/work/project/data"));
        assert!(reports.ends_with("отчёты"));
        assert!(reports.parent().is_some_and(|dir| dir.ends_with("project")));
    }
}
