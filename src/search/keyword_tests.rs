//! Lookup C on index values built by hand: what a keyword query searches and leaves out, how words side by side
//! rank a skill, and how a query cuts its candidates, so that a change of the keyword search shows here first.

use super::index::{Index, Kind, SkillEntry, SkillMetadata};
use super::keyword::lookup_c;
use super::request::{FormTerms, Need, TextQuery};
use super::response::{Candidate, Question, Tier};

fn entry(name: &str, card: &str, intents: &[&str]) -> SkillEntry {
    let mut entry = SkillEntry::new(name, "main");
    entry.card = card.to_owned();
    let mut metadata = SkillMetadata::new(Kind::Method, "testing");
    metadata.intents = intents.iter().map(|intent| (*intent).to_owned()).collect();
    entry.metadata = Some(metadata);
    entry
}

fn needs(texts: &[&str]) -> FormTerms {
    FormTerms {
        id: "T1".to_owned(),
        needs: texts.iter().map(|text| (*text).to_owned()).collect(),
        keyword_queries: texts
            .iter()
            .enumerate()
            .map(|(position, text)| TextQuery {
                need: Need::Text(position),
                text: (*text).to_owned(),
            })
            .collect(),
        ..FormTerms::default()
    }
}

/// A candidate as its skill name and library, tier, needs, `why` and
/// questions: everything but the relevance, which is a float.
type Step = (String, String, Tier, Vec<Need>, String, Vec<Question>);

fn trace(index: &Index, candidates: &[Candidate]) -> Vec<Step> {
    candidates
        .iter()
        .map(|candidate| {
            let entry = &index.skills[candidate.skill];
            (
                entry.name.clone(),
                entry.library.clone(),
                candidate.tier,
                candidate.needs.clone(),
                candidate.why.clone(),
                candidate.questions.clone(),
            )
        })
        .collect()
}

fn keyword_question(skill: &str, need: Need, asked: &str) -> Vec<Question> {
    vec![Question::Keyword {
        skill: skill.to_owned(),
        need,
        asked: asked.to_owned(),
    }]
}

#[test]
fn fts5_syntax_in_a_need_is_plain_text() {
    let index = Index {
        skills: vec![
            entry("plain-skill", "foo bar baz", &["read a fault"]),
            entry("other-skill", "draw a chart", &["sum a column"]),
        ],
    };
    let need = r#"foo* AND (bar OR "baz") NEAR/2 -x ^y :z {a b}"#;

    let found = lookup_c(&index, &needs(&[need]));

    let found = found.expect("FTS5 syntax in a need must not reach the query syntax");
    assert_eq!(
        trace(&index, &found.candidates),
        [(
            "plain-skill".to_owned(),
            "main".to_owned(),
            Tier::C,
            vec![Need::Text(0)],
            format!("keyword: \"{need}\""),
            keyword_question("plain-skill", Need::Text(0), &format!("\"{need}\"")),
        )]
    );
}

#[test]
fn a_common_word_is_not_searched() {
    let index = Index {
        skills: vec![entry("plain-skill", "how to read the fault", &["do it"])],
    };

    let found = lookup_c(&index, &needs(&["how do I read it", "how to do it"]));

    let found = found.expect("lookup C");
    let needs: Vec<&[Need]> = found.candidates.iter().map(|c| &c.needs[..]).collect();
    assert_eq!(needs, [[Need::Text(0)]], "only `read` is searched");
}

#[test]
fn a_skill_that_writes_the_words_side_by_side_ranks_first() {
    let mut skills = vec![
        entry("apart", "an error", &["a type", "error and type"]),
        entry("beside", "one thing", &["make an error type"]),
    ];
    let others = ["other-a", "other-b", "other-c"];
    skills.extend(others.map(|name| entry(name, "no match", &["none"])));
    let index = Index { skills };

    let found = lookup_c(&index, &needs(&["error type"])).expect("lookup C");

    let first = &index.skills[found.candidates[0].skill].name;
    assert_eq!(first, "beside", "it holds the words side by side");
}

#[test]
fn a_word_that_most_skills_hold_finds_none_of_them() {
    let names = ["a", "b", "c", "d", "e", "f"];
    let skills = names.map(|name| entry(name, "write code", &["test code"]));
    let index = Index {
        skills: skills.into(),
    };

    let found = lookup_c(&index, &needs(&["update the code"])).expect("lookup C");

    assert_eq!(found.candidates, [], "six hold `code`, and five are kept");
}

#[test]
fn shadowed_copy_takes_no_place_of_the_five() {
    let mut skills: Vec<SkillEntry> = [
        "alpha-a", "alpha-b", "alpha-c", "alpha-d", "alpha-e", "alpha-f",
    ]
    .iter()
    .map(|name| entry(name, "alpha tools", &["use alpha"]))
    .collect();
    // Nine skills with no `alpha`, so that fewer than half hold the word and it has a relevance.
    skills.extend((0..9).map(|n| entry(&format!("beta-{n}"), "beta tools", &["use beta"])));
    let mut shadowed = entry("alpha-a", "alpha tools", &["use alpha"]);
    shadowed.library = "other".to_owned();
    shadowed.library_priority = 1;
    shadowed.shadowed_by = Some("main".to_owned());
    skills.push(shadowed);
    let index = Index { skills };

    let found = lookup_c(&index, &needs(&["alpha"])).expect("lookup C");

    let kept: Vec<(String, String)> = trace(&index, &found.candidates)
        .into_iter()
        .map(|(name, library, ..)| (name, library))
        .collect();
    let expected: Vec<(String, String)> = [
        ("alpha-a", "main"),
        ("alpha-a", "other"),
        ("alpha-b", "main"),
        ("alpha-c", "main"),
        ("alpha-d", "main"),
        ("alpha-e", "main"),
    ]
    .iter()
    .map(|(name, library)| ((*name).to_owned(), (*library).to_owned()))
    .collect();
    assert_eq!(kept, expected);
    let served = found
        .candidates
        .iter()
        .filter(|candidate| index.is_served(candidate.skill))
        .count();
    assert_eq!(served, 5);
}

#[test]
fn not_when_text_is_never_searched() {
    let mut fenced = SkillEntry::new("road-safety", "main");
    fenced.description = "How to cross a street.".to_owned();
    fenced.card = fenced.description.clone();
    fenced.when_to_use = "Use when you walk to work.".to_owned();
    let mut metadata = SkillMetadata::new(Kind::Reference, "testing");
    metadata.not_when = Some("A zebra at the zoo.".to_owned());
    metadata.intents = vec!["cross a busy street".to_owned()];
    fenced.metadata = Some(metadata);
    let index = Index {
        skills: vec![fenced],
    };

    let found = lookup_c(&index, &needs(&["zebra"])).expect("lookup C");

    assert_eq!(found.candidates, []);
}
