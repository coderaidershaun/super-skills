//! Provides the rules about what a skill's text points to (B3, B4, B6) and the skills a check knows with their links,
//! to support the check of skills so that a link, a span and a skill name in the text each lead somewhere declared.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Component, Path, PathBuf};

use crate::library::SKILL_FILE;

/// The skills a check knows, as a person reads them in a message.
pub(super) const KNOWN_SKILLS_TEXT: &str = "beside this one or in the embedded library";

/// The skills that a skill's text may name.
#[derive(Debug, Clone, Default)]
pub(super) struct KnownSkills {
    /// Each Markdown file of each skill, as text names it: `<skill>/<file>`,
    /// such as `code-tdd/mocking.md`. A skill is known when its
    /// `SKILL.md` is here (rule B4).
    paths: BTreeSet<PathBuf>,
    /// Each file of each skill, Markdown or not, written the same way. An
    /// `open_when` item of a skill header may name any of them.
    files: BTreeSet<PathBuf>,
    /// The skills that each known skill's header links to (rule M15).
    links: BTreeMap<String, BTreeSet<String>>,
}

impl KnownSkills {
    /// Adds `file`, a file of a skill written as `<skill>/<file>`.
    pub(super) fn insert(&mut self, file: PathBuf) {
        if file.extension().is_some_and(|extension| extension == "md") {
            self.paths.insert(file.clone());
        }
        self.files.insert(file);
    }

    pub(super) fn has_skill(&self, name: &str) -> bool {
        self.paths.contains(&Path::new(name).join(SKILL_FILE))
    }

    /// True when `file` is a file of the skill `name`.
    pub(super) fn has_file(&self, name: &str, file: &str) -> bool {
        self.files.contains(&Path::new(name).join(file))
    }

    /// Sets the skills that the header of `name` links to; a later call for the same name, such
    /// as a checked skill that hides an embedded one, wins.
    pub(super) fn set_links(&mut self, name: &str, links: BTreeSet<String>) {
        self.links.insert(name.to_owned(), links);
    }

    /// The skills that the header of `name` links to, other than itself; none for a skill the
    /// check does not know.
    pub(super) fn links_of(&self, name: &str) -> Vec<&str> {
        let links = self.links.get(name).into_iter().flatten();
        links
            .map(String::as_str)
            .filter(|link| *link != name)
            .collect()
    }
}

/// A message for each Markdown link in `text` to a `.md` file that is not one
/// of `own_files`. `file` is the path of the file that holds the links, and
/// `own_files` the skill's Markdown files, both written as `<skill>/<file>`.
pub(super) fn broken_links(file: &Path, text: &str, own_files: &BTreeSet<PathBuf>) -> Vec<String> {
    let mut messages = Vec::new();
    for (at, _) in text.match_indices("](") {
        let rest = &text[at + 2..];
        let Some(link) = rest.find(')').map(|end| &rest[..end]) else {
            continue;
        };
        let target_file = link.split('#').next().unwrap_or_default();
        if !target_file.ends_with(".md") || target_file.contains("://") {
            continue;
        }
        let resolved = resolve(file, target_file);
        if !resolved.is_some_and(|target| own_files.contains(&target)) {
            messages.push(format!(
                "link `{link}` does not point to a file of this skill; \
                 name a file of another skill as `<skill>/<file>.md`"
            ));
        }
    }
    messages
}

/// The path of `target`, written relative to the folder of `from`. `None`
/// when it climbs above the top of `from`.
fn resolve(from: &Path, target: &str) -> Option<PathBuf> {
    let mut resolved = from.parent()?.to_path_buf();
    for component in Path::new(target).components() {
        match component {
            Component::Normal(part) => resolved.push(part),
            Component::ParentDir => {
                if !resolved.pop() {
                    return None;
                }
            }
            Component::CurDir => {}
            Component::RootDir | Component::Prefix(_) => return None,
        }
    }
    Some(resolved)
}

/// A message for each code span of `text` that names a file of a known skill
/// that is not there, in the order they appear.
pub(super) fn unknown_skill_paths(text: &str, known: &KnownSkills) -> Vec<String> {
    code_spans(text)
        .filter_map(|span| span_problem(span, known))
        .collect()
}

/// A message for each known skill other than `own` that a code span of `text` names, as
/// `<skill>` or `<skill>/<file>`, and that `linked` leaves out; each name once, in the order
/// the names first appear.
pub(super) fn undeclared_skill_names(
    text: &str,
    own: &str,
    linked: &BTreeSet<String>,
    known: &KnownSkills,
) -> Vec<String> {
    let mut named: Vec<&str> = Vec::new();
    for span in code_spans(text) {
        let name = span.split_once('/').map_or(span, |(first, _)| first);
        let is_other_skill = name != own && is_name(name) && known.has_skill(name);
        if is_other_skill && !linked.contains(name) && !named.contains(&name) {
            named.push(name);
        }
    }
    named
        .into_iter()
        .map(|name| {
            format!(
                "the text names the skill `{name}`, which the header does not link; add it to \
                 `requires` or `open_when`, or write what the reader needs instead of the name"
            )
        })
        .collect()
}

/// True for text that has the form of a skill name: lowercase letters, digits and `-`.
fn is_name(text: &str) -> bool {
    !text.is_empty()
        && text
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
}

/// The text of each code span on one line, such as `code-tdd/mocking.md`
/// for `` `code-tdd/mocking.md` ``. A fence of three backticks makes no
/// span, because the span between its first two backticks is empty.
fn code_spans(text: &str) -> impl Iterator<Item = &str> {
    text.lines().flat_map(|line| {
        let parts: Vec<&str> = line.split('`').collect();
        let closed = parts.len().saturating_sub(1) / 2 * 2;
        parts
            .into_iter()
            .take(closed + 1)
            .skip(1)
            .step_by(2)
            .filter(|span| !span.is_empty())
    })
}

/// What is wrong with the skill file that `span` names, if it names a file of
/// a known skill. A span whose first folder is no known skill is a path the
/// check cannot judge, such as a file of the project a skill works on. A span
/// with a placeholder such as `<skill>` is a template, which names no file, so
/// its characters never fit.
fn span_problem(span: &str, known: &KnownSkills) -> Option<String> {
    let (name, file) = skill_file_name(span)?;
    if !known.has_skill(name) {
        return None;
    }
    // A `..` stays in the joined path and matches no known file, because a
    // file that climbs out of its skill is no file of that skill.
    let is_there = known.paths.contains(&Path::new(name).join(file));
    (!is_there).then(|| format!("{span} is not a file of the skill `{name}`"))
}

/// The skill and the file of `span` when it has the form `<skill>/<file>.md`:
/// a skill name, then a path of letters, digits and `._/-` that ends in `.md`.
fn skill_file_name(span: &str) -> Option<(&str, &str)> {
    let (name, file) = span.split_once('/')?;
    let is_file = file.ends_with(".md")
        && file
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"-_./".contains(&byte));
    (is_name(name) && is_file).then_some((name, file))
}
