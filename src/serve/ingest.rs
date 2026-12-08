//! Provides the tool `ingest`: copies files of the served skills into the store under a project root, a folder no harness
//! scans, and answers the absolute path of each, to support an orchestrator so that it hands a worker the paths to read.

use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::served::{Scan, Served};
use super::store::{FileCopy, store_copies};
use super::{MAX_ANSWER_BYTES, ToolError};
use crate::library::{ReadError, SKILL_FILE, sha256_hex};
use crate::search::{FileEntry, SkillEntry};

/// The hex digits of the library version that name its folder in the store.
const VERSION_DIGITS: usize = 12;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct IngestArguments {
    root: String,
    items: Vec<IngestItem>,
    #[serde(default)]
    version: Option<String>,
    /// Add the sha256 of each file; left out by default.
    #[serde(default)]
    keep_hashes: bool,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct IngestItem {
    skill: String,
    /// One file. Left out: every file of the skill, or of `languages`.
    #[serde(default)]
    file: Option<String>,
    /// Copy only the language and code files of these languages, with every other file.
    #[serde(default)]
    languages: Option<Vec<String>>,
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
    /// The absolute path of the copy: `dir`, `skill` and `file` joined.
    path: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    sha256: Option<&'a str>,
}

/// Copies each chosen file to `<root>/<store>/<12 digits of version>/<skill>/<file>`. The checks
/// of the arguments and of each place run before the first write; a temp file that the call did
/// not make, a refused write, or a store that changes during the call can end it after some writes.
pub(super) fn ingest(served: &Served, arguments: &Value) -> Result<Value, ToolError> {
    let store = served.store();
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
    let scan = served.scan()?;
    let version = scan.version.0.as_str();
    if let Some(asked) = &arguments.version
        && *asked != version
    {
        return Err(ToolError::new(
            "changed",
            format!("the library is at version {version}, not {asked}; search again"),
        ));
    }
    let chosen = chosen_files(&scan, &arguments.items)?;
    let copies = chosen
        .into_iter()
        .map(|(entry, file)| read_copy(&scan, entry, file))
        .collect::<Result<Vec<_>, _>>()?;

    let digits = version
        .strip_prefix("sha256:")
        .and_then(|hex| hex.get(..VERSION_DIGITS))
        .expect("a library version is sha256: and 64 hex digits");
    let version_folder = store.join(digits);
    let dir = root.join(&version_folder);
    let answer = Ingested {
        version,
        dir: dir.to_string_lossy().into_owned(),
        files: copies
            .iter()
            .map(|copy| IngestedFile {
                skill: copy.skill,
                file: copy.file,
                path: dir
                    .join(copy.skill)
                    .join(copy.file)
                    .to_string_lossy()
                    .into_owned(),
                sha256: arguments.keep_hashes.then_some(copy.sha256.as_str()),
            })
            .collect(),
    };
    let answer = serde_json::to_value(&answer).expect("an answer of strings is JSON");
    // The size of the answer is the one limit of a call, so a skill of many files and long names
    // is split by its caller; the answer is known before the first write, so such a call is
    // refused whole.
    let bytes = answer.to_string().len();
    if bytes > MAX_ANSWER_BYTES {
        let files = copies.len();
        let fit = (files * MAX_ANSWER_BYTES / bytes).max(1);
        return Err(ToolError::new(
            "bad_arguments",
            format!(
                "the answer would be {bytes} bytes for {files} files, more than \
                 {MAX_ANSWER_BYTES}; split the items into calls of at most {fit} files, or \
                 give an item `languages` to copy only the language files you need"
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
    scan: &'a Scan,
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
        let entry = scan.entry(&item.skill)?;
        let files: Vec<&str> = match (&item.file, &item.languages) {
            (Some(_), Some(_)) => {
                return Err(ToolError::new(
                    "bad_arguments",
                    format!(
                        "the item of {} names both `file` and `languages`; give one",
                        item.skill
                    ),
                ));
            }
            (Some(file), None) => vec![served_file(entry, file)?],
            (None, languages) => {
                let languages = languages.as_deref();
                let kept = |file: &&FileEntry| is_for(file, languages);
                std::iter::once(SKILL_FILE)
                    .chain(
                        entry
                            .files
                            .iter()
                            .filter(kept)
                            .map(|file| file.path.as_str()),
                    )
                    .collect()
            }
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

/// True when `file` goes with a copy for `languages`: a file of no language always does, and a
/// language or code file when `languages` is left out or names its language.
fn is_for(file: &FileEntry, languages: Option<&[String]>) -> bool {
    match (&file.language, languages) {
        (Some(language), Some(languages)) => languages.contains(language),
        _ => true,
    }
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
    scan: &Scan,
    entry: &'a SkillEntry,
    file: &'a str,
) -> Result<FileCopy<'a>, ToolError> {
    let indexed = if file == SKILL_FILE {
        Some(entry.sha256.as_str())
    } else {
        entry
            .files
            .iter()
            .find(|known| known.path == file)
            .map(|known| known.sha256.as_str())
    };
    let bytes = scan.read(entry, file).map_err(|error| match error {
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
    Ok(FileCopy {
        skill: &entry.name,
        file,
        bytes,
        sha256,
    })
}
