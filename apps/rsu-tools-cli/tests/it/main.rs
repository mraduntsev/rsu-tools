//! The headless command refuses to start without both automation roots.

use rsu_tools_cli::require_roots;
use std::path::Path;

#[test]
fn refuses_to_start_without_a_read_root() {
    let message = require_roots(None, Some(Path::new("out")));
    assert!(message.is_err());
}

#[test]
fn refuses_to_start_without_a_write_root() {
    let message = require_roots(Some(Path::new("in")), None);
    assert!(message.is_err());
}

#[test]
fn refuses_an_empty_root() {
    assert!(require_roots(Some(Path::new("")), Some(Path::new("out"))).is_err());
    assert!(require_roots(Some(Path::new("in")), Some(Path::new(""))).is_err());
}

#[test]
fn accepts_both_roots() {
    assert!(require_roots(Some(Path::new("in")), Some(Path::new("out"))).is_ok());
}
