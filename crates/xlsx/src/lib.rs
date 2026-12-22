//! Reading the workbooks of the governing combinations.
//!
//! One folder of `*.xlsx` exports is the whole input of this version
//! (`docs/contracts/inputs.md`). A workbook is read into [`Workbook`]: the
//! sheet, the header row, and one [`rsu_model::ForceRecord`] per row below it.
//!
//! A workbook that does not carry the columns of the contract is an error with
//! the header it found, never a shorter table.

mod book;
mod columns;
mod error;

pub use book::{Workbook, read_folder, read_workbook, rows};
pub use columns::{SHEET, is_service, required};
pub use error::{Error, Refusal, Wanted};
