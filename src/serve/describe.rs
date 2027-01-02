//! Provides the tool `describe`, the detail, layer and links of named skills from the index of the served libraries,
//! to support a caller that weighs candidates so that it can choose before it ingests them; it never answers a skill's text.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::served::{Scan, Served};
use super::{MAX_ANSWER_BYTES, ToolError};
use crate::library::{ReadError, SKILL_FILE};
use crate::search::{
    Claims, FileEntry, FileRole, Kind, Layer, OpenWhen, Placement, Scope, SkillEntry,
};

/// The arguments of a call, as they arrive.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct DescribeArguments {
    skills: Vec<String>,
    /// Add the sha256 of each skill and file; left out by default.
    #[serde(default)]
    keep_hashes: bool,
}

/// The answer: the library version the detail belongs to, the detail of each skill reached, and
/// the names asked for that the size limit left for the next call.
#[derive(Debug, Serialize)]
struct Described<'a> {
    version: String,
    skills: Vec<SkillDetail<'a>>,
    more: Vec<&'a str>,
}

#[derive(Debug, Serialize)]
struct SkillDetail<'a> {
    skill: &'a str,
    library: &'a str,
    /// `<skill>/SKILL.md`, under the `dir` that `ingest` answers.
    path: String,
    description: &'a str,
    when_to_use: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    kind: Option<Kind>,
    #[serde(skip_serializing_if = "Option::is_none")]
    category: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    claims: Option<&'a Claims>,
    #[serde(skip_serializing_if = "Option::is_none")]
    scope: Option<&'a Scope>,
    #[serde(skip_serializing_if = "Option::is_none")]
    not_when: Option<&'a str>,
    #[serde(skip_serializing_if = "<[String]>::is_empty")]
    intents: &'a [String],
    #[serde(skip_serializing_if = "Option::is_none")]
    placement: Option<Placement>,
    #[serde(skip_serializing_if = "Option::is_none")]
    relations: Option<Relations<'a>>,
    layer: Layer,
    links: &'a [String],
    #[serde(skip_serializing_if = "Option::is_none")]
    sha256: Option<&'a str>,
    words: usize,
    files: Vec<FileDetail<'a>>,
}

#[derive(Debug, Serialize)]
struct Relations<'a> {
    #[serde(skip_serializing_if = "<[String]>::is_empty")]
    requires: &'a [String],
    #[serde(skip_serializing_if = "<[String]>::is_empty")]
    replaces: &'a [String],
    #[serde(skip_serializing_if = "<[OpenWhen]>::is_empty")]
    open_when: &'a [OpenWhen],
}

#[derive(Debug, Serialize)]
struct FileDetail<'a> {
    path: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    role: Option<FileRole>,
    #[serde(skip_serializing_if = "Option::is_none")]
    language: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    when: Option<&'a str>,
    words: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    sha256: Option<&'a str>,
}

/// The detail of each skill of `skills`, in the order asked, from one scan of the served libraries.
pub(super) fn describe(served: &Served, arguments: &Value) -> Result<Value, ToolError> {
    let arguments: DescribeArguments = serde_json::from_value(arguments.clone())
        .map_err(|error| ToolError::new("bad_arguments", error.to_string()))?;
    let scan = served.scan()?;
    let version = scan.version.0.clone();
    if arguments.skills.is_empty() {
        return Err(ToolError::new(
            "bad_arguments",
            "`skills` must name at least one skill",
        ));
    }
    let entries = scan.entries(&arguments.skills)?;

    let names: Vec<&str> = arguments.skills.iter().map(String::as_str).collect();
    let mut answer = Described {
        version,
        skills: Vec::new(),
        more: Vec::new(),
    };
    for (position, entry) in entries.into_iter().enumerate() {
        answer
            .skills
            .push(SkillDetail::of(&scan, entry, arguments.keep_hashes)?);
        answer.more = names[position + 1..].to_vec();
        if answer_bytes(&answer) > MAX_ANSWER_BYTES {
            // One large skill can be requested alone. A long list of pending names
            // must never push the first page past the limit.
            if position > 0 {
                answer.skills.pop();
                answer.more = names[position..].to_vec();
            } else if !answer.more.is_empty() {
                return Err(ToolError::new(
                    "bad_arguments",
                    format!(
                        "the first skill and remaining names exceed {MAX_ANSWER_BYTES} bytes, so request fewer skills or the first one alone"
                    ),
                ));
            }
            break;
        }
    }
    Ok(serde_json::to_value(&answer).expect("an answer of strings and numbers is JSON"))
}

fn answer_bytes(answer: &Described) -> usize {
    serde_json::to_string(answer)
        .expect("an answer of strings and numbers is JSON")
        .len()
}

impl<'a> SkillDetail<'a> {
    fn of(
        scan: &'a Scan,
        entry: &'a SkillEntry,
        keep_hashes: bool,
    ) -> Result<SkillDetail<'a>, ToolError> {
        let metadata = entry.metadata.as_ref();
        let category = metadata.map(|metadata| metadata.category.as_str());
        let files = entry
            .files
            .iter()
            .map(|file| FileDetail::of(scan, entry, file, keep_hashes))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(SkillDetail {
            skill: &entry.name,
            library: &entry.library,
            path: format!("{}/{SKILL_FILE}", entry.name),
            description: &entry.description,
            when_to_use: &entry.when_to_use,
            kind: metadata.map(|metadata| metadata.kind),
            category,
            claims: metadata.map(|metadata| &metadata.claims),
            scope: metadata.map(|metadata| &metadata.scope),
            not_when: metadata.and_then(|metadata| metadata.not_when.as_deref()),
            intents: metadata.map_or(&[], |metadata| metadata.intents.as_slice()),
            placement: metadata.map(|metadata| metadata.placement),
            relations: metadata.map(|metadata| Relations {
                requires: &metadata.requires,
                replaces: &metadata.replaces,
                open_when: &metadata.open_when,
            }),
            layer: scan.layers.layer(&entry.name),
            links: scan.layers.links(&entry.name),
            sha256: keep_hashes.then_some(entry.sha256.as_str()),
            words: entry.words,
            files,
        })
    }
}

impl<'a> FileDetail<'a> {
    /// The index holds no word count for a file other than `SKILL.md`, so the file is read to
    /// count its words as `wc -w` does.
    fn of(
        scan: &Scan,
        entry: &SkillEntry,
        file: &'a FileEntry,
        keep_hashes: bool,
    ) -> Result<FileDetail<'a>, ToolError> {
        let bytes = scan.read(entry, &file.path).map_err(|error| {
            let message = match error {
                ReadError::NotFound => format!(
                    "cannot read {}/{}: the file is not there",
                    entry.name, file.path
                ),
                // The message already names the file.
                ReadError::Unreadable(message) => message,
            };
            ToolError::new("unreadable", message)
        })?;
        Ok(FileDetail {
            path: &file.path,
            role: file.role,
            language: file.language.as_deref(),
            when: file.when.as_deref(),
            words: String::from_utf8_lossy(&bytes).split_whitespace().count(),
            sha256: keep_hashes.then_some(file.sha256.as_str()),
        })
    }
}
