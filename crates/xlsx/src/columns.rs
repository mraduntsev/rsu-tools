//! The vocabulary of the header row of the workbook.
//!
//! The names below are the contract (`docs/contracts/inputs.md`); a workbook
//! that does not carry them is an error with the header it found, not a
//! shorter table.

use rsu_model::Force;

/// The sheet of the workbook, when the export names it.
pub const SHEET: &str = "Стержни";

/// Names that carry identifiers rather than forces, folded to one spelling.
const SERVICE: [&str; 8] = ["КОЭ", "ЭЛЕМ", "НС", "КРТ", "СТ", "КС", "Г", "ЗАГРУЖЕНИЯ"];

/// Suffixes of service headers a wider export may add.
const SERVICE_SUFFIXES: [&str; 5] = ["ЖЁСТКОСТЬ_№", "СЕЧЕНИЕ_ТИП", "МАТЕРИАЛ", "ПОЛКА", "СТЕНКА"];

/// The thirteen headers the contract requires, in the order of the reference
/// export.
///
/// The load-case set `КС` is one of them although the reference set leaves it
/// empty: a column the contract names is required in the header even when it
/// carries no value.
pub fn required() -> Vec<String> {
    let mut names: Vec<String> = ["ЭЛЕМ", "НС", "КРТ", "СТ", "КС", "Г"]
        .iter()
        .map(|name| name.to_string())
        .collect();
    names.extend(Force::ALL.iter().map(|force| force.header()));
    names.push("ЗАГРУЖЕНИЯ".to_string());
    names
}

/// Whether a header of a wider export names an identifier rather than a force.
pub fn is_service(header: &str) -> bool {
    let folded = fold(header);
    SERVICE.contains(&folded.as_str())
        || SERVICE_SUFFIXES
            .iter()
            .any(|suffix| folded.ends_with(suffix))
}

/// One spelling for a header that the export may write in two ways.
fn fold(header: &str) -> String {
    let upper = header.trim().to_uppercase();
    match upper.as_str() {
        "КЭ" => "КОЭ".to_string(),
        _ => upper,
    }
}

#[cfg(test)]
mod tests {
    use super::{is_service, required};

    #[test]
    fn the_required_header_has_thirteen_columns() {
        assert_eq!(required().len(), 13);
    }

    #[test]
    fn the_forces_stand_between_the_group_and_the_loadings() {
        let names = required();
        assert_eq!(names.get(5).map(String::as_str), Some("Г"));
        assert_eq!(names.get(6).map(String::as_str), Some("N, т"));
        assert_eq!(names.get(11).map(String::as_str), Some("QY, т"));
        assert_eq!(names.get(12).map(String::as_str), Some("ЗАГРУЖЕНИЯ"));
    }

    #[test]
    fn the_load_case_set_is_required_although_it_carries_nothing() {
        assert!(required().iter().any(|name| name == "КС"));
        assert!(is_service("КС"));
    }

    #[test]
    fn a_force_header_is_not_a_service_name() {
        assert!(!is_service("N, т"));
        assert!(!is_service("QY, т"));
    }

    #[test]
    fn a_stiffness_suffix_is_a_service_name() {
        assert!(is_service("ЖЁСТКОСТЬ_№"));
        assert!(is_service("СЕЧЕНИЕ_ТИП"));
        assert!(is_service("МАТЕРИАЛ"));
    }

    #[test]
    fn the_synonym_of_the_coefficient_column_folds_to_one_name() {
        assert!(is_service("кэ"));
        assert!(is_service(" КОЭ "));
        assert!(!is_service("КЭ, т"));
    }
}
