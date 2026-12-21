//! Guard rails of the automation interface.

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
