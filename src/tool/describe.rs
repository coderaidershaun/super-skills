//! The tool `describe`: the detail of named skills, read from the index of the served libraries,
//! so a caller can weigh candidates before it ingests them. It never answers the text of a skill.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::ToolError;
use crate::engine::library::{Libraries, ReadError};
use crate::engine::search::{
    Claims, FileEntry, FileRole, Index, IndexVersion, Kind, OpenWhen, Placement, Scope, SkillEntry,
};
use crate::engine::vocabulary::embedded_version;

/// The most bytes of one answer, so that no harness diverts it to a file.
const MAX_ANSWER_BYTES: usize = 10_000;

/// The arguments of a call, as they arrive.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct DescribeArguments {
    skills: Vec<String>,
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
    url: String,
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
    sha256: &'a str,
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
    sha256: &'a str,
}

/// The detail of each skill of `skills`, in the order asked, from one scan of the served libraries.
pub(super) fn describe(libraries: &Libraries, arguments: &Value) -> Result<Value, ToolError> {
    let arguments: DescribeArguments = serde_json::from_value(arguments.clone())
        .map_err(|error| ToolError::new("bad_arguments", error.to_string()))?;
    let index =
        Index::load(libraries).map_err(|error| ToolError::new(error.code(), error.to_string()))?;
    let version = IndexVersion::of(&index, Some(&embedded_version())).0;
    if arguments.skills.is_empty() {
        return Err(ToolError::new(
            "bad_arguments",
            "`skills` must name at least one skill",
        ));
    }
    let entries = served_entries(&index, &arguments.skills)?;

    let names: Vec<&str> = arguments.skills.iter().map(String::as_str).collect();
    let mut answer = Described {
        version,
        skills: Vec::new(),
        more: Vec::new(),
    };
    for (position, entry) in entries.into_iter().enumerate() {
        answer.skills.push(SkillDetail::of(libraries, entry)?);
        answer.more = names[position + 1..].to_vec();
        // The first skill stays even when it alone is over the limit, so every call goes on.
        if answer.skills.len() > 1 && answer_bytes(&answer) > MAX_ANSWER_BYTES {
            answer.skills.pop();
            answer.more = names[position..].to_vec();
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

/// The served entry of each name, in the order asked.
fn served_entries<'a>(
    index: &'a Index,
    names: &[String],
) -> Result<Vec<&'a SkillEntry>, ToolError> {
    let mut entries = Vec::with_capacity(names.len());
    let mut unknown = Vec::new();
    for name in names {
        let served = index
            .skills
            .iter()
            .find(|entry| entry.shadowed_by.is_none() && &entry.name == name);
        match served {
            Some(entry) => entries.push(entry),
            None => unknown.push(name.as_str()),
        }
    }
    if !unknown.is_empty() {
        return Err(ToolError::new(
            "not_found",
            format!(
                "no served library holds a skill named {}",
                unknown.join(", ")
            ),
        ));
    }
    Ok(entries)
}

impl<'a> SkillDetail<'a> {
    fn of(libraries: &Libraries, entry: &'a SkillEntry) -> Result<SkillDetail<'a>, ToolError> {
        let metadata = entry.metadata.as_ref();
        let category = metadata.map(|metadata| metadata.category.as_str());
        let url = match category {
            Some(category) => format!(
                "skill://{}/{category}/{}/SKILL.md",
                entry.library, entry.name
            ),
            None => format!("skill://{}/{}/SKILL.md", entry.library, entry.name),
        };
        let files = entry
            .files
            .iter()
            .map(|file| FileDetail::of(libraries, entry, file))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(SkillDetail {
            skill: &entry.name,
            library: &entry.library,
            url,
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
            sha256: &entry.sha256,
            words: entry.words,
            files,
        })
    }
}

impl<'a> FileDetail<'a> {
    /// The index holds no word count for a file other than `SKILL.md`, so the file is read to
    /// count its words as `wc -w` does.
    fn of(
        libraries: &Libraries,
        entry: &SkillEntry,
        file: &'a FileEntry,
    ) -> Result<FileDetail<'a>, ToolError> {
        let bytes = libraries
            .library(entry.library_priority)
            .read(&entry.name, &file.path)
            .map_err(|error| {
                let reason = match error {
                    ReadError::NotFound => "the file is not there".to_owned(),
                    ReadError::Unreadable(message) => message,
                };
                ToolError::new(
                    "unreadable",
                    format!("cannot read {}/{}: {reason}", entry.name, file.path),
                )
            })?;
        Ok(FileDetail {
            path: &file.path,
            role: file.role,
            language: file.language.as_deref(),
            when: file.when.as_deref(),
            words: String::from_utf8_lossy(&bytes).split_whitespace().count(),
            sha256: &file.sha256,
        })
    }
}
