//! Reads of a folder that may not be there, where a missing one is an answer
//! and every other failure is still an error.

use std::fs::{self, ReadDir};
use std::io::{self, ErrorKind};
use std::path::Path;

/// The entries of the folder at `path`, or `None` when there is no folder there.
///
/// # Errors
/// Any failure of the listing other than a missing folder.
pub(crate) fn read_dir_if_present(path: &Path) -> io::Result<Option<ReadDir>> {
    match fs::read_dir(path) {
        Ok(entries) => Ok(Some(entries)),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}
