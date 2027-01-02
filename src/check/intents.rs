//! The intent check of a check of skills: each intent phrase of a checked skill must find that
//! skill near the top of a keyword search among the checked skills and the embedded library.

use std::path::{MAIN_SEPARATOR, Path, PathBuf};

use super::SkillsError;
use super::finding::{Finding, Rule};
use super::rules::Skill;
use crate::library::{Embedded, Libraries, SKILL_FILE};
use crate::search::{
    Index, KeywordTable, MAX_KEYWORD_CANDIDATES as INTENT_TOP, MAX_NEED_WORDS, SkillEntry,
    SkillSource, word_count,
};

/// The library name of the checked skills in the index of the intent check.
const CHECKED_LIBRARY: &str = "checked";

fn skill_md(skill: &Skill) -> &str {
    skill
        .files
        .iter()
        .find(|file| file.path == Path::new(SKILL_FILE))
        .map_or("", |file| file.text.as_str())
}

/// The index the intent check searches: each checked skill at the position
/// it has in `skills`, then each skill of the embedded library that no
/// checked skill hides by its name, as an earlier library hides a later one.
fn intent_index(skills: &[&Skill]) -> Result<Index, SkillsError> {
    let mut entries: Vec<SkillEntry> = skills
        .iter()
        .map(|skill| {
            // The keyword index reads the `when` lines of files that exist. It needs their
            // paths, but a check never returns a file hash.
            let files = skill
                .visible_paths()
                .map(|path| {
                    (
                        path.to_string_lossy().replace(MAIN_SEPARATOR, "/"),
                        String::new(),
                    )
                })
                .collect();
            SkillEntry::read(SkillSource {
                name: skill.folder.clone(),
                library: CHECKED_LIBRARY.to_owned(),
                skill_md: skill_md(skill).to_owned(),
                files,
                ..SkillSource::default()
            })
        })
        .collect();
    let embedded = Libraries::open(&[], Embedded::Last)
        .expect("opening the embedded library alone reads no folder");
    for mut entry in Index::load(&embedded)?.skills {
        let is_hidden = skills.iter().any(|skill| skill.folder == entry.name);
        if !is_hidden {
            entry.library_priority = 1;
            entries.push(entry);
        }
    }
    Ok(Index { skills: entries })
}

/// One `M14` finding for each intent of the skill at `position` that does
/// not find it among the first [`INTENT_TOP`] skills.
fn intent_findings(
    table: &mut KeywordTable<'_>,
    index: &Index,
    position: usize,
) -> Result<Vec<Finding>, SkillsError> {
    let Some(metadata) = &index.skills[position].metadata else {
        return Ok(Vec::new());
    };
    let searched = index.skills.len();
    let served = index.is_served(position);
    let mut findings = Vec::new();
    for intent in &metadata.intents {
        let count = word_count(intent);
        if count > MAX_NEED_WORDS {
            findings.push(Finding {
                file: PathBuf::from(SKILL_FILE),
                rule: Rule::M14,
                message: format!(
                    "intent \"{intent}\" holds {count} words, but search accepts at most {MAX_NEED_WORDS}"
                ),
            });
            continue;
        }
        let ranked = table.rank(intent)?;
        if served && table.hits(&ranked).iter().any(|hit| hit.skill == position) {
            continue;
        }
        let place = ranked
            .iter()
            .filter(|hit| index.is_served(hit.skill))
            .position(|hit| hit.skill == position);
        let outcome = match place {
            _ if !served => "another skill replaces it".to_owned(),
            Some(place) if place < INTENT_TOP => {
                "its score is below half the best score".to_owned()
            }
            Some(place) => format!("it ranks {}", place + 1),
            None => "no skill matches it".to_owned(),
        };
        findings.push(Finding {
            file: PathBuf::from(SKILL_FILE),
            rule: Rule::M14,
            message: format!(
                "intent \"{intent}\" does not find this skill in the top {INTENT_TOP} of \
                 {searched} skills; {outcome}"
            ),
        });
    }
    Ok(findings)
}

/// The findings of the intent check for each skill, in the order of
/// `skills`.
///
/// # Errors
/// [`SkillsError::Search`] if the embedded library cannot be read or the
/// keyword search fails.
pub(super) fn findings(skills: &[&Skill]) -> Result<Vec<Vec<Finding>>, SkillsError> {
    let index = intent_index(skills)?;
    let mut table = KeywordTable::new(&index);
    (0..skills.len())
        .map(|position| intent_findings(&mut table, &index, position))
        .collect()
}
