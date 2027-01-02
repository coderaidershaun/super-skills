//! Provides lookup C, keyword search with SQLite FTS5 and bm25 over each skill's name, card, intents and `when` lines, to support needs
//! that no term names so that each need proposes candidates, each with a question that quotes the need.

use std::collections::BTreeMap;

use rusqlite::Connection;

use super::index::Index;
use super::request::{FormTerms, Need, TextQuery, words as words_of};
use super::response::{Candidate, Found, Question, SearchError, Tier};
use crate::vocabulary::{TermGroup, Vocabulary};

/// The bm25 weight of each column of the keyword table.
const NAME_WEIGHT: f64 = 4.0;
const CARD_WEIGHT: f64 = 2.0;
const INTENTS_WEIGHT: f64 = 3.0;

/// The most candidates one keyword query keeps.
pub(crate) const MAX_KEYWORD_CANDIDATES: usize = 5;

/// A candidate is kept only when its relevance is at least this share of the
/// best one of its query.
pub(super) const KEYWORD_SCORE_RATIO: f64 = 0.5;

/// Words that say nothing of a task, so no keyword query searches them: articles, pronouns,
/// prepositions, helping verbs and question words. Without this list `the` alone finds five skills.
/// `when`, `then` and `if` are left out of it, because skill text uses them as terms.
const COMMON_WORDS: [&str; 50] = [
    "a", "about", "an", "and", "are", "as", "at", "be", "but", "by", "can", "could", "do", "does",
    "for", "from", "here", "how", "i", "in", "into", "is", "it", "its", "me", "my", "of", "on",
    "or", "our", "should", "that", "the", "there", "these", "this", "those", "to", "was", "we",
    "what", "where", "which", "who", "why", "will", "with", "would", "you", "your",
];

/// The groups whose terms widen a keyword query, in the order of the
/// vocabulary.
const WIDENING_GROUPS: [TermGroup; 4] = [
    TermGroup::Activities,
    TermGroup::Touches,
    TermGroup::Qualities,
    TermGroup::Artefacts,
];

/// One skill that a keyword query matches.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Ranked {
    /// The position of the skill in `Index::skills`.
    pub(crate) skill: usize,
    /// Minus the bm25 score: higher is better.
    relevance: f64,
}

/// One search or intent check shares a table. A call with no keyword query never opens SQLite.
#[derive(Debug)]
pub(crate) struct KeywordTable<'a> {
    index: &'a Index,
    connection: Option<Connection>,
    hidden: BTreeMap<&'a str, Vec<usize>>,
}

impl<'a> KeywordTable<'a> {
    pub(crate) fn new(index: &'a Index) -> Self {
        Self {
            index,
            connection: None,
            hidden: BTreeMap::new(),
        }
    }

    fn build(&mut self) -> Result<Connection, SearchError> {
        let connection = Connection::open_in_memory().map_err(keyword_error)?;
        connection
            .execute_batch("CREATE VIRTUAL TABLE skills USING fts5(name, card, intents);")
            .map_err(keyword_error)?;
        let mut insert = connection
            .prepare("INSERT INTO skills (rowid, name, card, intents) VALUES (?1, ?2, ?3, ?4)")
            .map_err(keyword_error)?;
        for (position, entry) in self.index.skills.iter().enumerate() {
            // Hidden copies are absent from the library version. They must also be absent
            // from the document counts and average lengths that determine bm25 scores.
            if entry.shadowed_by.is_some() {
                self.hidden.entry(&entry.name).or_default().push(position);
                continue;
            }
            // `when_to_use` holds the phrases a person says, and the `when` of a file the words of
            // its subject. The intents may repeat neither.
            let intents = entry.metadata.iter().flat_map(|metadata| &metadata.intents);
            let mut intents: Vec<&str> = intents.map(String::as_str).collect();
            intents.push(&entry.when_to_use);
            intents.extend(entry.files.iter().filter_map(|file| file.when.as_deref()));
            let rowid = i64::try_from(position).expect("an index holds fewer than 2^63 skills");
            insert
                .execute((rowid, &entry.name, &entry.card, intents.join(". ")))
                .map_err(keyword_error)?;
        }
        drop(insert);
        Ok(connection)
    }

    /// Every skill that `text` matches, best first, equal relevance in name
    /// order. Every lookup C query and the intent check of a check of
    /// skills rank with this.
    ///
    /// # Errors
    /// [`SearchError::KeywordSearch`] when SQLite fails.
    pub(crate) fn rank(&mut self, text: &str) -> Result<Vec<Ranked>, SearchError> {
        let Some(query) = query_of(text, true) else {
            return Ok(Vec::new());
        };
        let sql = format!(
            "SELECT rowid, bm25(skills, {NAME_WEIGHT:?}, {CARD_WEIGHT:?}, {INTENTS_WEIGHT:?}) \
             FROM skills WHERE skills MATCH ?1"
        );
        let connection = match &self.connection {
            Some(connection) => connection,
            None => {
                let connection = self.build()?;
                self.connection.insert(connection)
            }
        };
        let mut ranked: Vec<Ranked> = ranked_rows(connection, &sql, &query)?
            .into_iter()
            .map(|(skill, relevance)| Ranked { skill, relevance })
            .collect();
        // The table holds at most one copy of each name.
        let name = |row: &Ranked| &self.index.skills[row.skill].name;
        ranked.sort_by(|left, right| {
            right
                .relevance
                .total_cmp(&left.relevance)
                .then_with(|| name(left).cmp(name(right)))
        });
        Ok(ranked)
    }

    /// Lookup C keeps the best few skills for each keyword query of the form.
    pub(super) fn lookup_c(&mut self, form: &FormTerms) -> Result<Found, SearchError> {
        let mut found = Found::default();
        for query in &form.keyword_queries {
            let ranked = self.rank(&query.text)?;
            for &kept in self.hits(&ranked) {
                found
                    .candidates
                    .push(keyword_candidate(self.index, query, kept));
                // Report copies of the matching name under `dropped` after ranking.
                let name = self.index.skills[kept.skill].name.as_str();
                if let Some(copies) = self.hidden.get(name) {
                    for &skill in copies {
                        let copy = Ranked { skill, ..kept };
                        found
                            .candidates
                            .push(keyword_candidate(self.index, query, copy));
                    }
                }
            }
        }
        Ok(found)
    }

    /// Only served entries set the threshold and count toward the limit.
    /// Keep any replaced entries along the way for the `dropped` list.
    pub(crate) fn hits<'r>(&self, ranked: &'r [Ranked]) -> &'r [Ranked] {
        let index = self.index;
        let Some(best) = ranked
            .iter()
            .find(|entry| index.is_served(entry.skill))
            .or(ranked.first())
            .map(|entry| entry.relevance)
        else {
            return &[];
        };
        let mut served = 0;
        for (at, entry) in ranked.iter().enumerate() {
            if entry.relevance < KEYWORD_SCORE_RATIO * best || served == MAX_KEYWORD_CANDIDATES {
                return &ranked[..at];
            }
            if index.is_served(entry.skill) {
                served += 1;
            }
        }
        ranked
    }
}

fn keyword_candidate(index: &Index, query: &TextQuery, kept: Ranked) -> Candidate {
    let asked = match &query.need {
        Need::Text(_) => format!("\"{}\"", query.text),
        Need::Word(word) => word.clone(),
        other => unreachable!("a keyword query serves a need or a word, not {other:?}"),
    };
    let why = format!("keyword: {asked}");
    Candidate {
        skill: kept.skill,
        tier: Tier::C,
        needs: vec![query.need.clone()],
        why,
        questions: vec![Question::Keyword {
            skill: index.skills[kept.skill].name.clone(),
            need: query.need.clone(),
            asked,
        }],
        through_alias: false,
        relevance: Some(kept.relevance),
    }
}

/// The FTS5 query of `text`: its own words but the common ones, then each term
/// the words name with that term's alias words and broader term, each as a
/// quoted phrase, joined by `OR`. `None` when the text holds no word to search.
///
/// Every phrase holds only lower-case letters and digits between its quotes,
/// so no caller text can change the syntax of the query.
pub(super) fn match_query(text: &str) -> Option<String> {
    query_of(text, false)
}

/// [`match_query`], and with `runs` also the words that stand side by side in `text`: the whole
/// text, and each pair of adjacent words that are both searched. This gives a skill that writes
/// "error type" extra weight for that phrase. Only the ranking of skills asks for runs.
fn query_of(text: &str, runs: bool) -> Option<String> {
    let words = words_of(text);
    let is_searched = |word: &String| !COMMON_WORDS.contains(&word.as_str());
    let mut phrases: Vec<Vec<String>> = Vec::new();
    for word in words.iter().filter(|word| is_searched(word)) {
        push_phrase(&mut phrases, vec![word.clone()]);
    }
    if runs && !phrases.is_empty() {
        push_phrase(&mut phrases, words.clone());
        for pair in words.windows(2).filter(|pair| pair.iter().all(is_searched)) {
            push_phrase(&mut phrases, pair.to_vec());
        }
    }
    let vocabulary = Vocabulary::embedded();
    for (group, term) in matched_terms(vocabulary, &words) {
        push_phrase(&mut phrases, words_of(&term));
        for alias in vocabulary.aliases() {
            if alias.group == group && alias.term == term {
                push_phrase(&mut phrases, words_of(&alias.word));
            }
        }
        if let Some(broader) = vocabulary.broader_of(group, &term) {
            push_phrase(&mut phrases, words_of(&broader.broader_term));
        }
    }
    if phrases.is_empty() {
        return None;
    }
    let quoted: Vec<String> = phrases
        .iter()
        .map(|phrase| format!("\"{}\"", phrase.join(" ")))
        .collect();
    Some(quoted.join(" OR "))
}

/// The terms of the widening groups whose words occur as a run of `words`,
/// directly or through an alias word, in group order and with no repeats.
fn matched_terms(vocabulary: &Vocabulary, words: &[String]) -> Vec<(TermGroup, String)> {
    let mut terms: Vec<(TermGroup, String)> = Vec::new();
    for group in WIDENING_GROUPS {
        for start in 0..words.len() {
            for end in start + 1..=words.len() {
                let candidate = words[start..end].join("-");
                if vocabulary.has_term(group, &candidate) {
                    push_term(&mut terms, group, candidate);
                }
            }
        }
        for alias in vocabulary.aliases() {
            if alias.group == group && holds_run(words, &words_of(&alias.word)) {
                push_term(&mut terms, group, alias.term.clone());
            }
        }
    }
    terms
}

fn push_term(terms: &mut Vec<(TermGroup, String)>, group: TermGroup, term: String) {
    let pair = (group, term);
    if !terms.contains(&pair) {
        terms.push(pair);
    }
}

fn push_phrase(phrases: &mut Vec<Vec<String>>, phrase: Vec<String>) {
    if !phrase.is_empty() && !phrases.contains(&phrase) {
        phrases.push(phrase);
    }
}

fn holds_run(words: &[String], run: &[String]) -> bool {
    !run.is_empty() && words.windows(run.len()).any(|window| window == run)
}

/// Runs `sql`, which selects a rowid and a bm25 score and takes the match
/// query as `?1`, and gives each rowid with its relevance.
pub(super) fn ranked_rows(
    connection: &Connection,
    sql: &str,
    query: &str,
) -> Result<Vec<(usize, f64)>, SearchError> {
    let mut statement = connection.prepare(sql).map_err(keyword_error)?;
    let rows = statement
        .query_map([query], |row| {
            let rowid: i64 = row.get(0)?;
            let score: f64 = row.get(1)?;
            Ok((rowid, score))
        })
        .map_err(keyword_error)?;
    let mut ranked = Vec::new();
    for row in rows {
        let (rowid, score) = row.map_err(keyword_error)?;
        let position =
            usize::try_from(rowid).expect("every rowid is a position, so never negative");
        ranked.push((position, -score));
    }
    Ok(ranked)
}

pub(super) fn keyword_error(source: rusqlite::Error) -> SearchError {
    SearchError::KeywordSearch { source }
}
