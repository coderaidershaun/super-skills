//! Provides the rules a skill must pass, run over the text of its files and the paths of the rest,
//! to support the check of skills so that no rule reads the disk.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use super::finding::{Finding, Rule};
use super::metadata::{self, SkillFolder};
use super::references::{KnownSkills, broken_links, undeclared_skill_names, unknown_skill_paths};
use crate::library::{Header, HeaderError, Parts, SKILL_FILE};

const MAX_NAME_LENGTH: usize = 64;

const MAX_SKILL_LINES: usize = 500;

const MAX_BODY_WORDS: usize = 1500;

const MAX_HEADER_WORDS: usize = 60;

/// The "use when" phrases that belong in `when_to_use`, not in `description`.
const USE_WHEN_PHRASES: [&str; 5] = [
    "Use when",
    "Use this skill when",
    "Use it when",
    "Use it also when",
    "Use whenever",
];

/// The keys a header may hold: the four that a skill library reads, and the other keys of the
/// Agent Skills format. A harness drops a key it does not know and says nothing, so a misspelt
/// key, or a key of one harness, is lost to every other.
const KNOWN_KEYS: [&str; 7] = [
    "name",
    "description",
    "when_to_use",
    "metadata",
    "license",
    "compatibility",
    "allowed-tools",
];

/// One file of a skill: `SKILL.md` or any other Markdown file in the skill
/// folder or below it.
#[derive(Debug, Clone)]
pub(super) struct SkillFile {
    /// The path relative to the skill folder, such as `SKILL.md`.
    pub(super) path: PathBuf,
    pub(super) text: String,
}

/// One skill to check.
#[derive(Debug, Clone)]
pub(super) struct Skill {
    /// The name of the skill folder.
    pub(super) folder: String,
    /// `SKILL.md` and the skill's other Markdown files.
    pub(super) files: Vec<SkillFile>,
    /// Every other file of the skill folder or below it, relative to it.
    /// Rules M9, M10 and M14 use only their paths.
    pub(super) other_files: Vec<PathBuf>,
}

impl Skill {
    /// The library skips dotfiles and everything inside a hidden folder.
    pub(super) fn visible_paths(&self) -> impl Iterator<Item = &PathBuf> {
        self.files
            .iter()
            .map(|file| &file.path)
            .chain(&self.other_files)
            .filter(|path| {
                !path
                    .iter()
                    .any(|part| part.as_encoded_bytes().starts_with(b"."))
            })
    }
}

/// Checks one skill against every rule and gives the findings in rule order,
/// then in the order they appear. When the header cannot be read (H1, H2),
/// the other header rules are not run. A skill with no `SKILL.md` in its
/// files breaks H1.
#[must_use]
pub(super) fn check_skill(skill: &Skill, known: &KnownSkills) -> Vec<Finding> {
    let skill_md = Path::new(SKILL_FILE);
    let mut findings = Vec::new();
    let mut finding = |file: &Path, rule: Rule, message: String| {
        findings.push(Finding {
            file: file.to_path_buf(),
            rule,
            message,
        });
    };

    match skill.files.iter().find(|file| file.path == skill_md) {
        Some(file) => {
            for (rule, message) in skill_md_findings(&skill.folder, &file.text) {
                finding(skill_md, rule, message);
            }
            for (rule, message) in metadata_findings(skill, &file.text, known) {
                finding(skill_md, rule, message);
            }
        }
        None => finding(skill_md, Rule::H1, "SKILL.md is missing".to_owned()),
    }
    let linked = skill
        .files
        .iter()
        .find(|file| file.path == skill_md)
        .and_then(|file| Header::of_skill_file(&file.text))
        .and_then(|header| header.metadata().map(|metadata| metadata.linked_skills()))
        .unwrap_or_default();
    let own_files: BTreeSet<PathBuf> = skill
        .files
        .iter()
        .map(|file| Path::new(&skill.folder).join(&file.path))
        .collect();
    for file in &skill.files {
        let in_skills_folder = Path::new(&skill.folder).join(&file.path);
        for message in broken_links(&in_skills_folder, &file.text, &own_files) {
            finding(&file.path, Rule::B3, message);
        }
        for message in unknown_skill_paths(&file.text, known) {
            finding(&file.path, Rule::B4, message);
        }
        let text = body_text(&file.path, &file.text);
        for message in undeclared_skill_names(text, &skill.folder, &linked, known) {
            finding(&file.path, Rule::B6, message);
        }
    }

    findings.sort_by_key(|finding| finding.rule);
    findings
}

/// The text of `file` that a reader acts on: for `SKILL.md`, the text after the header, whose
/// `open_when` items name skills on purpose.
fn body_text<'a>(file: &Path, text: &'a str) -> &'a str {
    if file != Path::new(SKILL_FILE) {
        return text;
    }
    let after_open = text.strip_prefix("---\n").unwrap_or(text);
    after_open
        .split_once("\n---\n")
        .map_or(text, |(_, body)| body)
}

/// The findings of rules M1 to M13 and M15, which read the `metadata` map of the
/// header of `skill_md`. None when the header cannot be read, which H1 or H2
/// reports.
fn metadata_findings(skill: &Skill, skill_md: &str, known: &KnownSkills) -> Vec<(Rule, String)> {
    let Some(header) = Header::of_skill_file(skill_md) else {
        return Vec::new();
    };
    let folder = SkillFolder {
        name: &skill.folder,
        files: skill.visible_paths().cloned().collect(),
        known,
    };
    metadata::findings(&header, &folder)
}

/// The findings of every rule that reads `SKILL.md` alone: H1 to H6, H8, H9,
/// B1, B2 and B5.
fn skill_md_findings(folder: &str, text: &str) -> Vec<(Rule, String)> {
    let mut findings = Vec::new();
    let body = match Parts::split(text) {
        None => {
            findings.push((
                Rule::H1,
                "line 1 must be `---`, and a later line `---` must close the header".to_owned(),
            ));
            text.to_owned()
        }
        Some(parts) => {
            match Header::parse(&parts.header) {
                Ok(header) => findings.extend(header_findings(folder, &header)),
                Err(HeaderError::Yaml(error)) => {
                    findings.push((Rule::H2, format!("the header is not valid YAML: {error}")));
                }
                Err(HeaderError::NotMapping) => {
                    findings.push((Rule::H2, "the header is not a YAML mapping".to_owned()));
                }
            }
            parts.body
        }
    };

    if body.trim().is_empty() {
        findings.push((Rule::B1, "there is no text after the header".to_owned()));
    }
    let lines = text.lines().count();
    if lines > MAX_SKILL_LINES {
        findings.push((
            Rule::B2,
            format!("{lines} lines, more than {MAX_SKILL_LINES}; move long material into a reference file"),
        ));
    }
    let words = word_count(&body);
    if words > MAX_BODY_WORDS {
        findings.push((
            Rule::B5,
            format!("{words} words after the header, more than {MAX_BODY_WORDS}; move the text for one step or one case into a sibling file, and say in SKILL.md when to read it"),
        ));
    }
    findings
}

fn header_findings(folder: &str, header: &Header) -> Vec<(Rule, String)> {
    let mut findings = Vec::new();
    findings.extend(name_problem(folder, header).map(|message| (Rule::H3, message)));
    findings.extend(description_problem(header).map(|message| (Rule::H4, message)));
    findings.extend(when_to_use_problem(header).map(|message| (Rule::H5, message)));
    let keys = header.keys();
    for key in keys
        .iter()
        .filter(|key| ["description", "when_to_use"].contains(&key.as_str()))
    {
        findings.extend(shortened_by_yaml(header, key).map(|message| (Rule::H6, message)));
    }
    findings.extend(header_too_wordy(header).map(|message| (Rule::H9, message)));
    for key in keys {
        if !KNOWN_KEYS.contains(&key.as_str()) {
            let message = format!(
                "`{key}` is not a header key; a header holds only {}",
                known_keys_text()
            );
            findings.push((Rule::H8, message));
        }
    }
    findings
}

/// [`KNOWN_KEYS`] as a person reads them in a message: `a, b and c`.
fn known_keys_text() -> String {
    let (last, others) = KNOWN_KEYS
        .split_last()
        .expect("a header may hold at least one key");
    format!("{} and {last}", others.join(", "))
}

fn name_problem(folder: &str, header: &Header) -> Option<String> {
    let Some(name) = header.value("name") else {
        return Some("name is missing".to_owned());
    };
    let Some(name) = name.as_str() else {
        return Some("name is not a string".to_owned());
    };
    if name != folder {
        return Some(format!("name `{name}` is not the folder name `{folder}`"));
    }
    if !is_skill_name(name) {
        return Some(format!(
            "name `{name}` must be lowercase letters and digits in groups joined by single hyphens, at most {MAX_NAME_LENGTH} characters"
        ));
    }
    None
}

/// True when `name` has the name form of rule H3, which a skill folder must
/// have.
fn is_skill_name(name: &str) -> bool {
    let words_are_valid = name.split('-').all(|word| {
        !word.is_empty()
            && word
                .bytes()
                .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit())
    });
    words_are_valid && name.len() <= MAX_NAME_LENGTH
}

/// The text of `key`, or what is wrong with it: missing, not a string, or
/// empty.
fn required_text(header: &Header, key: &str) -> Result<String, String> {
    let Some(value) = header.value(key) else {
        return Err(format!("{key} is missing"));
    };
    if value.as_str().is_none() {
        return Err(format!("{key} is not a string"));
    }
    let text = header.text(key).unwrap_or_default();
    if text.is_empty() {
        return Err(format!("{key} is empty"));
    }
    Ok(text)
}

fn description_problem(header: &Header) -> Option<String> {
    let text = match required_text(header, "description") {
        Ok(text) => text,
        Err(problem) => return Some(problem),
    };
    let phrase = USE_WHEN_PHRASES
        .iter()
        .find(|phrase| text.contains(*phrase))?;
    Some(format!(
        "description holds `{phrase}`; move the \"use when\" text into when_to_use"
    ))
}

fn when_to_use_problem(header: &Header) -> Option<String> {
    let text = match required_text(header, "when_to_use") {
        Ok(text) => text,
        Err(problem) => return Some(problem),
    };
    (!text.starts_with("Use when")).then(|| "when_to_use must start with `Use when`".to_owned())
}

/// In a plain YAML value, ` #` starts a comment, so YAML can give back less
/// text than was written.
fn shortened_by_yaml(header: &Header, key: &str) -> Option<String> {
    let written = header.written_plain_text(key)?;
    let parsed = header.text(key)?;
    (parsed != written).then(|| {
        format!(
            "YAML reads {key} as `{parsed}`, not as written; fold it with `>` or quote it, because ` #` starts a comment"
        )
    })
}

/// Words as `wc -w` counts them: runs of characters between white space.
fn word_count(text: &str) -> usize {
    text.split_whitespace().count()
}

fn header_too_wordy(header: &Header) -> Option<String> {
    let words: usize = ["description", "when_to_use"]
        .iter()
        .map(|key| word_count(&header.text(key).unwrap_or_default()))
        .sum();
    (words > MAX_HEADER_WORDS).then(|| {
        format!(
            "description and when_to_use have {words} words together, more than {MAX_HEADER_WORDS}"
        )
    })
}
