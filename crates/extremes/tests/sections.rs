//! What the report asks of a set of rows beyond the extremes: which group the
//! peak belongs to, which criterion gives it, and which row carries the most at
//! once.
//!
//! Every set here is built by the test, so the numbers are checkable by hand.

use rsu_extremes::{Kind, analyse, analyse_top};
use rsu_model::{Force, ForceRecord, Forces};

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

/// A row of the axial force only.
fn axial(element: u32, load_case: u32, criterion: u32, group: &str, value: f64) -> ForceRecord {
    row(element, load_case, criterion, group, &[(Force::N, value)])
}

#[test]
fn a_group_holds_its_own_ends() {
    let rows = [
        axial(1, 1, 1, "A1", 10.0),
        axial(2, 1, 1, "A1", -4.0),
        axial(3, 1, 1, "B1", 7.0),
        axial(4, 1, 1, "B1", 2.0),
    ];
    let analysis = analyse(&rows).expect("four rows");
    let groups = analysis.by_group(Force::N).expect("groups of N");
    assert_eq!(groups.groups.len(), 2);
    let a1 = groups.group("A1").expect("the group A1");
    assert_eq!((a1.lo, a1.hi), (-4.0, 10.0));
    let b1 = groups.group("B1").expect("the group B1");
    assert_eq!((b1.lo, b1.hi), (2.0, 7.0));
    assert_eq!(a1.span(), 14.0);
}

#[test]
fn the_peak_belongs_to_the_group_that_reaches_it() {
    let rows = [
        axial(1, 1, 1, "A1", 10.0),
        axial(2, 1, 1, "B1", -4.0),
        axial(3, 1, 1, "B1", 7.0),
    ];
    let analysis = analyse(&rows).expect("three rows");
    let groups = analysis.by_group(Force::N).expect("groups of N");
    assert_eq!(
        groups.highest_group().map(|group| group.group.as_str()),
        Some("A1")
    );
    assert_eq!(
        groups.lowest_group().map(|group| group.group.as_str()),
        Some("B1")
    );
    assert_eq!(groups.span(), Some(14.0));
}

#[test]
fn the_groups_of_the_set_are_kept_even_when_a_force_skips_one() {
    let mut without = axial(3, 1, 1, "B1", 0.0);
    without.forces.set(Force::N, None);
    without.forces.set(Force::Qy, Some(1.0));
    let rows = [axial(1, 1, 1, "A1", 10.0), without];
    let analysis = analyse(&rows).expect("two rows");
    assert_eq!(analysis.groups(), ["A1", "B1"]);
    let groups = analysis.by_group(Force::N).expect("groups of N");
    assert!(groups.group("B1").is_none());
    assert_eq!(groups.groups.len(), 1);
}

#[test]
fn the_worst_criteria_come_first_and_a_tie_is_ordered_by_number() {
    let rows = [
        axial(1, 1, 3, "A1", 5.0),
        axial(2, 1, 2, "A1", 10.0),
        axial(3, 1, 7, "A1", 10.0),
        axial(4, 1, 1, "A1", 1.0),
    ];
    let analysis = analyse(&rows).expect("four rows");
    let criteria = analysis.by_criterion(Force::N).expect("criteria of N");
    let numbers: Vec<u32> = criteria.top.iter().map(|range| range.criterion).collect();
    assert_eq!(numbers, [2, 7, 3, 1]);
}

#[test]
fn a_criterion_keeps_its_own_ends() {
    let rows = [
        axial(1, 1, 2, "A1", 10.0),
        axial(2, 1, 2, "A1", -3.0),
        axial(3, 1, 2, "A1", 4.0),
    ];
    let analysis = analyse(&rows).expect("three rows");
    let criteria = analysis.by_criterion(Force::N).expect("criteria of N");
    let worst = criteria.top.first().expect("a criterion");
    assert_eq!(worst.criterion, 2);
    assert_eq!((worst.lo, worst.hi), (-3.0, 10.0));
    assert_eq!(worst.span(), 13.0);
}

#[test]
fn the_table_of_criteria_holds_at_most_top_rows() {
    let rows: Vec<ForceRecord> = (1..=9)
        .map(|value| axial(1, 1, value, "A1", f64::from(value)))
        .collect();
    let analysis = analyse_top(&rows, 3).expect("nine rows");
    let criteria = analysis.by_criterion(Force::N).expect("criteria of N");
    assert_eq!(criteria.top.len(), 3);
    let numbers: Vec<u32> = criteria.top.iter().map(|range| range.criterion).collect();
    assert_eq!(numbers, [9, 8, 7]);
}

#[test]
fn the_row_of_a_criterion_peak_is_the_first_by_the_order_of_the_report() {
    let rows = [axial(1, 5, 2, "A1", 10.0), axial(2, 1, 2, "A1", 10.0)];
    let analysis = analyse(&rows).expect("two rows");
    let criteria = analysis.by_criterion(Force::N).expect("criteria of N");
    let worst = criteria.top.first().expect("a criterion");
    assert_eq!(rows.get(worst.row).map(|row| row.element), Some(2));
}

#[test]
fn the_index_of_a_row_is_the_sum_of_its_shares() {
    let rows = [
        row(1, 1, 1, "A1", &[(Force::N, 10.0), (Force::Mk, 0.0)]),
        row(2, 1, 1, "A1", &[(Force::N, 5.0), (Force::Mk, 2.0)]),
    ];
    let analysis = analyse(&rows).expect("two rows");
    let loading = analysis.loading();
    let worst = loading.rows.first().expect("a row");
    assert_eq!(rows.get(worst.row).map(|row| row.element), Some(2));
    assert!((worst.score - 1.5).abs() < 1e-12, "{}", worst.score);
}

#[test]
fn the_worst_row_is_not_a_peak_of_any_force() {
    let rows = [
        row(1, 1, 1, "A1", &[(Force::N, 10.0), (Force::Mk, 0.0)]),
        row(2, 1, 1, "A1", &[(Force::N, 0.0), (Force::Mk, 2.0)]),
        row(3, 1, 1, "A1", &[(Force::N, 9.0), (Force::Mk, 1.9)]),
    ];
    let analysis = analyse(&rows).expect("three rows");
    let worst = analysis.loading().rows.first().expect("a row");
    assert_eq!(rows.get(worst.row).map(|row| row.element), Some(3));
    assert!((worst.score - 1.85).abs() < 1e-12, "{}", worst.score);
    assert!(
        analysis
            .extreme(Force::N, Kind::Max)
            .is_some_and(|extreme| { rows.get(extreme.row).map(|row| row.element) == Some(1) })
    );
}

#[test]
fn two_rows_of_the_same_index_are_ordered_by_the_report() {
    let rows = [axial(1, 9, 1, "A1", 10.0), axial(2, 2, 1, "A1", 10.0)];
    let analysis = analyse(&rows).expect("two rows");
    let first = analysis.loading().rows.first().expect("a row");
    assert_eq!(rows.get(first.row).map(|row| row.element), Some(2));
}

#[test]
fn the_donors_count_the_elements_of_the_most_loaded_rows() {
    let mut rows: Vec<ForceRecord> = (0..99)
        .map(|index| axial(7, index + 1, 1, "A1", 1.0))
        .collect();
    rows.push(axial(8, 100, 1, "A1", 1.0));
    rows.push(axial(9, 101, 1, "A1", 10.0));
    let analysis = analyse(&rows).expect("a hundred and one rows");
    let donors = &analysis.loading().donors;
    assert_eq!(
        donors
            .iter()
            .map(|donor| (donor.element, donor.rows))
            .collect::<Vec<_>>(),
        [(7, 99), (9, 1)]
    );
}

#[test]
fn a_force_that_no_row_carries_holds_no_group_and_no_criterion() {
    let rows = [axial(1, 1, 1, "A1", 3.0)];
    let analysis = analyse(&rows).expect("one row");
    assert!(analysis.by_group(Force::Mk).is_none());
    assert!(analysis.by_criterion(Force::Mk).is_none());
    assert_eq!(analysis.groups_all().len(), 1);
    assert_eq!(analysis.criteria_all().len(), 1);
}
