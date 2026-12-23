//! What the analysis of a set of rows must answer.
//!
//! Every set here is built by the test: no workbook is read, so the numbers are
//! chosen to be checkable by hand.

use proptest::prelude::*;
use rsu_extremes::{Error, Kind, analyse};
use rsu_model::{Force, ForceRecord, Forces};

/// One row with the axial force given by the caller and nothing else.
fn row(element: u32, load_case: u32, axial: f64) -> ForceRecord {
    let mut forces = Forces::default();
    forces.set(Force::N, Some(axial));
    ForceRecord {
        element,
        load_case,
        criterion: 1,
        side: 1,
        group: "A1".to_string(),
        loadings: String::new(),
        forces,
        extra: Vec::new(),
    }
}

#[test]
fn the_extreme_of_a_force_is_its_smallest_and_largest_value() {
    let rows = [row(1, 1, -5.0), row(2, 1, 3.0), row(3, 1, 10.0)];
    let analysis = analyse(&rows).expect("three rows");
    let min = analysis.extreme(Force::N, Kind::Min).expect("a minimum");
    let max = analysis.extreme(Force::N, Kind::Max).expect("a maximum");
    assert_eq!(min.value, -5.0);
    assert_eq!(rows[min.row].element, 1);
    assert_eq!(max.value, 10.0);
    assert_eq!(rows[max.row].element, 3);
    assert_eq!(analysis.rows(), 3);
    assert_eq!(analysis.elements(), 3);
}

#[test]
fn the_row_of_an_extreme_is_the_first_by_load_case_not_the_first_in_the_file() {
    let rows = [row(1, 7, 10.0), row(2, 2, 10.0)];
    let analysis = analyse(&rows).expect("two rows");
    let max = analysis.extreme(Force::N, Kind::Max).expect("a maximum");
    assert_eq!(max.ties, 2);
    assert_eq!(rows[max.row].load_case, 2);
}

#[test]
fn a_row_within_the_tolerance_is_a_tie_and_a_further_one_is_not() {
    let rows = [
        row(1, 1, 10.0),
        row(2, 1, 10.0 + 5e-7),
        row(3, 1, 10.0 - 1e-3),
    ];
    let analysis = analyse(&rows).expect("three rows");
    let max = analysis.extreme(Force::N, Kind::Max).expect("a maximum");
    assert_eq!(max.ties, 2);
}

#[test]
fn a_force_that_no_row_carries_has_no_extreme_and_no_summary() {
    let rows = [row(1, 1, 10.0)];
    let analysis = analyse(&rows).expect("one row");
    assert!(analysis.extreme(Force::Mk, Kind::Max).is_none());
    assert!(analysis.statistics(Force::Mk).is_none());
    assert!(analysis.held(Force::Mk, Kind::Max).is_none());
    assert_eq!(analysis.extremes().len(), 2);
    assert_eq!(analysis.statistics_all().len(), 1);
}

#[test]
fn the_summary_counts_the_values_and_their_spread() {
    let rows: Vec<ForceRecord> = (1..=5).map(|value| row(1, 1, f64::from(value))).collect();
    let analysis = analyse(&rows).expect("five rows");
    let summary = analysis.statistics(Force::N).expect("a summary");
    assert_eq!(summary.count, 5);
    assert_eq!(summary.lo, 1.0);
    assert_eq!(summary.hi, 5.0);
    assert_eq!(summary.range(), 4.0);
    assert_eq!(summary.mean, 3.0);
    assert!((summary.sigma - std::f64::consts::SQRT_2).abs() < 1e-12);
    assert_eq!(summary.p25, 2.0);
    assert_eq!(summary.p50, 3.0);
    assert_eq!(summary.p75, 4.0);
}

#[test]
fn a_percentile_interpolates_between_neighbours() {
    let rows: Vec<ForceRecord> = (1..=5).map(|value| row(1, 1, f64::from(value))).collect();
    let analysis = analyse(&rows).expect("five rows");
    let summary = analysis.statistics(Force::N).expect("a summary");
    assert!((summary.p01 - 1.04).abs() < 1e-12, "{}", summary.p01);
    assert!((summary.p99 - 4.96).abs() < 1e-12, "{}", summary.p99);
}

#[test]
fn a_value_within_the_tolerance_of_zero_is_a_zero() {
    let rows = [row(1, 1, 0.0), row(2, 1, 5e-7), row(3, 1, 0.01)];
    let analysis = analyse(&rows).expect("three rows");
    let summary = analysis.statistics(Force::N).expect("a summary");
    assert_eq!(summary.zeros, 2);
}

#[test]
fn a_row_without_the_force_is_not_counted_in_its_summary() {
    let mut missing = row(3, 1, 0.0);
    missing.forces.set(Force::N, None);
    let rows = [row(1, 1, 4.0), row(2, 1, 6.0), missing];
    let analysis = analyse(&rows).expect("three rows");
    let summary = analysis.statistics(Force::N).expect("a summary");
    assert_eq!(summary.count, 2);
    assert_eq!(summary.mean, 5.0);
}

#[test]
fn the_element_that_holds_the_peak_has_a_second_one_and_a_margin() {
    let rows = [row(1, 1, 10.0), row(2, 1, 7.0), row(2, 2, 9.0)];
    let analysis = analyse(&rows).expect("three rows");
    let held = analysis.held(Force::N, Kind::Max).expect("a holder");
    assert_eq!(held.element, 1);
    assert_eq!(held.value, 10.0);
    let second = held.second.expect("a second element");
    assert_eq!(second.element, 2);
    assert_eq!(second.value, 9.0);
    assert_eq!(held.margin(), Some(1.0));
    assert_eq!(held.share(), Some(0.9));
}

#[test]
fn the_second_element_names_the_row_where_it_reaches_its_value() {
    let rows = [row(1, 1, 10.0), row(2, 7, 9.0), row(2, 2, 9.0)];
    let analysis = analyse(&rows).expect("three rows");
    let held = analysis.held(Force::N, Kind::Max).expect("a holder");
    let second = held.second.expect("a second element");
    assert_eq!(second.element, 2);
    assert_eq!(rows[second.row].element, 2);
    assert_eq!(
        rows[second.row].load_case, 2,
        "the row of the second element is the first by load case"
    );
}

#[test]
fn the_margin_as_a_share_of_the_peak_is_what_the_window_leads_with() {
    let rows = [row(1, 1, 10.0), row(2, 1, 9.0)];
    let analysis = analyse(&rows).expect("two rows");
    let held = analysis.held(Force::N, Kind::Max).expect("a holder");
    let share = held.margin_share().expect("a share of the margin");
    assert!((share - 0.1).abs() < 1e-12, "share {share}");
    let rows = [row(1, 1, 10.0)];
    let analysis = analyse(&rows).expect("one row");
    let alone = analysis.held(Force::N, Kind::Max).expect("a holder");
    assert_eq!(alone.margin_share(), None, "one element has no margin");
}

#[test]
fn two_elements_that_share_the_peak_leave_no_margin() {
    let rows = [row(2, 1, 10.0), row(1, 1, 10.0)];
    let analysis = analyse(&rows).expect("two rows");
    let held = analysis.held(Force::N, Kind::Max).expect("a holder");
    assert_eq!(held.element, 1);
    assert_eq!(held.second.map(|second| second.element), Some(2));
    assert_eq!(held.margin(), Some(0.0));
    assert_eq!(held.share(), Some(1.0));
}

#[test]
fn the_smallest_value_is_held_by_its_own_element_with_a_margin_in_the_direction_of_the_minimum() {
    let rows = [row(1, 1, -5.0), row(2, 1, -4.0)];
    let analysis = analyse(&rows).expect("two rows");
    let held = analysis.held(Force::N, Kind::Min).expect("a holder");
    assert_eq!(held.element, 1);
    assert_eq!(held.value, -5.0);
    assert_eq!(held.margin(), Some(1.0));
}

#[test]
fn a_set_of_one_element_has_no_second_element() {
    let rows = [row(1, 1, 3.0), row(1, 2, 7.0)];
    let analysis = analyse(&rows).expect("two rows");
    let held = analysis.held(Force::N, Kind::Max).expect("a holder");
    assert_eq!(held.element, 1);
    assert_eq!(held.value, 7.0);
    assert!(held.second.is_none());
    assert_eq!(held.margin(), None);
    assert_eq!(held.share(), None);
}

#[test]
fn an_empty_set_is_an_error() {
    let rows: Vec<ForceRecord> = Vec::new();
    match analyse(&rows) {
        Err(Error::NoRows) => assert!(Error::NoRows.to_string().contains("nothing to analyse")),
        other => panic!("expected a set error, got {other:?}"),
    }
}

#[test]
fn the_forces_come_in_the_order_of_the_columns() {
    let mut both = row(1, 1, 1.0);
    both.forces.set(Force::Qy, Some(2.0));
    let rows = [both];
    let analysis = analyse(&rows).expect("one row");
    let kinds: Vec<(Force, Kind)> = analysis
        .extremes()
        .iter()
        .map(|extreme| (extreme.force, extreme.kind))
        .collect();
    assert_eq!(
        kinds,
        [
            (Force::N, Kind::Min),
            (Force::N, Kind::Max),
            (Force::Qy, Kind::Min),
            (Force::Qy, Kind::Max),
        ]
    );
    let names: Vec<&str> = analysis
        .extremes()
        .iter()
        .map(|extreme| extreme.kind.name())
        .collect();
    assert_eq!(names, ["min", "max", "min", "max"]);
}

#[test]
fn a_sign_change_is_the_distance_between_the_two_and_has_no_share() {
    let rows = [row(1, 1, 5.0), row(2, 1, -100.0)];
    let analysis = analyse(&rows).expect("two rows");
    let max = analysis.held(Force::N, Kind::Max).expect("a maximum");
    assert_eq!(max.value, 5.0);
    assert_eq!(max.margin(), Some(105.0), "from 5 to -100");
    assert_eq!(max.share(), None, "the second points the other way");
    assert_eq!(max.margin_share(), None);
    let min = analysis.held(Force::N, Kind::Min).expect("a minimum");
    assert_eq!(min.value, -100.0);
    assert_eq!(min.margin(), Some(105.0), "from -100 to 5");
    assert_eq!(min.margin_share(), None);
}

/// One row with the axial force given and the load group the caller names.
fn row_in_group(element: u32, group: &str, axial: f64) -> ForceRecord {
    let mut record = row(element, 1, axial);
    record.group = group.to_string();
    record
}

#[test]
fn an_empty_group_is_not_a_group() {
    let rows = [row_in_group(1, "", -5.0), row_in_group(2, "", 3.0)];
    let analysis = analyse(&rows).expect("two rows");
    assert!(
        analysis.groups().is_empty(),
        "an empty Г names no group, so the list of groups is empty"
    );
    assert!(
        analysis.by_group(Force::N).is_none(),
        "a cut by a group that no row names has nothing to say"
    );
}

#[test]
fn a_named_group_survives_next_to_an_empty_group() {
    let rows = [row_in_group(1, "", -5.0), row_in_group(2, "A1", 3.0)];
    let analysis = analyse(&rows).expect("two rows");
    assert_eq!(analysis.groups().len(), 1);
    assert_eq!(analysis.groups().first().map(String::as_str), Some("A1"));
    let by_group = analysis.by_group(Force::N).expect("a named group");
    assert_eq!(by_group.groups.len(), 1);
    assert_eq!(
        by_group.group("A1").map(|range| (range.lo, range.hi)),
        Some((3.0, 3.0)),
        "the row without a group does not widen the named one"
    );
}

proptest! {
    /// The margin goes from the extreme to the second in the direction of the
    /// extreme, so it is never negative; a second element on the other side of
    /// zero has no share.
    #[test]
    fn the_margin_is_the_distance_in_the_direction_of_the_extreme(
        first in -1_000_000i64..=1_000_000i64,
        second in -1_000_000i64..=1_000_000i64,
    ) {
        let a = first as f64 / 100.0;
        let b = second as f64 / 100.0;
        let rows = [row(1, 1, a), row(2, 1, b)];
        let analysis = analyse(&rows).expect("two rows");
        let hi = a.max(b);
        let lo = a.min(b);
        let max = analysis.held(Force::N, Kind::Max).expect("a maximum");
        let min = analysis.held(Force::N, Kind::Min).expect("a minimum");
        prop_assert_eq!(max.value, hi);
        prop_assert_eq!(max.margin(), Some(hi - lo));
        prop_assert!(max.margin().expect("a margin") >= 0.0);
        prop_assert_eq!(min.value, lo);
        prop_assert_eq!(min.margin(), Some(hi - lo));
        prop_assert!(min.margin().expect("a margin") >= 0.0);
        let opposite = (hi > 0.0 && lo < 0.0) || (hi < 0.0 && lo > 0.0);
        if opposite {
            prop_assert_eq!(max.share(), None);
            prop_assert_eq!(max.margin_share(), None);
            prop_assert_eq!(min.share(), None);
            prop_assert_eq!(min.margin_share(), None);
        }
    }
}
