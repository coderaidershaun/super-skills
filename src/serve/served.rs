//! The libraries that the tools read, opened once from the options of a door and scanned again on
//! each call: a tool reads the index, its version and each file of a skill from one scan.

use std::path::PathBuf;

use super::{ServeOptions, ToolError};
use crate::library::{Embedded, Libraries, LibraryError, ReadError};
use crate::search::{Index, IndexVersion, SkillEntry};
use crate::vocabulary::embedded_version;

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

/// One scan of the served libraries: `index` and `version` belong to one state of the disk.
#[derive(Debug)]
pub(super) struct Scan<'a> {
    pub(super) index: Index,
    pub(super) version: IndexVersion,
    libraries: &'a Libraries,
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

    /// Reads every skill of the libraries from the disk, and names the version of what it read,
    /// with the vocabulary of the binary in it.
    ///
    /// # Errors
    /// The refusal of a library that cannot be read.
    pub(super) fn scan(&self) -> Result<Scan<'_>, ToolError> {
        let index = Index::load(&self.libraries)?;
        let version = IndexVersion::of(&index, Some(&embedded_version()));
        Ok(Scan {
            index,
            version,
            libraries: &self.libraries,
        })
    }
}

impl Scan<'_> {
    /// The entry that serves `name`: the one no earlier library hides.
    ///
    /// # Errors
    /// The refusal `not_found` for a name that no served library holds.
    pub(super) fn entry(&self, name: &str) -> Result<&SkillEntry, ToolError> {
        self.find(name).ok_or_else(|| not_found(&[name]))
    }

    /// The same for each name, in the order asked; one refusal names every unknown name.
    ///
    /// # Errors
    /// The refusal `not_found` when no served library holds one of the names.
    pub(super) fn entries(&self, names: &[String]) -> Result<Vec<&SkillEntry>, ToolError> {
        let mut entries = Vec::with_capacity(names.len());
        let mut unknown = Vec::new();
        for name in names {
            match self.find(name) {
                Some(entry) => entries.push(entry),
                None => unknown.push(name.as_str()),
            }
        }
        if !unknown.is_empty() {
            return Err(not_found(&unknown));
        }
        Ok(entries)
    }

    /// The bytes of one file of `entry`, from the library that serves it.
    ///
    /// # Errors
    /// A [`ReadError`], which each tool words in its own way.
    pub(super) fn read(&self, entry: &SkillEntry, file: &str) -> Result<Vec<u8>, ReadError> {
        self.libraries
            .library(entry.library_priority)
            .read(&entry.name, file)
    }

    fn find(&self, name: &str) -> Option<&SkillEntry> {
        self.index
            .skills
            .iter()
            .find(|entry| entry.shadowed_by.is_none() && entry.name == name)
    }
}

fn not_found(names: &[&str]) -> ToolError {
    ToolError::new(
        "not_found",
        format!("no served library holds a skill named {}", names.join(", ")),
    )
}
