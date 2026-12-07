//! The libraries that the tools read, opened once from the options of a door: both doors open them
//! here, so both refuse the same options with the same line.

use std::path::PathBuf;

use super::ServeOptions;
use crate::library::{Embedded, Libraries, LibraryError};

/// The libraries that every tool reads, opened once from the options of a door.
#[derive(Debug)]
pub(super) struct Served {
    pub(super) libraries: Libraries,
    /// Where `ingest` writes, relative to the `root` of each call.
    pub(super) store: PathBuf,
}

/// Why a door cannot open the libraries of its options. The text is the `error:` line of the door.
#[derive(thiserror::Error, Debug)]
pub(super) enum OpenError {
    #[error("--only leaves no library; give at least one --library")]
    NoLibraryLeft,
    #[error(transparent)]
    Library(#[from] LibraryError),
}

impl Served {
    /// The folders of `options` in their order, then the embedded library
    /// unless `options` leaves it out.
    ///
    /// # Errors
    /// [`OpenError::NoLibraryLeft`] for options that leave the embedded
    /// library out and give no folder, checked first, and
    /// [`LibraryError::NoLibrary`] for a folder that does not exist or is not
    /// a folder.
    pub(super) fn open(options: &ServeOptions) -> Result<Served, OpenError> {
        if options.only_given_libraries && options.libraries.is_empty() {
            return Err(OpenError::NoLibraryLeft);
        }
        let embedded = if options.only_given_libraries {
            Embedded::Left
        } else {
            Embedded::Last
        };
        let libraries = Libraries::open(&options.libraries, embedded)?;
        let store = options
            .store
            .clone()
            .unwrap_or_else(|| PathBuf::from(".super-skills"));
        Ok(Served { libraries, store })
    }
}
