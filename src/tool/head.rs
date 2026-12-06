//! The tool `head`: the library's name, version and size, and on request its vocabulary, the
//! name of each served skill, the folders left out and the skills of each category.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use serde_json::{Value, json};

use super::ToolError;
use crate::engine::library::{Libraries, library_version};
use crate::engine::search::Index;
use crate::engine::vocabulary::{embedded_term_groups, embedded_version};

const PROTOCOL: &str = "skills/2";

/// The six fields that every answer has, then each part that `include`
/// names, in the order `terms`, `names`, `skipped`, `tree`.
pub(super) fn head(libraries: &Libraries, arguments: &Value) -> Result<Value, ToolError> {
    let include = Include::of(arguments)?;
    let unreadable =
        |error: &dyn std::fmt::Display| ToolError::new("unreadable", error.to_string());
    let files = libraries
        .served_files()
        .map_err(|error| unreadable(&error))?;
    let vocabulary = embedded_version();

    let skills = skill_names(&files);

    let mut answer = json!({
        "protocol": PROTOCOL,
        "library": libraries.name(),
        "version": library_version(files, Some(&vocabulary)),
        "skills": skills.len(),
        "vocabulary": vocabulary,
        "engine": engine(),
    });
    if include.has_terms {
        answer["terms"] = Value::Object(embedded_term_groups());
    }
    if include.has_names {
        answer["names"] = json!(skills);
    }
    if include.has_skipped {
        let folders = libraries
            .skipped_folders()
            .map_err(|error| unreadable(&error))?;
        answer["skipped"] = json!(folder_names(&folders));
    }
    if include.has_tree {
        let index = Index::load(libraries)
            .map_err(|error| ToolError::new(error.code(), error.to_string()))?;
        answer["tree"] = json!(tree(&index));
    }
    Ok(answer)
}

/// The crate version and the SQLite version that this binary holds: with the
/// library `version`, what decides the bytes of an answer.
fn engine() -> String {
    format!(
        "super-skills/{} sqlite/{}",
        env!("CARGO_PKG_VERSION"),
        rusqlite::version()
    )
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

/// Each category in name order with the name of each served skill that
/// claims it, in name order. A skill with no `metadata` has no category, so
/// only `names` lists it.
fn tree(index: &Index) -> BTreeMap<&str, BTreeSet<&str>> {
    let mut tree: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    let served = index
        .skills
        .iter()
        .filter(|entry| entry.shadowed_by.is_none());
    for entry in served {
        if let Some(metadata) = &entry.metadata {
            tree.entry(metadata.category.as_str())
                .or_default()
                .insert(entry.name.as_str());
        }
    }
    tree
}

/// The name of each folder, sorted, each once: two served folders may both
/// hold a folder of one name.
fn folder_names(folders: &[PathBuf]) -> Vec<String> {
    let names: BTreeSet<String> = folders
        .iter()
        .filter_map(|folder| folder.file_name())
        .map(|name| name.to_string_lossy().into_owned())
        .collect();
    names.into_iter().collect()
}

/// The parts of a `head` answer that the caller asked for beside its six fields.
#[derive(Debug, Default)]
struct Include {
    has_terms: bool,
    has_names: bool,
    has_skipped: bool,
    has_tree: bool,
}

impl Include {
    /// A missing or null `include` names nothing; any other value than a list
    /// of known names is refused, so a client never takes a missing part for
    /// an empty one.
    fn of(arguments: &Value) -> Result<Include, ToolError> {
        let bad = |message: String| ToolError::new("bad_arguments", message);
        let names = match arguments.get("include") {
            None | Some(Value::Null) => return Ok(Include::default()),
            Some(Value::Array(names)) => names,
            Some(other) => {
                return Err(bad(format!(
                    "`include` must be a list of names, got {other}"
                )));
            }
        };
        let mut include = Include::default();
        for name in names {
            match name.as_str() {
                Some("vocabulary") => include.has_terms = true,
                Some("names") => include.has_names = true,
                Some("skipped") => include.has_skipped = true,
                Some("tree") => include.has_tree = true,
                _ => {
                    return Err(bad(format!(
                        "`include` may hold only \"vocabulary\", \"names\", \"skipped\" and \"tree\", got {name}"
                    )));
                }
            }
        }
        Ok(include)
    }
}
