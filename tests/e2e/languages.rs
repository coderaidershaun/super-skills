//! The language rule (D7) over the embedded library: a Rust task gets the Rust files, each after the `open_when` item that names its skill,
//! and a Python, Go or C# task gets no file and no skill of a language, and the gap line of its language.

use std::collections::BTreeMap;

use serde_json::{Value, json};
use super_skills_client::Server;

use crate::support::{answer, describe_all, skill_names, start_server, temp_home};

/// Languages that no skill of the library holds text for.
const UNCOVERED: [&str; 3] = ["python", "go", "csharp"];

/// Forms that together find every skill that a code task can be given: each activity, touches
/// term, quality and artefact, each in its own form, as an orchestrator sends one form a task.
fn forms(language: &str) -> Vec<Value> {
    let facts = json!({ "writes_code": true, "languages": [language], "latency_scale": "ns_us" });
    let mut forms = Vec::new();
    let activities = [
        "build", "fix", "refactor", "design", "review", "audit", "test", "document",
    ];
    for activity in activities {
        forms.push(json!({ "id": activity, "facts": facts, "activity": activity }));
    }
    let touches = [
        "system-boundary",
        "file-layout",
        "dependencies",
        "outside-input",
        "long-running",
        "retry",
        "unproven-approach",
        "legacy-code",
        "architecture",
        "trade-offs",
        "sub-agent",
        "threads",
        "allocation",
    ];
    forms.push(json!({ "id": "touches", "facts": facts, "touches": touches }));
    forms.push(
        json!({ "id": "qualities", "facts": facts, "must_have": ["latency", "readability"] }),
    );
    let artefacts = [
        "unit-test",
        "contract-test",
        "fitness-test",
        "integration-test",
        "diagram",
        "plan",
        "instructions",
        "brief",
    ];
    forms.push(json!({ "id": "artefacts", "facts": facts, "artefacts": artefacts }));
    forms
}

/// The one result of `form`, on one page that holds every item.
async fn result_of(server: &Server, form: &Value) -> Value {
    let arguments = json!({ "requests": [form], "limit": 50, "token_budget": 1_000_000 });
    let found = answer(server, "search", arguments).await;
    let result = found["results"][0].clone();
    assert_eq!(result["more"], 0, "one page holds every item of {form}");
    result
}

fn items(result: &Value) -> &Vec<Value> {
    result["items"].as_array().expect("`items` is a list")
}

fn open_when(item: &Value) -> Vec<Value> {
    item["open_when"].as_array().cloned().unwrap_or_default()
}

/// The `{skill, file, when}` items that follow a declared `open_when` item that names `skill`
/// and no file: one for each file of that skill with the role `language` and `language`, in
/// path order.
fn language_items(
    details: &BTreeMap<String, Value>,
    skill: &str,
    when: &Value,
    language: &str,
) -> Vec<Value> {
    let mut paths: Vec<&str> = details[skill]["files"]
        .as_array()
        .expect("`files` is a list")
        .iter()
        .filter(|file| file["role"] == "language" && file["language"] == language)
        .map(|file| file["path"].as_str().expect("a path"))
        .collect();
    paths.sort_unstable();
    paths
        .into_iter()
        .map(|path| json!({ "skill": skill, "file": path, "when": when }))
        .collect()
}

/// The declared `open_when` items of `skill`, each that names a skill and no file followed by
/// the language items of that skill.
fn expanded_open_when(
    details: &BTreeMap<String, Value>,
    skill: &str,
    language: &str,
) -> Vec<Value> {
    let declared = details[skill]["relations"]["open_when"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    let mut expanded = Vec::new();
    for item in declared {
        let names_a_whole_skill = item.get("file").is_none();
        let target = item["skill"].as_str().map(str::to_owned);
        let when = item["when"].clone();
        expanded.push(item);
        if let (Some(target), true) = (target, names_a_whole_skill) {
            expanded.extend(language_items(details, &target, &when, language));
        }
    }
    expanded
}

/// Whether `skill` names a language in its claims or its scope, which makes it a skill of
/// that language.
fn names_a_language(detail: &Value) -> bool {
    detail["claims"]["facts"].get("languages").is_some()
        || detail["scope"].get("languages").is_some()
}

/// The language of the file `path` of `skill`, if it has one.
fn language_of_file<'a>(
    details: &'a BTreeMap<String, Value>,
    skill: &str,
    path: &str,
) -> Option<&'a str> {
    details[skill]["files"]
        .as_array()
        .expect("`files` is a list")
        .iter()
        .find(|file| file["path"] == path)
        .and_then(|file| file["language"].as_str())
}

#[tokio::test]
async fn a_rust_task_gets_rust_md_of_code_essentials_and_the_rust_files_after_each_open_when_item()
{
    let home = temp_home();
    let server = start_server(home.path(), &[]).await;
    let details = describe_all(&server, &skill_names(&server).await).await;

    let mut expansions = 0;
    for form in forms("rust") {
        let result = result_of(&server, &form).await;
        for item in items(&result) {
            let skill = item["skill"].as_str().expect("a skill");
            let expected = expanded_open_when(&details, skill, "rust");
            let given = open_when(item);
            assert!(
                given.len() >= expected.len() && given[..expected.len()] == expected[..],
                "{skill} in form {}: open_when is {given:#?}, expected to start with {expected:#?}",
                form["id"]
            );
            let topic_files = &given[expected.len()..];
            assert!(
                topic_files.iter().all(|topic| topic.get("skill").is_none()),
                "{skill}: after its declared items only its own topic files follow: {topic_files:#?}"
            );
            expansions += expected
                .iter()
                .filter(|open| open.get("file").is_some())
                .count();
            for file in item["files"].as_array().into_iter().flatten() {
                let language = file.get("language");
                assert!(
                    language.is_none() || language == Some(&json!("rust")),
                    "{skill}: {file}"
                );
            }
            for open in &given {
                let target = open["skill"].as_str().unwrap_or(skill);
                let Some(path) = open["file"].as_str() else {
                    continue;
                };
                let language = language_of_file(&details, target, path);
                assert!(
                    language.is_none() || language == Some("rust"),
                    "{skill} sends a Rust task to {target}/{path}"
                );
            }
        }
        if form["id"] == "build" {
            let essentials = items(&result)
                .iter()
                .find(|item| item["skill"] == "code-essentials-kit")
                .expect("a code task gets code-essentials-kit");
            let rust_file = json!({ "path": "rust.md", "role": "language", "language": "rust" });
            let files = essentials["files"]
                .as_array()
                .expect("code-essentials-kit lists files");
            let paths: Vec<Value> = files
                .iter()
                .map(|file| json!({ "path": file["path"], "role": file["role"], "language": file["language"] }))
                .collect();
            assert_eq!(paths, [rust_file], "{essentials:#}");
        }
    }
    assert!(
        expansions > 0,
        "no form gave an item of a Rust file after an open_when item"
    );
    server.stop().await.expect("stop the server");
}

#[tokio::test]
async fn a_python_go_or_csharp_task_gets_no_language_file_no_language_skill_and_its_gap_line() {
    let home = temp_home();
    let server = start_server(home.path(), &[]).await;
    let details = describe_all(&server, &skill_names(&server).await).await;

    for language in UNCOVERED {
        let gap = json!({
            "need": format!("languages:{language}"),
            "reason": format!("no skill claims the language {language}")
        });
        for form in forms(language) {
            let result = result_of(&server, &form).await;
            let gaps = result["gaps"].as_array().expect("`gaps` is a list");
            assert!(
                gaps.contains(&gap),
                "{language} {}: no gap line {gap} in {gaps:#?}",
                form["id"]
            );
            for item in items(&result) {
                let skill = item["skill"].as_str().expect("a skill");
                assert!(
                    !names_a_language(&details[skill]),
                    "{language}: the skill {skill} of a language was given"
                );
                for file in item["files"].as_array().into_iter().flatten() {
                    assert!(
                        file.get("language").is_none(),
                        "{language}: {skill} gave the file {file}"
                    );
                }
                for open in open_when(item) {
                    let target = open["skill"].as_str().unwrap_or(skill);
                    let Some(path) = open["file"].as_str() else {
                        continue;
                    };
                    let file_language = language_of_file(&details, target, path);
                    assert_eq!(
                        file_language, None,
                        "{language}: {skill} sends the reader to {target}/{path}"
                    );
                }
            }
        }
    }
    server.stop().await.expect("stop the server");
}
