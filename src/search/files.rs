//! Provides the second step of a choice, which files of one found skill match the request: topic files by the skill's
//! router cases, and language files and code twins, one per language, to support tasks in any language so that each gets only its own.

use rusqlite::Connection;

use super::index::{FileEntry, FileRole, OpenWhen, SkillEntry};
use super::keyword::{KEYWORD_SCORE_RATIO, keyword_error, match_query, ranked_rows};
use super::request::FormTerms;
use super::response::{FileChoice, FileItem, SearchError};

/// The most topic files of one skill when its header gives no `max_topics`.
const DEFAULT_MAX_TOPICS: usize = 5;

/// The bm25 weights of the router case and the intents of a topic file.
const WHEN_WEIGHT: f64 = 1.0;
const TOPIC_INTENTS_WEIGHT: f64 = 1.0;

/// The files of `entry` for `form`.
///
/// # Errors
/// [`SearchError::KeywordSearch`] when SQLite fails.
pub(crate) fn choose_files(
    entry: &SkillEntry,
    form: &FormTerms,
) -> Result<FileChoice, SearchError> {
    let topics: Vec<&FileEntry> = entry
        .files
        .iter()
        .filter(|file| file.role == Some(FileRole::Topic))
        .collect();
    let max_topics = entry
        .metadata
        .as_ref()
        .and_then(|metadata| metadata.max_topics)
        .unwrap_or(DEFAULT_MAX_TOPICS);
    let chosen = if form.needs.is_empty() || topics.is_empty() {
        Vec::new()
    } else {
        ranked_topics(&topics, &form.needs, max_topics)?
    };
    let speaks = |file: &FileEntry| {
        file.language
            .as_ref()
            .is_some_and(|language| form.facts.languages.contains(language))
    };

    let mut choice = FileChoice::default();
    for topic in &chosen {
        choice.files.push(file_item(topic));
        for twin in code_twins(entry, topic).filter(|twin| speaks(twin)) {
            choice.files.push(file_item(twin));
        }
    }
    for file in &entry.files {
        let is_language_file = file.role == Some(FileRole::Language)
            || (file.role == Some(FileRole::Code) && twin_topic(entry, file).is_none());
        if is_language_file && speaks(file) {
            choice.files.push(file_item(file));
        }
    }
    if chosen.is_empty() {
        for topic in &topics {
            let when = router_case(topic);
            choice.open_when.push(open_file(&topic.path, &when));
            for twin in code_twins(entry, topic).filter(|twin| speaks(twin)) {
                choice.open_when.push(open_file(&twin.path, &when));
            }
        }
    }
    Ok(choice)
}

/// The topic files that match the needs best, best first and then in path
/// order, cut at the score ratio and at `max_topics`.
fn ranked_topics<'a>(
    topics: &[&'a FileEntry],
    needs: &[String],
    max_topics: usize,
) -> Result<Vec<&'a FileEntry>, SearchError> {
    let connection = Connection::open_in_memory().map_err(keyword_error)?;
    connection
        .execute_batch(r#"CREATE VIRTUAL TABLE topics USING fts5("when", intents);"#)
        .map_err(keyword_error)?;
    for (position, topic) in topics.iter().enumerate() {
        let rowid = i64::try_from(position).expect("a skill holds fewer than 2^63 files");
        connection
            .execute(
                r#"INSERT INTO topics (rowid, "when", intents) VALUES (?1, ?2, ?3)"#,
                (
                    rowid,
                    topic.when.clone().unwrap_or_default(),
                    topic.intents.join(". "),
                ),
            )
            .map_err(keyword_error)?;
    }
    let sql = format!(
        "SELECT rowid, bm25(topics, {WHEN_WEIGHT:?}, {TOPIC_INTENTS_WEIGHT:?}) \
         FROM topics WHERE topics MATCH ?1"
    );
    let mut best_of: Vec<Option<f64>> = vec![None; topics.len()];
    for need in needs {
        let Some(query) = match_query(need) else {
            continue;
        };
        for (position, relevance) in ranked_rows(&connection, &sql, &query)? {
            let best = &mut best_of[position];
            *best = Some(best.map_or(relevance, |known| known.max(relevance)));
        }
    }

    let mut scored: Vec<(&FileEntry, f64)> = topics
        .iter()
        .zip(best_of)
        .filter_map(|(topic, relevance)| relevance.map(|relevance| (*topic, relevance)))
        .collect();
    scored.sort_by(|left, right| {
        right
            .1
            .total_cmp(&left.1)
            .then_with(|| left.0.path.cmp(&right.0.path))
    });
    let Some(&(_, best)) = scored.first() else {
        return Ok(Vec::new());
    };
    Ok(scored
        .into_iter()
        .take_while(|(_, relevance)| *relevance >= KEYWORD_SCORE_RATIO * best)
        .take(max_topics)
        .map(|(topic, _)| topic)
        .collect())
}

/// Each code file of the topic `x.md`, in path order: one for each language, so that Rust, Go,
/// Python and TypeScript text of one topic sit side by side.
fn code_twins<'a>(
    entry: &'a SkillEntry,
    topic: &'a FileEntry,
) -> impl Iterator<Item = &'a FileEntry> {
    entry.files.iter().filter(move |file| is_twin(topic, file))
}

/// The topic file of a code file, when it is the twin of one.
fn twin_topic<'a>(entry: &'a SkillEntry, code: &FileEntry) -> Option<&'a FileEntry> {
    entry.files.iter().find(|topic| is_twin(topic, code))
}

/// True when `code` is a code file that holds the topic `x.md` in its own language `<lang>`:
/// `x-<lang>.md`, `<lang>/x.md`, or `x-code.md`, the name of a topic with one language only.
fn is_twin(topic: &FileEntry, code: &FileEntry) -> bool {
    let is_pair = topic.role == Some(FileRole::Topic) && code.role == Some(FileRole::Code);
    let Some(stem) = topic.path.strip_suffix(".md").filter(|_| is_pair) else {
        return false;
    };
    if code.path == format!("{stem}-code.md") {
        return true;
    }
    code.language.as_ref().is_some_and(|language| {
        code.path == format!("{stem}-{language}.md")
            || code.path == format!("{language}/{}", topic.path)
    })
}

/// The case in which to open a topic file: its `when`, else its first
/// intent, else its path.
fn router_case(topic: &FileEntry) -> String {
    topic
        .when
        .clone()
        .or_else(|| topic.intents.first().cloned())
        .unwrap_or_else(|| topic.path.clone())
}

fn open_file(path: &str, when: &str) -> OpenWhen {
    OpenWhen {
        skill: None,
        file: Some(path.to_owned()),
        when: when.to_owned(),
    }
}

fn file_item(file: &FileEntry) -> FileItem {
    FileItem {
        path: file.path.clone(),
        role: file.role.expect("only files with a role are chosen"),
        language: file.language.clone(),
        when: file.when.clone(),
        sha256: Some(file.sha256.clone()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::search::index::{FileEntry, FileRole, Kind, SkillMetadata};

    fn file(path: &str, role: FileRole, language: Option<&str>, when: Option<&str>) -> FileEntry {
        FileEntry {
            path: path.to_owned(),
            sha256: format!("hash-of-{path}"),
            role: Some(role),
            language: language.map(str::to_owned),
            when: when.map(str::to_owned),
            intents: Vec::new(),
        }
    }

    /// `fx-latency` of the fixture library, its files in path order.
    fn latency(max_topics: Option<usize>) -> SkillEntry {
        let mut entry = SkillEntry::new("fx-latency", "skills-search");
        let mut metadata = SkillMetadata::new(Kind::Reference, "performance");
        metadata.max_topics = max_topics;
        entry.metadata = Some(metadata);
        let mut measure = file(
            "measure.md",
            FileRole::Topic,
            None,
            Some("you have no measurement yet"),
        );
        measure.intents = vec!["measure a hot path first".to_owned()];
        entry.files = vec![
            file(
                "allocation.md",
                FileRole::Topic,
                None,
                Some("allocation shows in the profile"),
            ),
            file("measure-code.md", FileRole::Code, Some("rust"), None),
            measure,
            file(
                "queues.md",
                FileRole::Topic,
                None,
                Some("a queue between threads is slow"),
            ),
            file("rust.md", FileRole::Language, Some("rust"), None),
        ];
        entry
    }

    fn form(needs: &[&str], languages: &[&str]) -> FormTerms {
        let mut form = FormTerms {
            id: "T1".to_owned(),
            needs: needs.iter().map(|need| (*need).to_owned()).collect(),
            ..FormTerms::default()
        };
        form.facts.writes_code = Some(true);
        form.facts.languages = languages
            .iter()
            .map(|language| (*language).to_owned())
            .collect();
        form
    }

    fn paths(choice: &FileChoice) -> Vec<&str> {
        choice.files.iter().map(|file| file.path.as_str()).collect()
    }

    /// One topic with a code twin in each of four languages, each named in one of the three ways.
    fn measure_in_four_languages() -> SkillEntry {
        let mut entry = SkillEntry::new("fx-measure", "skills-search");
        entry.metadata = Some(SkillMetadata::new(Kind::Reference, "performance"));
        let mut measure = file("measure.md", FileRole::Topic, None, Some("you measure"));
        measure.intents = vec!["measure a hot path".to_owned()];
        entry.files = vec![
            file("go/measure.md", FileRole::Code, Some("go"), None),
            measure,
            file("measure-code.md", FileRole::Code, Some("rust"), None),
            file("measure-python.md", FileRole::Code, Some("python"), None),
            file("measure-ts.md", FileRole::Code, Some("ts"), None),
            file("ts.md", FileRole::Language, Some("ts"), None),
        ];
        entry
    }

    #[test]
    fn a_topic_gives_the_code_twin_of_each_language_of_the_form_and_no_other() {
        let entry = measure_in_four_languages();

        let go_and_python = choose_files(&entry, &form(&["measure a hot path"], &["go", "python"]))
            .expect("choose files");
        let ts = choose_files(&entry, &form(&["measure a hot path"], &["ts"])).expect("choose");
        let rust_unasked = choose_files(&entry, &form(&[], &["rust"])).expect("choose files");

        assert_eq!(
            paths(&go_and_python),
            ["measure.md", "go/measure.md", "measure-python.md"]
        );
        assert_eq!(paths(&ts), ["measure.md", "measure-ts.md", "ts.md"]);
        assert!(
            paths(&rust_unasked).is_empty(),
            "a twin comes only with its topic"
        );
        let opened: Vec<Option<&str>> = rust_unasked
            .open_when
            .iter()
            .map(|open| open.file.as_deref())
            .collect();
        assert_eq!(opened, [Some("measure.md"), Some("measure-code.md")]);
    }

    #[test]
    fn topic_files_never_exceed_max_topics() {
        let need =
            "no measurement yet and a slow queue between threads and allocation in the profile";

        let capped =
            choose_files(&latency(Some(2)), &form(&[need], &["rust"])).expect("choose files");
        let uncapped =
            choose_files(&latency(None), &form(&[need], &["rust"])).expect("choose files");

        let topics = |choice: &FileChoice| {
            choice
                .files
                .iter()
                .filter(|file| file.role == FileRole::Topic)
                .count()
        };
        assert_eq!(
            paths(&capped),
            ["queues.md", "measure.md", "measure-code.md", "rust.md"]
        );
        assert_eq!(topics(&capped), 2);
        assert_eq!(topics(&uncapped), 3);
        assert!(capped.open_when.is_empty());
    }
}
