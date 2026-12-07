//! What one search knows about each served skill and each of its files. The
//! loader fills it from the library folders; the lookups only read it.

use serde::Serialize;

use super::request::Facts;
use crate::library::{SKILL_FILE, library_version};

/// The skills of one or more library folders, for one search.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct Index {
    /// One entry for each skill folder of each library, shadowed copies too,
    /// in library order and then name order. A lookup names an entry by its
    /// position here.
    pub(crate) skills: Vec<SkillEntry>,
}

/// The `version` that `head` reports for the same folders: `sha256:` and 64
/// lower-case hex digits. Every answer carries it, and a cursor is bound to it.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[serde(transparent)]
pub(crate) struct IndexVersion(pub String);

/// One skill folder of one library.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct SkillEntry {
    pub(crate) name: String,
    /// The folder name of its library, or `super-skills` for the embedded one.
    pub(crate) library: String,
    /// 0 for the first `--library` folder, 1 for the next, and so on.
    pub(crate) library_priority: usize,
    /// The library of the earlier copy of the same name that hides this one.
    /// A shadowed entry takes part in lookups A and B only to be reported
    /// under `dropped`.
    pub(crate) shadowed_by: Option<String>,
    /// The header `description`, as one line.
    pub(crate) description: String,
    /// The header `when_to_use`, as one line.
    pub(crate) when_to_use: String,
    /// The `description` cut to at most 30 words: the one line a card shows.
    pub(crate) card: String,
    /// The SHA-256 of `SKILL.md`, in lower-case hex.
    pub(crate) sha256: String,
    /// The words of `SKILL.md` after its header, as `wc -w` counts them.
    pub(crate) words: usize,
    /// `None` when the header has no `metadata` map that a search can read.
    /// Such a skill is found by lookup C only.
    pub(crate) metadata: Option<SkillMetadata>,
    /// Every served file of the skill folder but `SKILL.md`, in path order.
    pub(crate) files: Vec<FileEntry>,
}

/// The `metadata` map of a skill header. Its `files` items are on each
/// [`FileEntry`].
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct SkillMetadata {
    pub(crate) kind: Kind,
    pub(crate) category: String,
    pub(crate) claims: Claims,
    /// `full` when the header leaves it out.
    pub(crate) placement: Placement,
    pub(crate) scope: Scope,
    pub(crate) not_when: Option<String>,
    pub(crate) intents: Vec<String>,
    pub(crate) open_when: Vec<OpenWhen>,
    pub(crate) requires: Vec<String>,
    pub(crate) replaces: Vec<String>,
    /// `None` when the header leaves it out.
    pub(crate) max_topics: Option<usize>,
}

/// What the author says a skill is for. Only these claims select a skill in
/// lookups A and B.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub(crate) struct Claims {
    /// Matched by lookup A. `latency_scale` is never claimed.
    pub(crate) facts: Facts,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub(crate) activity: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub(crate) touches: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub(crate) quality: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub(crate) artefact: Vec<String>,
}

/// The conditions of lookup B. An empty list means the key is not in the
/// scope.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub(crate) struct Scope {
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub(crate) writes_code: Vec<bool>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub(crate) languages: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub(crate) latency_scale: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Kind {
    Rule,
    Method,
    Tool,
    Reference,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
pub(crate) enum Placement {
    #[serde(rename = "full")]
    Full,
    #[serde(rename = "open-when")]
    OpenWhen,
}

/// One item of `open_when`: another skill, a file of this skill, or a file of
/// another skill, and the case in which to open it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub(crate) struct OpenWhen {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) skill: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) file: Option<String>,
    pub(crate) when: String,
}

/// One served file of a skill folder, other than `SKILL.md`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct FileEntry {
    /// The path inside the skill folder, with `/` between folders.
    pub(crate) path: String,
    pub(crate) sha256: String,
    /// `None` when `metadata.files` does not list the file.
    pub(crate) role: Option<FileRole>,
    pub(crate) language: Option<String>,
    /// The router case of a topic file.
    pub(crate) when: Option<String>,
    pub(crate) intents: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum FileRole {
    Topic,
    Language,
    Code,
}

impl Index {
    /// The entry at `position` that no earlier library hides and no served
    /// skill replaces: one a search may return as an item.
    #[must_use]
    pub(crate) fn is_served(&self, position: usize) -> bool {
        self.skills[position].shadowed_by.is_none() && self.replaced_by(position).is_none()
    }

    /// The served entry whose `replaces` names the entry at `position`.
    #[must_use]
    pub(super) fn replaced_by(&self, position: usize) -> Option<&SkillEntry> {
        let name = &self.skills[position].name;
        self.skills.iter().find(|replacer| {
            replacer.shadowed_by.is_none()
                && replacer
                    .metadata
                    .as_ref()
                    .is_some_and(|metadata| metadata.replaces.contains(name))
        })
    }
}

impl IndexVersion {
    /// The version that `head` reports, built from the files the index read:
    /// `SKILL.md` and every other file of each served entry, then
    /// `vocabulary`, the version of the vocabulary that the caller holds.
    #[must_use]
    pub(crate) fn of(index: &Index, vocabulary: Option<&str>) -> IndexVersion {
        let mut files = Vec::new();
        for entry in index
            .skills
            .iter()
            .filter(|entry| entry.shadowed_by.is_none())
        {
            let name = &entry.name;
            files.push((format!("{name}/{SKILL_FILE}"), entry.sha256.clone()));
            for file in &entry.files {
                files.push((format!("{name}/{}", file.path), file.sha256.clone()));
            }
        }
        IndexVersion(library_version(files, vocabulary))
    }
}

impl SkillEntry {
    /// An entry with a name and a library and nothing else, for a test to fill by field.
    #[cfg(test)]
    pub(super) fn new(name: &str, library: &str) -> SkillEntry {
        SkillEntry {
            name: name.to_owned(),
            library: library.to_owned(),
            ..SkillEntry::default()
        }
    }

    /// The `url` of the skill, with the category of its `metadata` when it has one.
    #[must_use]
    pub(crate) fn url(&self) -> String {
        let category = self
            .metadata
            .as_ref()
            .map(|metadata| metadata.category.as_str());
        skill_url(&self.library, category, &self.name)
    }
}

/// `skill://<library>/<category>/<skill>/SKILL.md`, or with no category
/// segment for a skill with none. It is a label of the hierarchy that no tool
/// takes as input.
pub(super) fn skill_url(library: &str, category: Option<&str>, skill: &str) -> String {
    let category = category.map_or_else(String::new, |category| format!("{category}/"));
    format!("skill://{library}/{category}{skill}/{SKILL_FILE}")
}

impl SkillMetadata {
    /// A map with a kind and a category and nothing else, to fill by field.
    #[must_use]
    pub(crate) fn new(kind: Kind, category: &str) -> SkillMetadata {
        SkillMetadata {
            kind,
            category: category.to_owned(),
            claims: Claims::default(),
            placement: Placement::Full,
            scope: Scope::default(),
            not_when: None,
            intents: Vec::new(),
            open_when: Vec::new(),
            requires: Vec::new(),
            replaces: Vec::new(),
            max_topics: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn index() -> Index {
        let mut new = SkillEntry::new("diagrams", "main");
        let mut metadata = SkillMetadata::new(Kind::Tool, "diagrams");
        metadata.replaces = vec!["old-diagrams".to_owned()];
        new.metadata = Some(metadata);
        let mut hidden = SkillEntry::new("rules", "other");
        hidden.shadowed_by = Some("main".to_owned());
        Index {
            skills: vec![
                new,
                SkillEntry::new("old-diagrams", "main"),
                SkillEntry::new("rules", "main"),
                hidden,
            ],
        }
    }

    #[test]
    fn a_replaced_or_shadowed_entry_is_not_served() {
        let index = index();

        let served: Vec<bool> = (0..4).map(|position| index.is_served(position)).collect();

        assert_eq!(served, [true, false, true, false]);
        assert_eq!(
            index.replaced_by(1).map(|entry| entry.name.as_str()),
            Some("diagrams")
        );
        assert!(index.replaced_by(2).is_none());
    }

    #[test]
    fn a_shadowed_copy_replaces_nothing() {
        let mut index = index();
        index.skills[0].shadowed_by = Some("first".to_owned());

        assert!(index.replaced_by(1).is_none());
        assert!(index.is_served(1));
    }
}
