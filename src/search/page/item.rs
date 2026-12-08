//! Provides the item of one found skill on a page: its card, path, layer and links, the language files of each skill it
//! names, and its `confirm`, to support a caller of `search` so that it can ingest a hit and its links with no other call.

use std::collections::BTreeSet;

use crate::library::SKILL_FILE;
use crate::search::files::choose_files;
use crate::search::index::{FileEntry, FileRole, Index, OpenWhen, SkillEntry};
use crate::search::layer::Layers;
use crate::search::request::{FormTerms, Need, TermField};
use crate::search::response::{Candidate, Item, Question, SearchError, Slot};

/// Write the `confirm` of each item of a page. A question that an earlier
/// item of the page asked is not asked again; the item points to that item.
pub(crate) fn write_confirms(page: &mut [Item], candidates: &[Candidate]) {
    let mut asked: Vec<(&Question, usize)> = Vec::new();
    for (at, candidate) in candidates.iter().enumerate() {
        let mut left = Vec::new();
        let mut askers = BTreeSet::new();
        for question in &candidate.questions {
            match asked.iter().find(|(earlier, _)| *earlier == question) {
                Some((_, asker)) => {
                    askers.insert(*asker);
                }
                None => left.push(question),
            }
        }
        asked.extend(left.iter().map(|question| (*question, at)));
        let text = questions_text(&left);
        let names: Vec<&str> = askers
            .iter()
            .map(|&asker| page[asker].skill.as_str())
            .collect();
        let names = names.join(", ");
        page[at].confirm = match (text.is_empty(), names.is_empty()) {
            (true, true) => None,
            (false, true) => Some(text),
            (false, false) => Some(format!("{text} Also as for {names}.")),
            (true, false) => Some(format!("As for {names}.")),
        };
    }
}

fn questions_text(questions: &[&Question]) -> String {
    let mut scope = Vec::new();
    let mut keyword = Vec::new();
    for question in questions {
        match question {
            Question::Scope { fact, values } => {
                scope.push(format!("{fact} {}", values.join(" or ")));
            }
            Question::Keyword { skill, asked, .. } => {
                keyword.push(format!("Is {skill} right for {asked}?"));
            }
        }
    }
    let mut sentences = Vec::new();
    if !scope.is_empty() {
        sentences.push(format!("Does the task have {}?", scope.join(" and ")));
    }
    sentences.extend(keyword);
    sentences.join(" ")
}

/// The item of one candidate of a page, with every optional field filled; the sha256 of the
/// skill and of each file only when `keep_hashes` asks for them.
pub(crate) fn item(
    index: &Index,
    layers: &Layers,
    terms: &FormTerms,
    candidate: &Candidate,
    keep_hashes: bool,
) -> Result<Item, SearchError> {
    let entry = &index.skills[candidate.skill];
    let metadata = entry.metadata.as_ref();
    let mut files = Vec::new();
    let mut open_when = Vec::new();
    if let Some(metadata) = metadata {
        let choice = choose_files(entry, terms)?;
        files = choice.files;
        if !keep_hashes {
            files.iter_mut().for_each(|file| file.sha256 = None);
        }
        // A topic file's `when` and a declared item can name the same file
        // and case; the item lists it once.
        for declared in metadata.open_when.iter().cloned().chain(choice.open_when) {
            let language_files = language_files(index, terms, &declared);
            for open in std::iter::once(declared).chain(language_files) {
                if !open_when.contains(&open) {
                    open_when.push(open);
                }
            }
        }
    }
    Ok(Item {
        skill: entry.name.clone(),
        library: entry.library.clone(),
        path: format!("{}/{SKILL_FILE}", entry.name),
        layer: layers.layer(&entry.name),
        links: layers.links(&entry.name).to_vec(),
        kind: metadata.map(|metadata| metadata.kind),
        category: metadata.map(|metadata| metadata.category.clone()),
        slot: slot(entry, &candidate.needs[0]),
        tier: candidate.tier,
        why: candidate.why.clone(),
        card: entry.card.clone(),
        not_when: metadata.and_then(|metadata| metadata.not_when.clone()),
        confirm: None,
        placement: metadata.map(|metadata| metadata.placement),
        sha256: keep_hashes.then(|| entry.sha256.clone()),
        words: Some(entry.words),
        files,
        open_when,
    })
}

/// For an item that names a skill and no file: one item for each language
/// file of that served skill, in path order, whose language the form names,
/// with the same `when`.
fn language_files(index: &Index, terms: &FormTerms, open: &OpenWhen) -> Vec<OpenWhen> {
    let (Some(skill), None) = (&open.skill, &open.file) else {
        return Vec::new();
    };
    let served = (0..index.skills.len())
        .find(|&position| index.skills[position].name == *skill && index.is_served(position));
    let Some(position) = served else {
        return Vec::new();
    };
    let speaks = |file: &&FileEntry| {
        file.role == Some(FileRole::Language)
            && file
                .language
                .as_ref()
                .is_some_and(|language| terms.facts.languages.contains(language))
    };
    let files = index.skills[position].files.iter().filter(speaks);
    files
        .map(|file| OpenWhen {
            skill: Some(skill.clone()),
            file: Some(file.path.clone()),
            when: open.when.clone(),
        })
        .collect()
}

fn slot(entry: &SkillEntry, first_need: &Need) -> Slot {
    match first_need {
        Need::Term {
            field: TermField::Quality,
            term,
        } => Slot::Quality(term.clone()),
        Need::Term {
            field: TermField::Artefact,
            term,
        } => Slot::Artefact(term.clone()),
        _ => entry
            .metadata
            .as_ref()
            .map_or(Slot::Keyword, |metadata| Slot::Kind(metadata.kind)),
    }
}
