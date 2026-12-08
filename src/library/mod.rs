//! Provides where skills come from and how the header of a `SKILL.md` is read, the folders and the embedded copy in
//! priority order with shadowing and the hash of every served file, to support every command so that each reads one library.

mod bundle;
mod folder;
mod hash;
mod header;

pub(crate) use hash::sha256_hex;
pub(crate) use header::{Header, HeaderError, Metadata, Parts, one_line};

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use folder::{
    at, has_real_skill_file, is_real_folder, is_skill_folder, is_skill_name, served_paths,
    skill_folder_names,
};

/// The file that makes a folder a skill.
pub(crate) const SKILL_FILE: &str = "SKILL.md";

/// Why the libraries could not be opened.
#[derive(thiserror::Error, Debug)]
pub(crate) enum LibraryError {
    #[error("library folder {} does not exist or is not a folder", path.display())]
    NoLibrary { path: PathBuf },
}

/// The name `head` reports for the library embedded in the binary.
const EMBEDDED_NAME: &str = "super-skills";

#[derive(Debug)]
pub(crate) enum Library {
    /// A folder of skill folders.
    Folder {
        root: PathBuf,
    },
    Embedded,
}

/// Why one file of a skill could not be read.
#[derive(Debug)]
pub(crate) enum ReadError {
    NotFound,
    Unreadable(String),
}

/// Whether the library embedded in the binary is served after the folders.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Embedded {
    Last,
    Left,
}

/// The libraries in priority order. A skill name in an earlier one hides the
/// whole skill of that name in every later one.
#[derive(Debug)]
pub(crate) struct Libraries {
    list: Vec<Library>,
    name: String,
}

/// One skill folder of one library. `library` and `shadowed_by` are positions
/// in the priority order.
#[derive(Debug)]
pub(crate) struct SkillPlace {
    pub(crate) skill: String,
    pub(crate) library: usize,
    /// The earlier library whose skill of the same name hides this one.
    pub(crate) shadowed_by: Option<usize>,
}

/// The `version` that `head` reports and every search answer carries:
/// `sha256:` and the SHA-256 of this text, in UTF-8. One line `<skill>/<file>`,
/// a tab, the file's lower-case hex SHA-256 and a newline for each served
/// file, sorted by that path as bytes; then the line `vocabulary`, a tab, the
/// vocabulary version (empty when there is none) and a newline.
pub(crate) fn library_version(
    mut files: Vec<(String, String)>,
    vocabulary: Option<&str>,
) -> String {
    files.sort();
    let mut preimage = String::new();
    for (path, sha) in &files {
        preimage.push_str(&format!("{path}\t{sha}\n"));
    }
    preimage.push_str(&format!("vocabulary\t{}\n", vocabulary.unwrap_or("")));
    format!("sha256:{}", sha256_hex(preimage.as_bytes()))
}

impl Libraries {
    /// The libraries of `folders` in the order given, then the embedded one
    /// unless `embedded` leaves it out. `head` reports the first library's name.
    pub(crate) fn open(folders: &[PathBuf], embedded: Embedded) -> Result<Libraries, LibraryError> {
        let mut list = Vec::new();
        for folder in folders {
            let canonical = folder.canonicalize().ok().filter(|path| path.is_dir());
            let Some(canonical) = canonical else {
                return Err(LibraryError::NoLibrary {
                    path: folder.clone(),
                });
            };
            list.push(Library::Folder { root: canonical });
        }
        if embedded == Embedded::Last {
            list.push(Library::Embedded);
        }
        let name = list
            .first()
            .map_or_else(|| EMBEDDED_NAME.to_string(), Library::name);
        Ok(Libraries { list, name })
    }

    pub(crate) fn name(&self) -> &str {
        &self.name
    }

    /// The library at `position` in the priority order.
    pub(crate) fn library(&self, position: usize) -> &Library {
        &self.list[position]
    }

    /// Every skill folder of every library, in priority order and then name
    /// order, each marked with the earlier library that hides it, if any.
    pub(crate) fn skill_places(&self) -> io::Result<Vec<SkillPlace>> {
        let mut owners: BTreeMap<String, usize> = BTreeMap::new();
        let mut places = Vec::new();
        for (position, library) in self.list.iter().enumerate() {
            for skill in library.skill_names()? {
                let owner = *owners.entry(skill.clone()).or_insert(position);
                places.push(SkillPlace {
                    skill,
                    library: position,
                    shadowed_by: (owner != position).then_some(owner),
                });
            }
        }
        Ok(places)
    }

    /// Each folder directly in a library folder that has a skill's name but
    /// holds no `SKILL.md`, so no tool serves it: in priority order, then by
    /// name.
    pub(crate) fn skipped_folders(&self) -> io::Result<Vec<PathBuf>> {
        let mut folders = Vec::new();
        for library in &self.list {
            folders.extend(library.skipped_folders()?);
        }
        Ok(folders)
    }

    /// Every served file as `(<skill>/<file>, file sha256)`, sorted by path:
    /// the files of the first library that has each skill.
    pub(crate) fn served_files(&self) -> io::Result<Vec<(String, String)>> {
        let mut files = Vec::new();
        for place in self.skill_places()? {
            if place.shadowed_by.is_some() {
                continue;
            }
            let skill = &place.skill;
            for (file, sha) in self.library(place.library).files(skill)? {
                files.push((format!("{skill}/{file}"), sha));
            }
        }
        files.sort();
        Ok(files)
    }
}

fn folder_name(path: &Path) -> String {
    path.file_name().map_or_else(
        || "library".to_string(),
        |name| name.to_string_lossy().into_owned(),
    )
}

impl Library {
    /// The name a search gives this library: its folder name, or the name of
    /// the embedded library.
    pub(crate) fn name(&self) -> String {
        match self {
            Library::Folder { root, .. } => folder_name(root),
            Library::Embedded => EMBEDDED_NAME.to_string(),
        }
    }

    fn skill_names(&self) -> io::Result<Vec<String>> {
        match self {
            Library::Embedded => {
                let mut names: Vec<String> = embedded_files()
                    .filter(|(_, file, _)| file == SKILL_FILE)
                    .map(|(skill, _, _)| skill)
                    .collect();
                names.sort();
                Ok(names)
            }
            Library::Folder { root } => {
                let mut names = skill_folder_names(root)?;
                names.sort();
                Ok(names)
            }
        }
    }

    /// Each real folder (not a link) with a skill's name whose `SKILL.md` is missing or is not a
    /// real file; none for the embedded library, which leaves such a folder out without naming it.
    fn skipped_folders(&self) -> io::Result<Vec<PathBuf>> {
        let Library::Folder { root, .. } = self else {
            return Ok(Vec::new());
        };
        let mut folders = Vec::new();
        for entry in fs::read_dir(root).map_err(at(root))? {
            let entry = entry.map_err(at(root))?;
            let name = entry.file_name().to_string_lossy().into_owned();
            let folder = root.join(&name);
            if is_skill_name(&name) && is_real_folder(&folder) && !has_real_skill_file(&folder) {
                folders.push(folder);
            }
        }
        folders.sort();
        Ok(folders)
    }

    /// The folder of `skill` in the library folder.
    pub(crate) fn skill_folder(&self, skill: &str) -> Option<PathBuf> {
        let Library::Folder { root } = self else {
            return None;
        };
        let own = root.join(skill);
        is_skill_folder(&own).then_some(own)
    }

    /// The files of one skill as `(path inside the skill, sha256)`: its
    /// served set.
    pub(crate) fn files(&self, skill: &str) -> io::Result<Vec<(String, String)>> {
        match self {
            Library::Embedded => Ok(embedded_files()
                .filter(|(s, _, _)| s == skill)
                .map(|(_, file, bytes)| (file, sha256_hex(bytes)))
                .collect()),
            Library::Folder { root, .. } => {
                let folder = self.skill_folder(skill).unwrap_or_else(|| root.join(skill));
                served_paths(&folder)?
                    .into_iter()
                    .map(|file| {
                        let path = folder.join(&file);
                        let bytes = fs::read(&path).map_err(at(&path))?;
                        Ok((file, sha256_hex(&bytes)))
                    })
                    .collect()
            }
        }
    }

    /// One file of the served set of `skill`, so a reader gets exactly the
    /// files that `head` hashes.
    pub(crate) fn read(&self, skill: &str, file: &str) -> Result<Vec<u8>, ReadError> {
        match self {
            Library::Embedded => embedded_files()
                .find(|(s, f, _)| s == skill && f == file)
                .map(|(_, _, bytes)| bytes.to_vec())
                .ok_or(ReadError::NotFound),
            Library::Folder { root, .. } => {
                let folder = self.skill_folder(skill).unwrap_or_else(|| root.join(skill));
                let unreadable = |error: io::Error| {
                    ReadError::Unreadable(format!("cannot read {skill}/{file}: {error}"))
                };
                let served = served_paths(&folder).map_err(unreadable)?;
                if !served.iter().any(|path| path == file) {
                    return Err(ReadError::NotFound);
                }
                fs::read(folder.join(file)).map_err(unreadable)
            }
        }
    }
}

/// The embedded library as `(skill, path inside the skill, bytes)`, for each
/// skill that holds a `SKILL.md`.
fn embedded_files() -> impl Iterator<Item = (String, String, &'static [u8])> {
    let root = Path::new(bundle::LIBRARY_ROOT);
    let all: Vec<(String, String, &'static [u8])> = bundle::walk()
        .into_iter()
        .filter_map(|(path, bytes)| {
            let inside = path.strip_prefix(root).ok()?;
            let (skill, file) = inside.to_str()?.split_once('/')?;
            Some((skill.to_string(), file.to_string(), bytes))
        })
        .collect();
    let skills: Vec<String> = all
        .iter()
        .filter(|(_, file, _)| file == SKILL_FILE)
        .map(|(skill, _, _)| skill.clone())
        .collect();
    all.into_iter()
        .filter(move |(skill, _, _)| skills.contains(skill))
}

/// The name and the `SKILL.md` text of each skill of the library embedded in the binary.
pub(crate) fn embedded_skill_texts() -> Vec<(String, String)> {
    embedded_files()
        .filter(|(_, file, _)| file == SKILL_FILE)
        .map(|(skill, _, bytes)| (skill, String::from_utf8_lossy(bytes).into_owned()))
        .collect()
}

/// Each file of the library embedded in the binary, as a path inside the
/// library: `<skill>/<file>`. A folder that holds no `SKILL.md` is listed
/// too, though no tool serves it.
pub(crate) fn embedded_paths() -> BTreeSet<PathBuf> {
    let mut paths = BTreeSet::new();
    for (path, _) in bundle::walk() {
        if let Ok(in_root) = path.strip_prefix(bundle::LIBRARY_ROOT) {
            paths.insert(in_root.to_path_buf());
        }
    }
    paths
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_embedded_library_comes_after_every_folder() {
        let folder =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/skills-serve/lib-a");

        let libraries = Libraries::open(&[folder], Embedded::Last).expect("the fixture opens");

        assert_eq!(libraries.list.len(), 2);
        assert!(matches!(libraries.library(0), Library::Folder { .. }));
        assert!(matches!(libraries.library(1), Library::Embedded));
        assert_eq!(libraries.name(), "lib-a");
    }
}
