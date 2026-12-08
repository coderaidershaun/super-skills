//! Provides the libraries that a door opens once and every tool reads again on each call, with the version, the entry of a
//! name, near names for a wrong one and the bytes of a file, to support every tool so that no two tools can disagree.

use std::collections::BTreeSet;
use std::io;
use std::path::{Path, PathBuf};

use serde::Serialize;

use super::{ServeOptions, ToolError};
use crate::library::{Embedded, Libraries, LibraryError, ReadError, library_version};
use crate::search::{self, Index, IndexVersion, Layers, SearchError, SearchRequest, SkillEntry};
use crate::vocabulary::embedded_version;

/// The libraries that every tool reads, opened once from the options of a door.
#[derive(Debug)]
pub(super) struct Served {
    libraries: Libraries,
    /// Where `ingest` writes, relative to the `root` of each call.
    store: PathBuf,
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
    index: Index,
    pub(super) version: IndexVersion,
    /// The links and the layer of each served skill of `index`.
    pub(super) layers: Layers,
    libraries: &'a Libraries,
}

/// What `head` reports of the library: its version and the name of each served skill, in name
/// order, each once.
#[derive(Debug)]
pub(super) struct Listing {
    pub(super) version: IndexVersion,
    pub(super) names: Vec<String>,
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
        let layers = Layers::of(&index);
        Ok(Scan {
            index,
            version,
            layers,
            libraries: &self.libraries,
        })
    }

    /// The version and the names from the list of the served files. `head` asks for this and
    /// builds no index: a scan also reads each skill that an earlier library hides, and words
    /// what it cannot read in another way.
    ///
    /// # Errors
    /// The refusal `unreadable` for a library folder that cannot be listed.
    pub(super) fn listing(&self) -> Result<Listing, ToolError> {
        let files = self
            .libraries
            .served_files()
            .map_err(|error| unreadable(&error))?;
        let names = skill_names(&files);
        let version = IndexVersion(library_version(files, Some(&embedded_version())));
        Ok(Listing { version, names })
    }

    /// Each folder that no tool serves, because it has a skill's name and holds no `SKILL.md`.
    ///
    /// # Errors
    /// The refusal `unreadable` for a library folder that cannot be listed.
    pub(super) fn skipped(&self) -> Result<Vec<PathBuf>, ToolError> {
        self.libraries
            .skipped_folders()
            .map_err(|error| unreadable(&error))
    }

    /// The name of the first library, which `head` reports.
    pub(super) fn name(&self) -> &str {
        self.libraries.name()
    }

    /// Where `ingest` writes, relative to the `root` of each call.
    pub(super) fn store(&self) -> &Path {
        &self.store
    }
}

impl Scan<'_> {
    /// The entry that serves `name`: the one no earlier library hides.
    ///
    /// # Errors
    /// The refusal `not_found` for a name that no served library holds.
    pub(super) fn entry(&self, name: &str) -> Result<&SkillEntry, ToolError> {
        self.find(name).ok_or_else(|| self.not_found(&[name]))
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
            return Err(self.not_found(&unknown));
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

    /// The answer of the search `request` over this scan, under its version.
    ///
    /// # Errors
    /// The [`SearchError`] of a request that the search refuses.
    pub(super) fn search(&self, request: &SearchRequest) -> Result<impl Serialize, SearchError> {
        search::search(&self.index, &self.version, request)
    }

    /// The same two facts as [`Served::listing`], read from the index of this scan.
    pub(super) fn listing(&self) -> Listing {
        let names: BTreeSet<&str> = self.served().map(|entry| entry.name.as_str()).collect();
        Listing {
            version: self.version.clone(),
            names: names.into_iter().map(str::to_owned).collect(),
        }
    }

    /// The refusal `not_found` for `names`, each with the served names nearest to it.
    fn not_found(&self, names: &[&str]) -> ToolError {
        let served: Vec<&str> = self.served().map(|entry| entry.name.as_str()).collect();
        let named: Vec<String> = names
            .iter()
            .map(|name| match near_names(name, &served).as_slice() {
                [] => (*name).to_owned(),
                near => format!("{name} (did you mean {}?)", near.join(" or ")),
            })
            .collect();
        ToolError::new(
            "not_found",
            format!(
                "no served library holds a skill named {}; `head` with include [\"names\"] lists \
                 every skill",
                named.join(", ")
            ),
        )
    }

    fn find(&self, name: &str) -> Option<&SkillEntry> {
        self.served().find(|entry| entry.name == name)
    }

    /// Each entry that no earlier library hides, in the order of the index.
    pub(super) fn served(&self) -> impl Iterator<Item = &SkillEntry> {
        self.index
            .skills
            .iter()
            .filter(|entry| entry.shadowed_by.is_none())
    }
}

/// The name of each served skill, in name order, each once. The paths are in
/// another order: `alpha-b/SKILL.md` sorts before `alpha/SKILL.md`.
fn skill_names(files: &[(String, String)]) -> Vec<String> {
    let names: BTreeSet<&str> = files
        .iter()
        .filter_map(|(path, _)| path.split('/').next())
        .collect();
    names.into_iter().map(str::to_owned).collect()
}

fn unreadable(error: &io::Error) -> ToolError {
    ToolError::new("unreadable", format!("cannot read the library: {error}"))
}

/// The most near names that a `not_found` refusal gives for one name.
const MAX_NEAR_NAMES: usize = 3;

/// The served names nearest to `name`, at most [`MAX_NEAR_NAMES`], sorted: those that hold it or
/// that it holds, such as `code-tdd` for `tdd`; else those a few letters away, such as
/// `code-tdd` for `code-tddd`.
fn near_names<'a>(name: &str, served: &[&'a str]) -> Vec<&'a str> {
    let mut near: Vec<&str> = served
        .iter()
        .copied()
        .filter(|other| other.contains(name) || name.contains(*other))
        .collect();
    if near.is_empty() {
        let most = name.chars().count() / 3 + 1;
        let mut scored: Vec<(usize, &str)> = served
            .iter()
            .map(|other| (edit_distance(name, other), *other))
            .filter(|(distance, _)| *distance <= most)
            .collect();
        scored.sort_unstable();
        near = scored.into_iter().map(|(_, other)| other).collect();
    } else {
        near.sort_unstable();
    }
    near.truncate(MAX_NEAR_NAMES);
    near
}

/// The fewest one-letter inserts, deletes and changes that turn `from` into `to`.
fn edit_distance(from: &str, to: &str) -> usize {
    let to: Vec<char> = to.chars().collect();
    let mut row: Vec<usize> = (0..=to.len()).collect();
    for (at, letter) in from.chars().enumerate() {
        let mut diagonal = row[0];
        row[0] = at + 1;
        for (column, other) in to.iter().enumerate() {
            let above = row[column + 1];
            let change = diagonal + usize::from(letter != *other);
            row[column + 1] = change.min(above + 1).min(row[column] + 1);
            diagonal = above;
        }
    }
    row[to.len()]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn near_names_are_names_that_hold_the_name_or_a_few_letters_away() {
        let served = ["code-tdd", "test-tdd", "code-errors", "diagram-mermaid"];

        assert_eq!(near_names("tdd", &served), ["code-tdd", "test-tdd"]);
        assert_eq!(near_names("code-errrors", &served), ["code-errors"]);
        assert_eq!(near_names("mermaid", &served), ["diagram-mermaid"]);
        assert!(near_names("spreadsheets", &served).is_empty());
        assert_eq!(edit_distance("kitten", "sitting"), 3);
    }

    #[test]
    fn a_scan_and_a_listing_name_the_same_version_and_the_same_skills() {
        let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/skills-serve");
        let options = ServeOptions {
            libraries: vec![fixtures.join("lib-a"), fixtures.join("lib-b")],
            ..ServeOptions::default()
        };
        let served = Served::open(&options).expect("the fixtures open");

        let listed = served.listing().expect("the libraries list");
        let scan = served.scan().expect("the libraries load");
        let scanned = scan.listing();

        let hidden = scan
            .index
            .skills
            .iter()
            .filter(|entry| entry.shadowed_by.is_some());
        assert_eq!(hidden.count(), 1, "`alpha` of lib-b is hidden by lib-a");
        assert_eq!(scanned.version, listed.version);
        assert_eq!(scanned.names, listed.names);
    }
}
