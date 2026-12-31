//! Provides the tool `head`: the library's name, version and size, and on request its vocabulary, the names, the folders
//! left out and a catalogue of each category, to support a caller that browses so that it can pick skills with no search.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use serde::Serialize;
use serde_json::{Value, json};

use super::ToolError;
use super::served::{Scan, Served};
use crate::search::Layer;
use crate::vocabulary::{embedded_term_groups, embedded_version};

const PROTOCOL: &str = "skills/2";

/// The six fields that every answer has, then each part that `include`
/// names, in the order `terms`, `names`, `skipped`, `tree`.
pub(super) fn head(served: &Served, arguments: &Value) -> Result<Value, ToolError> {
    let include = Include::of(arguments)?;
    let listing = served.listing()?;
    let skipped = if include.has_skipped {
        Some(served.skipped()?)
    } else {
        None
    };
    let scan = if include.has_tree {
        Some(served.scan()?)
    } else {
        None
    };
    // A call that scans takes its version, its count and its names from that scan, so they and
    // the tree are of one state of the disk.
    let listing = match &scan {
        Some(scan) => scan.listing(),
        None => listing,
    };
    let vocabulary = embedded_version();

    let mut answer = json!({
        "protocol": PROTOCOL,
        "library": served.name(),
        "version": listing.version,
        "skills": listing.names.len(),
        "vocabulary": vocabulary,
        "engine": engine(),
    });
    if include.has_terms {
        answer["terms"] = Value::Object(embedded_term_groups());
    }
    if include.has_names {
        answer["names"] = json!(listing.names);
    }
    if let Some(folders) = &skipped {
        answer["skipped"] = json!(folder_names(folders));
    }
    if let Some(scan) = &scan {
        answer["tree"] = json!(tree(scan));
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

/// One skill of the tree. `role` is the role that the skill claims: a form that sends it as the
/// fact `role` finds the skill, and no other answer lists the roles that a library knows.
#[derive(Serialize)]
struct TreeSkill<'a> {
    skill: &'a str,
    layer: Layer,
    card: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    role: Option<&'a str>,
}

/// Each category in name order with each served skill that claims it, in name order: its name,
/// its layer, its card and the role it claims. A skill with no `metadata` has no category, so only
/// `names` lists it.
fn tree<'a>(scan: &'a Scan) -> BTreeMap<&'a str, Vec<TreeSkill<'a>>> {
    let mut tree: BTreeMap<&'a str, BTreeMap<&'a str, TreeSkill<'a>>> = BTreeMap::new();
    for entry in scan.served() {
        if let Some(metadata) = &entry.metadata {
            let card = TreeSkill {
                skill: &entry.name,
                layer: scan.layers.layer(&entry.name),
                card: &entry.card,
                role: metadata.claims.facts.role.as_deref(),
            };
            tree.entry(metadata.category.as_str())
                .or_default()
                .insert(entry.name.as_str(), card);
        }
    }
    tree.into_iter()
        .map(|(category, skills)| (category, skills.into_values().collect()))
        .collect()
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
