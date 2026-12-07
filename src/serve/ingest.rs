//! The tool `ingest`: copies files of the served skills into the store under a project root, a
//! folder that no harness scans, so an orchestrator can hand a worker the paths of its skills.

use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::ToolError;
use super::store::{Copy, sha256_hex, store_copies};
use crate::library::{Libraries, ReadError};
use crate::search::{Index, IndexVersion, SkillEntry};
use crate::vocabulary::embedded_version;

/// The most files of one call. With names of usual length, 50 entries of `{skill, file, sha256}`
/// stay under 10,000 bytes; the size check of the answer covers long names.
const MAX_FILES: usize = 50;
/// The most bytes of one answer, so that no harness diverts it to a file.
const MAX_ANSWER_BYTES: usize = 10_000;
/// The hex digits of the library version that name its folder in the store.
const VERSION_DIGITS: usize = 12;
const SKILL_FILE: &str = "SKILL.md";

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct IngestArguments {
    root: String,
    items: Vec<IngestItem>,
    #[serde(default)]
    version: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct IngestItem {
    skill: String,
    /// Left out: every file of the skill.
    #[serde(default)]
    file: Option<String>,
}

#[derive(Debug, Serialize)]
struct Ingested<'a> {
    version: &'a str,
    dir: String,
    files: Vec<IngestedFile<'a>>,
}

#[derive(Debug, Serialize)]
struct IngestedFile<'a> {
    skill: &'a str,
    file: &'a str,
    sha256: &'a str,
}

/// Copies each chosen file to `<root>/<store>/<12 digits of version>/<skill>/<file>`. Every check
/// runs before the first write, so a refused call writes nothing.
pub(super) fn ingest(
    libraries: &Libraries,
    store: &Path,
    arguments: &Value,
) -> Result<Value, ToolError> {
    if !is_plain_path(store) {
        return Err(ToolError::new(
            "bad_arguments",
            format!(
                "the server's --store {} is not a relative path below `root`, such as \
                 .super-skills; start the server with another --store",
                store.display()
            ),
        ));
    }
    let arguments: IngestArguments = serde_json::from_value(arguments.clone())
        .map_err(|error| ToolError::new("bad_arguments", error.to_string()))?;
    if arguments.items.is_empty() {
        return Err(ToolError::new(
            "bad_arguments",
            "`items` must name at least one skill",
        ));
    }
    let root = project_root(&arguments.root)?;
    let index =
        Index::load(libraries).map_err(|error| ToolError::new(error.code(), error.to_string()))?;
    let version = IndexVersion::of(&index, Some(&embedded_version())).0;
    if let Some(asked) = &arguments.version
        && *asked != version
    {
        return Err(ToolError::new(
            "changed",
            format!("the library is at version {version}, not {asked}; search again"),
        ));
    }
    let chosen = chosen_files(&index, &arguments.items)?;
    if chosen.len() > MAX_FILES {
        return Err(ToolError::new(
            "bad_arguments",
            format!(
                "the items name {} files, more than {MAX_FILES} in one call; split them into \
                 calls of at most {MAX_FILES} files, naming single files with `file` where a \
                 skill has many",
                chosen.len()
            ),
        ));
    }
    let copies = chosen
        .into_iter()
        .map(|(entry, file)| read_copy(libraries, entry, file))
        .collect::<Result<Vec<_>, _>>()?;

    let digits = version
        .strip_prefix("sha256:")
        .and_then(|hex| hex.get(..VERSION_DIGITS))
        .expect("a library version is sha256: and 64 hex digits");
    let version_folder = store.join(digits);
    let answer = Ingested {
        version: &version,
        dir: root.join(&version_folder).to_string_lossy().into_owned(),
        files: copies
            .iter()
            .map(|copy| IngestedFile {
                skill: copy.skill,
                file: copy.file,
                sha256: &copy.sha256,
            })
            .collect(),
    };
    let answer = serde_json::to_value(&answer).expect("an answer of strings is JSON");
    // Long names from an outside library can pass the limit below 50 files; the answer is known
    // before the first write, so such a call is refused whole.
    let bytes = answer.to_string().len();
    if bytes > MAX_ANSWER_BYTES {
        return Err(ToolError::new(
            "bad_arguments",
            format!(
                "the answer would be {bytes} bytes, more than {MAX_ANSWER_BYTES}; split the \
                 items into calls of fewer files"
            ),
        ));
    }
    store_copies(&root, store, &version_folder, &copies)?;
    Ok(answer)
}

/// `root` as the caller gave it, when it is an absolute path of a folder.
fn project_root(root: &str) -> Result<PathBuf, ToolError> {
    let path = PathBuf::from(root);
    if !path.is_absolute() {
        return Err(ToolError::new(
            "bad_arguments",
            format!("`root` must be an absolute path, got {root:?}"),
        ));
    }
    if !path.is_dir() {
        return Err(ToolError::new(
            "bad_arguments",
            format!("`root` {root:?} does not exist or is not a folder"),
        ));
    }
    Ok(path)
}

/// Each `(skill, file)` that the items name, in the order named, each once.
fn chosen_files<'a>(
    index: &'a Index,
    items: &'a [IngestItem],
) -> Result<Vec<(&'a SkillEntry, &'a str)>, ToolError> {
    let mut chosen: Vec<(&SkillEntry, &str)> = Vec::new();
    for item in items {
        if !is_plain_path(Path::new(&item.skill)) || item.skill.contains('/') {
            return Err(ToolError::new(
                "bad_arguments",
                format!("`skill` {:?} is not a skill name", item.skill),
            ));
        }
        let entry = index
            .skills
            .iter()
            .find(|entry| entry.shadowed_by.is_none() && entry.name == item.skill)
            .ok_or_else(|| {
                ToolError::new(
                    "not_found",
                    format!("no served library holds a skill named {}", item.skill),
                )
            })?;
        let files: Vec<&str> = match &item.file {
            Some(file) => vec![served_file(entry, file)?],
            None => std::iter::once(SKILL_FILE)
                .chain(entry.files.iter().map(|file| file.path.as_str()))
                .collect(),
        };
        for file in files {
            let is_new = !chosen
                .iter()
                .any(|(known, path)| known.name == entry.name && *path == file);
            if is_new {
                chosen.push((entry, file));
            }
        }
    }
    Ok(chosen)
}

/// `file` as the index names it, when it is a path inside the skill that the skill serves.
fn served_file<'a>(entry: &'a SkillEntry, file: &str) -> Result<&'a str, ToolError> {
    if !is_plain_path(Path::new(file)) {
        return Err(ToolError::new(
            "bad_arguments",
            format!("`file` {file:?} is not a path inside the skill"),
        ));
    }
    if file == SKILL_FILE {
        return Ok(SKILL_FILE);
    }
    entry
        .files
        .iter()
        .find(|known| known.path == file)
        .map(|known| known.path.as_str())
        .ok_or_else(|| {
            ToolError::new(
                "not_found",
                format!("the skill {} has no file {file}", entry.name),
            )
        })
}

/// A relative path that names only folders and a file below where it starts: no `..`, no `.`,
/// no root.
fn is_plain_path(path: &Path) -> bool {
    let mut components = path.components().peekable();
    components.peek().is_some()
        && components.all(|component| matches!(component, Component::Normal(_)))
}

/// The bytes the library serves now. Bytes that differ from the index mean the library changed
/// during the call, and a version folder must only ever hold the bytes of its version.
fn read_copy<'a>(
    libraries: &Libraries,
    entry: &'a SkillEntry,
    file: &'a str,
) -> Result<Copy<'a>, ToolError> {
    let indexed = if file == SKILL_FILE {
        Some(entry.sha256.as_str())
    } else {
        entry
            .files
            .iter()
            .find(|known| known.path == file)
            .map(|known| known.sha256.as_str())
    };
    let bytes = libraries
        .library(entry.library_priority)
        .read(&entry.name, file)
        .map_err(|error| match error {
            ReadError::NotFound => ToolError::new(
                "changed",
                format!("{}/{file} left the library during the call", entry.name),
            ),
            ReadError::Unreadable(message) => ToolError::new("unreadable", message),
        })?;
    let sha256 = sha256_hex(&bytes);
    if indexed != Some(sha256.as_str()) {
        return Err(ToolError::new(
            "changed",
            format!(
                "{}/{file} changed during the call; search again",
                entry.name
            ),
        ));
    }
    Ok(Copy {
        skill: &entry.name,
        file,
        bytes,
        sha256,
    })
}
