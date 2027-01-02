//! The labeled set of the keyword search: each phrase that a skill of the embedded library writes to be found by: the quoted phrases of its `when_to_use`, its `intents`, and the `when` of each of its files.
//! Each phrase, sent as one need, should find the skill that wrote it, so a change of the search that loses phrases fails here.

use std::io::Write;
use std::path::Path;
use std::process::Stdio;

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::support::{command, temp_home};

/// The most phrases whose skill may stand anywhere but first in the answer; none may miss its skill.
/// Lower the number when a change of the search improves it, and never raise it to make a change of
/// the search pass. Raise it only when the library gains a phrase that cannot find its skill first,
/// such as a `when` line that two skills share.
const MAX_NOT_FIRST: usize = 7;

/// The fewest phrases that make the count mean something.
const MIN_PHRASES: usize = 100;

#[derive(Deserialize)]
struct Head {
    names: Vec<String>,
}

#[derive(Serialize)]
struct DescribeArguments<'a> {
    skills: &'a [String],
}

#[derive(Deserialize)]
struct Described {
    skills: Vec<Detail>,
    more: Vec<String>,
}

#[derive(Deserialize)]
struct Detail {
    skill: String,
    when_to_use: String,
    #[serde(default)]
    intents: Vec<String>,
    files: Vec<File>,
}

#[derive(Deserialize)]
struct File {
    when: Option<String>,
}

#[derive(Serialize)]
struct SearchArguments<'a> {
    requests: Vec<Form<'a>>,
}

#[derive(Serialize)]
struct Form<'a> {
    id: String,
    needs: [&'a str; 1],
}

#[derive(Deserialize)]
struct Found {
    results: Vec<FoundForm>,
}

#[derive(Deserialize)]
struct FoundForm {
    items: Vec<Item>,
}

#[derive(Deserialize)]
struct Item {
    skill: String,
    tier: String,
    confirm: Option<String>,
}

/// The answer of one run of `super-skills call <tool>` over the embedded library, with `arguments` on stdin.
fn call<T: DeserializeOwned>(home: &Path, tool: &str, arguments: &str) -> T {
    let mut child = command(home, &["call", tool])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("start super-skills call");
    let mut stdin = child.stdin.take().expect("stdin was set to piped");
    stdin
        .write_all(arguments.as_bytes())
        .expect("write the arguments");
    drop(stdin);
    let output = child.wait_with_output().expect("run super-skills call");
    serde_json::from_slice(&output.stdout).unwrap_or_else(|error| {
        let answer = String::from_utf8_lossy(&output.stdout);
        panic!("{tool} gave no answer of the expected form: {error}: {answer}")
    })
}

/// Each quoted phrase of the `when_to_use` of each served skill, each of its `intents` and the `when` of each of its files, as `(skill, phrase)`.
fn labeled_phrases(home: &Path) -> Vec<(String, String)> {
    let head: Head = call(home, "head", r#"{"include":["names"]}"#);
    let mut labeled = Vec::new();
    let mut left = head.names;
    while !left.is_empty() {
        let arguments = serde_json::to_string(&DescribeArguments { skills: &left });
        let described: Described = call(home, "describe", &arguments.expect("names are JSON"));
        for detail in described.skills {
            let quoted = detail.when_to_use.split('"').skip(1).step_by(2);
            let whens = detail.files.into_iter().filter_map(|file| file.when);
            let phrases = quoted.map(str::to_owned).chain(detail.intents).chain(whens);
            labeled.extend(phrases.map(|phrase| (detail.skill.clone(), phrase)));
        }
        left = described.more;
    }
    labeled
}

#[test]
fn readability_respects_whether_the_task_writes_code() {
    let home = temp_home();
    let found: Found = call(
        home.path(),
        "search",
        r#"{"requests":[
        {"id":"doc","activity":"document","facts":{"writes_code":false},"must_have":["readability"]},
        {"id":"unknown","activity":"document","must_have":["readability"]},
        {"id":"code","activity":"document","facts":{"writes_code":true},"must_have":["readability"]}
    ]}"#,
    );
    let [doc, unknown, code] = &found.results[..] else {
        panic!("expected one result for each of the three forms");
    };
    let kit = "code-essentials-kit";
    assert_eq!(doc.items[0].skill, "write-clearly");
    assert!(doc.items.iter().all(|item| item.skill != kit));
    let pending = unknown
        .items
        .iter()
        .find(|item| item.skill == kit)
        .expect("kit");
    assert_eq!(pending.tier, "B");
    assert!(
        pending
            .confirm
            .as_deref()
            .is_some_and(|q| q.contains("writes_code"))
    );
    assert_eq!(code.items[0].skill, kit);
    assert_eq!(code.items[0].tier, "A");
    assert!(code.items[0].confirm.is_none());
}

#[test]
fn each_phrase_that_a_skill_writes_to_be_found_by_finds_that_skill() {
    let home = temp_home();
    let labeled = labeled_phrases(home.path());
    assert!(
        labeled.len() >= MIN_PHRASES,
        "the library quotes only {} phrases",
        labeled.len()
    );

    let forms = labeled.iter().enumerate().map(|(id, (_, phrase))| Form {
        id: id.to_string(),
        needs: [phrase],
    });
    let arguments = serde_json::to_string(&SearchArguments {
        requests: forms.collect(),
    });
    let found: Found = call(home.path(), "search", &arguments.expect("phrases are JSON"));
    assert_eq!(found.results.len(), labeled.len(), "one result per phrase");

    let mut missed = Vec::new();
    let mut not_first = Vec::new();
    for ((skill, phrase), result) in labeled.iter().zip(&found.results) {
        let place = result.items.iter().position(|item| item.skill == *skill);
        let line = format!("{skill}: \"{phrase}\"");
        match place {
            Some(0) => {}
            Some(_) => not_first.push(line),
            None => {
                not_first.push(line.clone());
                missed.push(line);
            }
        }
    }
    assert!(
        missed.is_empty(),
        "{} of {} phrases do not find their skill:\n{}",
        missed.len(),
        labeled.len(),
        missed.join("\n")
    );
    assert!(
        not_first.len() <= MAX_NOT_FIRST,
        "{} of {} phrases do not find their skill first, more than {MAX_NOT_FIRST}:\n{}",
        not_first.len(),
        labeled.len(),
        not_first.join("\n")
    );
}
