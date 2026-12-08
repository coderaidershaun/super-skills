//! Provides tests of the tool `describe` through the `mcp` door, to support a caller that weighs candidates so that the detail
//! comes in the order asked, stops before its size limit with the rest under `more`, and a wrong name gets near names.

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use tempfile::TempDir;

use crate::{start_server, start_server_over};

const MAX_DESCRIBE_BYTES: usize = 10_000;

/// The detail of each skill a call answered, by name, in the order of the answer.
fn described_names(answer: &Value) -> Vec<&str> {
    answer["skills"]
        .as_array()
        .expect("`skills` is a list")
        .iter()
        .map(|skill| {
            skill["skill"]
                .as_str()
                .expect("each detail names its skill")
        })
        .collect()
}

#[tokio::test]
async fn three_skills_come_back_in_the_order_asked() {
    let asked = ["srv-tdd", "srv-errors", "srv-latency"];
    let server = start_server().await;
    let answer = server
        .call("describe", json!({ "skills": asked }))
        .await
        .expect("describe");
    server.stop().await.expect("stop");

    assert!(!answer.is_error, "{}", answer.text);
    let answer: Value = serde_json::from_str(&answer.text).expect("the text is JSON");
    assert_eq!(described_names(&answer), asked, "{answer}");
    assert_eq!(answer["more"], json!([]), "{answer}");
    let tdd = &answer["skills"][0];
    assert_eq!(tdd["path"], "srv-tdd/SKILL.md", "{tdd}");
    assert_eq!(tdd["layer"], "atom", "{tdd}");
    assert_eq!(answer["skills"][1]["links"], json!([]), "{answer}");
    let paths: Vec<&str> = tdd["files"]
        .as_array()
        .expect("`files` is a list")
        .iter()
        .map(|file| file["path"].as_str().expect("each file has a path"))
        .collect();
    assert_eq!(
        paths,
        [
            "deep-modules.md",
            "interface-design.md",
            "mocking.md",
            "refactoring.md",
            "tests.md"
        ],
        "{tdd}"
    );
    for file in tdd["files"].as_array().into_iter().flatten() {
        assert!(
            file.get("sha256").is_none(),
            "a hash only when asked: {file}"
        );
        assert!(file["words"].as_u64() > Some(0), "{file}");
    }
    assert!(
        !answer.to_string().contains("## Philosophy"),
        "describe answers no text of a skill: {answer}"
    );
}

/// A library in `folder` of 30 skills, each with a long description, whose detail does not fit
/// in one answer of `describe`.
fn wide_library(folder: &Path) -> (PathBuf, Vec<String>) {
    let library = folder.join("wide");
    let names: Vec<String> = (0..30).map(|number| format!("wide-{number:02}")).collect();
    let words = "a long description of what this skill is for ".repeat(8);
    for name in &names {
        let skill = library.join(name);
        fs::create_dir_all(&skill).expect("make the skill folder");
        let text = format!(
            "---\nname: {name}\ndescription: {words}\nwhen_to_use: Use when {words}\n---\n\n# {name}\n"
        );
        fs::write(skill.join("SKILL.md"), text).expect("write SKILL.md");
    }
    (library, names)
}

#[tokio::test]
async fn every_skill_at_once_stops_before_the_limit_and_the_rest_comes_with_more() {
    let libraries = TempDir::new().expect("a temp library folder");
    let (library, every) = wide_library(libraries.path());
    let server = start_server_over(&library).await;
    let mut asked = every.clone();
    let mut described = Vec::new();
    let mut calls = 0;
    while !asked.is_empty() {
        let request = json!({ "skills": asked });
        let answer = server
            .call("describe", request.clone())
            .await
            .expect("describe");
        assert!(!answer.is_error, "{}", answer.text);
        let bytes = answer.text.len();
        assert!(
            bytes <= MAX_DESCRIBE_BYTES,
            "describe {request} answers {bytes} bytes"
        );
        let answer: Value = serde_json::from_str(&answer.text).expect("the text is JSON");
        let names = described_names(&answer);
        assert!(!names.is_empty(), "each call goes on: {answer}");
        described.extend(names.iter().map(|name| (*name).to_owned()));
        let more: Vec<String> =
            serde_json::from_value(answer["more"].clone()).expect("`more` is a list of names");
        assert_eq!(more, asked[names.len()..], "{answer}");
        asked = more;
        calls += 1;
    }
    server.stop().await.expect("stop");

    assert_eq!(described, every);
    assert!(calls > 1, "the whole library must not fit in one answer");
}

#[tokio::test]
async fn keep_hashes_adds_the_sha256_of_the_skill_and_of_each_file() {
    let server = start_server().await;
    let answer = server
        .call(
            "describe",
            json!({ "skills": ["srv-tdd"], "keep_hashes": true }),
        )
        .await
        .expect("describe");
    server.stop().await.expect("stop");

    let answer: Value = serde_json::from_str(&answer.text).expect("the text is JSON");
    let tdd = &answer["skills"][0];
    assert_eq!(tdd["sha256"].as_str().map(str::len), Some(64), "{tdd}");
    for file in tdd["files"].as_array().expect("files") {
        assert_eq!(file["sha256"].as_str().map(str::len), Some(64), "{file}");
    }
}

#[tokio::test]
async fn an_unknown_name_is_refused_with_not_found() {
    let server = start_server().await;
    let answer = server
        .call(
            "describe",
            json!({ "skills": ["srv-tdd", "no-such-skill"] }),
        )
        .await
        .expect("a result, not an MCP error");
    server.stop().await.expect("stop");

    assert!(answer.is_error, "{}", answer.text);
    let refusal: Value = serde_json::from_str(&answer.text).expect("the text is JSON");
    assert_eq!(refusal["code"], "not_found", "{refusal}");
    assert!(
        refusal["message"]
            .as_str()
            .is_some_and(|message| message.contains("no-such-skill")),
        "{refusal}"
    );
}

#[tokio::test]
async fn a_name_near_a_served_name_is_refused_with_the_near_names() {
    let server = start_server().await;
    let answer = server
        .call("describe", json!({ "skills": ["tdd", "srv-erors"] }))
        .await
        .expect("a result, not an MCP error");
    server.stop().await.expect("stop");

    assert!(answer.is_error, "{}", answer.text);
    let refusal: Value = serde_json::from_str(&answer.text).expect("the text is JSON");
    let message = refusal["message"].as_str().expect("a message");
    assert!(message.contains("tdd (did you mean srv-tdd?)"), "{message}");
    assert!(
        message.contains("srv-erors (did you mean srv-errors?)"),
        "{message}"
    );
}
