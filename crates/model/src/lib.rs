//! The vocabulary of the export of the governing combinations.
//!
//! One row of the workbook is one [`ForceRecord`]; the six forces of a row are
//! named by [`Force`], in the order of the columns of the export, so every
//! table of the document follows one order.
//!
//! The model holds no node, no bar, no mark and no storey: the export of the
//! governing combinations is by element.

/// One of the six forces of the export, in the order of its columns.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Force {
    /// Axial force.
    N,
    /// Torque.
    Mk,
    /// Bending moment about `y`.
    My,
    /// Shear along `z`.
    Qz,
    /// Bending moment about `z`.
    Mz,
    /// Shear along `y`.
    Qy,
}

impl Force {
    /// The six forces, in the order of the columns of the export.
    pub const ALL: [Force; 6] = [
        Force::N,
        Force::Mk,
        Force::My,
        Force::Qz,
        Force::Mz,
        Force::Qy,
    ];

    /// Position of the force in [`Force::ALL`].
    pub fn index(self) -> usize {
        match self {
            Force::N => 0,
            Force::Mk => 1,
            Force::My => 2,
            Force::Qz => 3,
            Force::Mz => 4,
            Force::Qy => 5,
        }
    }

    /// The name of the force without its unit, as a heading of a table.
    pub fn name(self) -> &'static str {
        match self {
            Force::N => "N",
            Force::Mk => "MK",
            Force::My => "MY",
            Force::Qz => "QZ",
            Force::Mz => "MZ",
            Force::Qy => "QY",
        }
    }

    /// The unit of the column, as the export writes it.
    pub fn unit(self) -> &'static str {
        match self {
            Force::N | Force::Qz | Force::Qy => "т",
            Force::Mk | Force::My | Force::Mz => "т*м",
        }
    }

    /// The header of the column in the workbook, unit included.
    pub fn header(self) -> String {
        format!("{}, {}", self.name(), self.unit())
    }
}

/// The six forces of one row, in the order of [`Force::ALL`].
///
/// A force that the row does not carry is `None`, never zero: the export has
/// cells with no value, and a zero is a number the export gave.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Forces {
    values: [Option<f64>; 6],
}

impl Forces {
    /// Builds the six values, in the order of [`Force::ALL`].
    pub fn new(values: [Option<f64>; 6]) -> Self {
        Self { values }
    }

    /// The value of one force, when the row carries it.
    pub fn get(self, force: Force) -> Option<f64> {
        self.values.get(force.index()).copied().flatten()
    }

    /// Writes the value of one force.
    pub fn set(&mut self, force: Force, value: Option<f64>) {
        if let Some(slot) = self.values.get_mut(force.index()) {
            *slot = value;
        }
    }

    /// The six forces with their values, in the order of [`Force::ALL`].
    pub fn iter(self) -> impl Iterator<Item = (Force, Option<f64>)> {
        Force::ALL
            .into_iter()
            .map(move |force| (force, self.get(force)))
    }
}

/// A column of numbers the contract does not name.
///
/// The reader keeps it so a wider export reads without a change of code; the
/// report of this version answers about the six forces of [`Force`] only.
#[derive(Debug, Clone, PartialEq)]
pub struct ExtraForce {
    /// The header of the column, as the workbook spells it.
    pub header: String,
    /// The value of the cell, when the row carries one.
    pub value: Option<f64>,
}

/// One row of the workbook of the governing combinations.
#[derive(Debug, Clone, PartialEq)]
pub struct ForceRecord {
    /// Element number the row belongs to.
    pub element: u32,
    /// Load case `НС`.
    pub load_case: u32,
    /// Criterion `КРТ`.
    pub criterion: u32,
    /// Side `СТ`.
    pub side: u32,
    /// Load group `Г`: `A1`, `B1`, `D1` in the reference set.
    pub group: String,
    /// The set of loadings `ЗАГРУЖЕНИЯ` that produced the row.
    pub loadings: String,
    /// The six forces of the row.
    pub forces: Forces,
    /// Columns of numbers the contract does not name, in the order of the sheet.
    pub extra: Vec<ExtraForce>,
}

impl ForceRecord {
    /// The value of one force of the row.
    pub fn force(&self, force: Force) -> Option<f64> {
        self.forces.get(force)
    }
}

#[cfg(test)]
mod tests {
    use super::{Force, Forces};

    #[test]
    fn the_six_forces_follow_the_order_of_the_columns() {
        let names: Vec<&str> = Force::ALL.iter().map(|force| force.name()).collect();
        assert_eq!(names, ["N", "MK", "MY", "QZ", "MZ", "QY"]);
    }

    #[test]
    fn every_force_names_the_header_of_its_column() {
        let headers: Vec<String> = Force::ALL.iter().map(|force| force.header()).collect();
        assert_eq!(
            headers,
            ["N, т", "MK, т*м", "MY, т*м", "QZ, т", "MZ, т*м", "QY, т"]
        );
    }

    #[test]
    fn a_force_the_row_does_not_carry_is_not_zero() {
        let forces = Forces::new([None, Some(0.0), None, None, None, None]);
        assert_eq!(forces.get(Force::N), None);
        assert_eq!(forces.get(Force::Mk), Some(0.0));
    }

    #[test]
    fn a_value_written_to_a_force_is_read_back_from_the_same_force() {
        let mut forces = Forces::default();
        forces.set(Force::Mz, Some(-18.507));
        assert_eq!(forces.get(Force::Mz), Some(-18.507));
        assert_eq!(forces.get(Force::My), None);
    }

    #[test]
    fn the_iterator_visits_every_force_once_in_order() {
        let forces = Forces::new([
            Some(1.0),
            Some(2.0),
            Some(3.0),
            Some(4.0),
            Some(5.0),
            Some(6.0),
        ]);
        let values: Vec<f64> = forces.iter().filter_map(|(_, value)| value).collect();
        assert_eq!(values, [1.0, 2.0, 3.0, 4.0, 5.0, 6.0]);
    }
}
