//! Provides the rules for what the map points to (M8 to M11, M15): the files of the skill folder, and the skills and files
//! that `open_when`, `requires` and `replaces` name, to support a reader sent to a skill so that it is there and is an atom.

use std::collections::BTreeSet;
use std::path::{Component, Path, PathBuf};

use yaml_rust2::Yaml;
use yaml_rust2::yaml::Hash;

use super::fields::{FILE_INTENT_COUNT, intents_problem};
use super::{SkillFolder, get, shown, text_list};
use crate::check::finding::Rule;
use crate::check::references::KNOWN_SKILLS_TEXT;
use crate::library::{Metadata, SKILL_FILE};
use crate::vocabulary::Vocabulary;

const ROLES: [&str; 3] = ["topic", "language", "code"];

/// The most skills that one header links to (rule M15).
const MAX_LINKS: usize = 3;

/// The roles of a file that holds the text of one language.
const LANGUAGE_ROLES: [&str; 2] = ["language", "code"];

pub(super) fn findings(map: &Metadata, skill: &SkillFolder) -> Vec<(Rule, String)> {
    let mut findings = Vec::new();
    let (listed, problems) = match map.get("files") {
        None => (Some(BTreeSet::new()), Vec::new()),
        Some(files) => listed_files(files),
    };
    findings.extend(problems.into_iter().map(|message| (Rule::M8, message)));
    if let Some(listed) = listed {
        let messages = unlisted_or_missing(&listed, skill);
        findings.extend(messages.into_iter().map(|message| (Rule::M9, message)));
    }
    if let Some(open_when) = map.get("open_when") {
        let messages = open_when_problems(open_when, skill);
        findings.extend(messages.into_iter().map(|message| (Rule::M10, message)));
    }
    for key in ["requires", "replaces"] {
        if let Some(names) = map.get(key) {
            let messages = skill_names_problems(key, names, skill);
            findings.extend(messages.into_iter().map(|message| (Rule::M11, message)));
        }
    }
    let messages = layer_problems(map, skill);
    findings.extend(messages.into_iter().map(|message| (Rule::M15, message)));
    findings
}

/// What breaks the layers: more than [`MAX_LINKS`] linked skills, and each linked skill that
/// links to a skill of its own, so is no atom. A skill the check does not know is left to M10
/// and M11.
fn layer_problems(map: &Metadata, skill: &SkillFolder) -> Vec<String> {
    let mut linked = map.linked_skills();
    linked.remove(skill.name);
    let mut problems = Vec::new();
    if linked.len() > MAX_LINKS {
        let names: Vec<&str> = linked.iter().map(String::as_str).collect();
        problems.push(format!(
            "the header links to {} skills ({}), more than {MAX_LINKS}; keep the {MAX_LINKS} a \
             reader needs most, and write the rest into this skill",
            linked.len(),
            names.join(", ")
        ));
    }
    for name in &linked {
        let links = skill.known.links_of(name);
        if !links.is_empty() {
            problems.push(format!(
                "links to `{name}`, which links to {}; a linked skill must be an atom, which \
                 links to no skill",
                links.join(", ")
            ));
        }
    }
    problems
}

/// The paths that `files` lists, and what is wrong with its items. The paths
/// are `None` when `files` is not a list, so that no file is called unlisted
/// for that.
fn listed_files(files: &Yaml) -> (Option<BTreeSet<PathBuf>>, Vec<String>) {
    let Some(items) = files.as_vec() else {
        return (None, vec![format!("files is {}, not a list", shown(files))]);
    };
    let mut listed = BTreeSet::new();
    let mut problems = Vec::new();
    for (index, item) in items.iter().enumerate() {
        let Some(item) = item.as_hash() else {
            problems.push(format!(
                "files item {} is {}, not a map; write it as {{ path: <file>, role: topic }}",
                index + 1,
                shown(item)
            ));
            continue;
        };
        let Some(path) = get(item, "path").and_then(Yaml::as_str) else {
            problems.push(format!("files item {} has no `path`", index + 1));
            continue;
        };
        if path == SKILL_FILE {
            problems.push(
                "files lists SKILL.md, which is the entry file of the skill and is never listed"
                    .to_owned(),
            );
            continue;
        }
        listed.insert(PathBuf::from(path));
        let messages = file_item_problems(item);
        problems.extend(
            messages
                .into_iter()
                .map(|problem| format!("files item `{path}` {problem}")),
        );
    }
    (Some(listed), problems)
}

/// What is wrong with the fields of one `files` item, other than its path.
fn file_item_problems(item: &Hash) -> Vec<String> {
    let mut problems = Vec::new();
    match get(item, "role") {
        None => problems.push(format!("has no `role`; give {}", ROLES.join(", "))),
        Some(role) => {
            let role_text = role.as_str().filter(|role| ROLES.contains(role));
            match role_text {
                None => problems.push(format!(
                    "has role {}, which is not one of {}",
                    shown(role),
                    ROLES.join(", ")
                )),
                Some(role) if LANGUAGE_ROLES.contains(&role) => {
                    problems.extend(language_problem(item, role));
                }
                Some(_) => {}
            }
        }
    }
    if let Some(when) = get(item, "when").filter(|when| when.as_str().is_none()) {
        problems.push(format!("has a `when` that is {}, not text", shown(when)));
    }
    if let Some(intents) = get(item, "intents") {
        problems.extend(intents_problem("intents", intents, &FILE_INTENT_COUNT));
    }
    problems
}

fn language_problem(item: &Hash, role: &str) -> Option<String> {
    let Some(language) = get(item, "language") else {
        return Some(format!("is a {role} file with no `language`"));
    };
    let languages = Vocabulary::embedded()
        .fact("languages")
        .expect("the vocabulary names the fact `languages`, whose values a language file takes");
    if let Some(problem) = languages.value_problem(language, &shown(language)) {
        return Some(format!("names the language {problem}"));
    }
    let path = get(item, "path").and_then(Yaml::as_str).unwrap_or_default();
    let declared = language.as_str().unwrap_or_default();
    let known = Vocabulary::embedded()
        .allowed_values("languages")
        .unwrap_or_default();
    named_language(path, known.into_iter())
        .filter(|named| *named != declared)
        .map(|named| {
            format!(
                "is named for the language {named} but declares {declared}; a search gives it \
                 only to {declared} tasks"
            )
        })
}

/// The language that the path of a language file names, if any: `<lang>.md`, a file under the
/// folder `<lang>/`, or `<topic>-<lang>.md`.
fn named_language<'a>(path: &str, languages: impl Iterator<Item = &'a str>) -> Option<&'a str> {
    let mut languages = languages;
    languages.find(|language| {
        path == format!("{language}.md")
            || path.starts_with(&format!("{language}/"))
            || path.ends_with(&format!("-{language}.md"))
    })
}

/// A message for each file of the folder that `listed` leaves out, and for
/// each listed file that is not in the folder. A file whose name starts with
/// `.`, such as `.DS_Store`, is never part of a skill.
fn unlisted_or_missing(listed: &BTreeSet<PathBuf>, skill: &SkillFolder) -> Vec<String> {
    let in_folder: BTreeSet<&PathBuf> = skill
        .files
        .iter()
        .filter(|file| file.as_path() != Path::new(SKILL_FILE) && !is_hidden(file))
        .collect();
    let unlisted = in_folder
        .iter()
        .filter(|file| !listed.contains(**file))
        .map(|file| {
            format!(
                "`{}` is in the skill folder, but files does not list it",
                file.display()
            )
        });
    let missing = listed
        .iter()
        .filter(|file| !in_folder.contains(file))
        .map(|file| {
            format!(
                "files lists `{}`, which is not in the skill folder",
                file.display()
            )
        });
    unlisted.chain(missing).collect()
}

fn is_hidden(file: &Path) -> bool {
    file.components().any(|component| {
        matches!(component, Component::Normal(name) if name.as_encoded_bytes().starts_with(b"."))
    })
}

fn open_when_problems(open_when: &Yaml, skill: &SkillFolder) -> Vec<String> {
    let Some(items) = open_when.as_vec() else {
        return vec![format!("open_when is {}, not a list", shown(open_when))];
    };
    let mut problems = Vec::new();
    for (index, item) in items.iter().enumerate() {
        let number = index + 1;
        let Some(item) = item.as_hash() else {
            problems.push(format!(
                "open_when item {number} is {}, not a map; write it as {{ skill: <skill>, when: <case> }}",
                shown(item)
            ));
            continue;
        };
        let has_when = get(item, "when")
            .and_then(Yaml::as_str)
            .is_some_and(|when| !when.trim().is_empty());
        if !has_when {
            problems.push(format!(
                "open_when item {number} has no `when` text that says the case"
            ));
        }
        let target = (get(item, "skill"), get(item, "file"));
        problems.extend(target_problem(number, target, skill));
    }
    problems
}

/// What is wrong with the target of one `open_when` item: another skill, a
/// file of this skill, or a file of another skill.
fn target_problem(
    number: usize,
    (skill_name, file): (Option<&Yaml>, Option<&Yaml>),
    skill: &SkillFolder,
) -> Option<String> {
    let as_text = |value, key| {
        optional_text(value).map_err(|value| {
            format!("open_when item {number} has a `{key}` that is {value}, not text")
        })
    };
    let (skill_name, file) = match (as_text(skill_name, "skill"), as_text(file, "file")) {
        (Ok(skill_name), Ok(file)) => (skill_name, file),
        (Err(problem), _) | (_, Err(problem)) => return Some(problem),
    };
    match (skill_name, file) {
        (None, None) => Some(format!(
            "open_when item {number} names no `skill` and no `file`"
        )),
        (Some(name), _) if !skill.known.has_skill(name) => Some(no_skill("open_when", name)),
        (Some(name), Some(file)) => (!skill.known.has_file(name, file)).then(|| {
            format!("open_when names `{name}/{file}`, which is not a file of the skill `{name}`")
        }),
        (Some(_), None) => None,
        (None, Some(file)) => (!skill.files.contains(&PathBuf::from(file)))
            .then(|| format!("open_when names `{file}`, which is not a file of this skill")),
    }
}

/// The text of an optional field, or the field shown for a message when it
/// is not text.
fn optional_text(value: Option<&Yaml>) -> Result<Option<&str>, String> {
    match value {
        None => Ok(None),
        Some(value) => value.as_str().map(Some).ok_or_else(|| shown(value)),
    }
}

fn skill_names_problems(key: &str, names: &Yaml, skill: &SkillFolder) -> Vec<String> {
    let Some(names) = text_list(names) else {
        return vec![format!("{key} is not a list of skill names")];
    };
    names
        .into_iter()
        .filter(|name| !skill.known.has_skill(name))
        .map(|name| no_skill(key, name))
        .collect()
}

fn no_skill(key: &str, name: &str) -> String {
    format!("{key} names `{name}`, which is no skill {KNOWN_SKILLS_TEXT}")
}
