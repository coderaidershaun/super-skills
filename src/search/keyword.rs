//! Provides lookup C, keyword search with SQLite FTS5 and bm25 over each skill's name, card, intents and `when` lines, to support needs
//! that no term names so that each need proposes candidates, each with a question that quotes the need.

use std::cmp::Ordering;

use rusqlite::Connection;

use super::index::Index;
use super::request::{FormTerms, Need, TextQuery};
use super::response::{Candidate, Found, Question, SearchError, Tier};
use crate::vocabulary::{TermGroup, Vocabulary};

/// The bm25 weight of each column of the keyword table.
const NAME_WEIGHT: f64 = 4.0;
const CARD_WEIGHT: f64 = 2.0;
const INTENTS_WEIGHT: f64 = 3.0;

/// The most candidates one keyword query keeps.
const MAX_KEYWORD_CANDIDATES: usize = 5;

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

/// Below this, a relevance comes only from words that more than half the skills hold: FTS5 gives
/// such a word a millionth of a point, and a word that fewer hold gives far more.
const NO_RELEVANCE: f64 = 1e-3;

/// One skill that a keyword query matches.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Ranked {
    /// The position of the skill in `Index::skills`.
    pub(crate) skill: usize,
    /// Minus the bm25 score: higher is better.
    pub(crate) relevance: f64,
}

/// The keyword table of one index, built in memory once and queried many
/// times.
#[derive(Debug)]
pub(crate) struct KeywordTable {
    connection: Connection,
    /// The name and library priority of each entry, by position, to break
    /// ties of relevance.
    tie_breaks: Vec<(String, usize)>,
}

impl KeywordTable {
    /// # Errors
    /// [`SearchError::KeywordSearch`] when SQLite cannot build the table.
    pub(crate) fn build(index: &Index) -> Result<KeywordTable, SearchError> {
        let connection = Connection::open_in_memory().map_err(keyword_error)?;
        connection
            .execute_batch("CREATE VIRTUAL TABLE skills USING fts5(name, card, intents);")
            .map_err(keyword_error)?;
        let mut insert = connection
            .prepare("INSERT INTO skills (rowid, name, card, intents) VALUES (?1, ?2, ?3, ?4)")
            .map_err(keyword_error)?;
        for (position, entry) in index.skills.iter().enumerate() {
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
        let tie_breaks = index
            .skills
            .iter()
            .map(|entry| (entry.name.clone(), entry.library_priority))
            .collect();
        Ok(KeywordTable {
            connection,
            tie_breaks,
        })
    }

    /// Every skill that `text` matches, best first, equal relevance in name
    /// order. Every lookup C query and the intent check of a check of
    /// skills rank with this.
    ///
    /// # Errors
    /// [`SearchError::KeywordSearch`] when SQLite fails.
    pub(crate) fn rank(&self, text: &str) -> Result<Vec<Ranked>, SearchError> {
        let Some(query) = query_of(text, true) else {
            return Ok(Vec::new());
        };
        let sql = format!(
            "SELECT rowid, bm25(skills, {NAME_WEIGHT:?}, {CARD_WEIGHT:?}, {INTENTS_WEIGHT:?}) \
             FROM skills WHERE skills MATCH ?1"
        );
        let mut ranked: Vec<Ranked> = ranked_rows(&self.connection, &sql, &query)?
            .into_iter()
            .map(|(skill, relevance)| Ranked { skill, relevance })
            .collect();
        ranked.sort_by(|left, right| self.compare(left, right));
        Ok(ranked)
    }

    fn compare(&self, left: &Ranked, right: &Ranked) -> Ordering {
        let (left_name, left_priority) = &self.tie_breaks[left.skill];
        let (right_name, right_priority) = &self.tie_breaks[right.skill];
        right
            .relevance
            .total_cmp(&left.relevance)
            .then_with(|| left_name.cmp(right_name))
            .then_with(|| left_priority.cmp(right_priority))
            .then_with(|| left.skill.cmp(&right.skill))
    }
}

/// Lookup C: for each keyword query of the form, the best few skills.
///
/// # Errors
/// [`SearchError::KeywordSearch`] when SQLite fails.
pub(crate) fn lookup_c(index: &Index, form: &FormTerms) -> Result<Found, SearchError> {
    let mut found = Found::default();
    if form.keyword_queries.is_empty() {
        return Ok(found);
    }
    let table = KeywordTable::build(index)?;
    for query in &form.keyword_queries {
        let ranked = table.rank(&query.text)?;
        for kept in cut(index, &ranked) {
            found.candidates.push(keyword_candidate(index, query, kept));
        }
    }
    Ok(found)
}

/// The head of the ranked list of one query that it keeps, empty when nothing
/// matched. Only served entries count toward the limit and set the best
/// relevance; the others met on the way are kept, so the answer can report
/// them as dropped.
///
/// Empty too when no match has any relevance and more served skills match than a query keeps: the
/// kept ones would be picked by name alone, as for `update the code`, where most skills hold `code`.
fn cut(index: &Index, ranked: &[Ranked]) -> Vec<Ranked> {
    let Some(best) = ranked
        .iter()
        .find(|entry| index.is_served(entry.skill))
        .or(ranked.first())
        .map(|entry| entry.relevance)
    else {
        return Vec::new();
    };
    let matched = ranked.iter().filter(|entry| index.is_served(entry.skill));
    if best < NO_RELEVANCE && matched.count() > MAX_KEYWORD_CANDIDATES {
        return Vec::new();
    }
    let mut kept = Vec::new();
    let mut served = 0;
    for entry in ranked {
        if entry.relevance < KEYWORD_SCORE_RATIO * best || served == MAX_KEYWORD_CANDIDATES {
            break;
        }
        if index.is_served(entry.skill) {
            served += 1;
        }
        kept.push(*entry);
    }
    kept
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
/// text, and each pair of adjacent words that are both searched. A skill that writes "error type"
/// in one place then ranks above one that holds `error` in one line and `type` in another, and a
/// skill that quotes the text word for word ranks first. Only the ranking of skills asks for runs.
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

/// The lower-case runs of letters and digits of `text`.
pub(super) fn words_of(text: &str) -> Vec<String> {
    text.split(|character: char| !character.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_lowercase)
        .collect()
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
