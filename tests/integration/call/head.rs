//! `head`: the version of the frozen fixture, the engine, the tree, the vocabulary the binary holds
//! whatever lies beside a library, and an answer without `include` byte for byte that of no arguments.

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use super::{Door, copy_tree, fixture};
use crate::call_tool;

const EMBEDDED_TERMS: &str = include_str!("../../../vocab/terms.json");

fn head_of(library: &Path) -> Value {
    Door::over(&[library]).head()
}

/// The raw text of the `head` answer, so two answers compare byte for byte.
fn head_text(door: &Door, arguments: &Value) -> String {
    let (is_error, text) = door.call_text("head", arguments);
    assert!(!is_error, "{text}");
    text
}

fn frozen_library() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/rex-0.18.0/library")
}

/// The groups of a `terms.json`: each top-level entry that is an object.
fn groups(terms_json: &str) -> Value {
    let terms: Value = serde_json::from_str(terms_json).unwrap();
    let groups: serde_json::Map<String, Value> = terms
        .as_object()
        .unwrap()
        .iter()
        .filter(|(_, value)| value.is_object())
        .map(|(key, value)| (key.clone(), value.clone()))
        .collect();
    Value::Object(groups)
}

fn the_plain_fields(head: &Value) -> Value {
    let mut head = head.clone();
    head.as_object_mut().unwrap().remove("terms");
    head
}

#[test]
fn the_frozen_fixture_has_the_version_of_rex_and_hidden_files_change_nothing() {
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/rex-0.18.0");
    let frozen = head_of(&fixture.join("library"));
    let temp = tempfile::tempdir().unwrap();
    let library = temp.path().join("library");
    copy_tree(&fixture.join("library"), &library);
    copy_tree(&fixture.join("vocab"), &temp.path().join("vocab"));
    fs::write(library.join("rex-code-tdd/.DS_Store"), "junk").unwrap();
    fs::create_dir_all(library.join(".hidden-skill")).unwrap();
    fs::write(library.join(".hidden-skill/SKILL.md"), "hidden").unwrap();

    let copy = head_of(&library);

    let version = frozen["version"].as_str().unwrap();
    assert!(version.starts_with("sha256:aee454f5"), "{version}");
    assert_eq!(frozen["skills"], 25);
    assert_eq!(copy["version"], frozen["version"]);
    assert_eq!(copy["skills"], frozen["skills"]);
}

#[test]
fn head_answers_protocol_skills_2_and_the_engine_that_answers() {
    let head = head_of(&fixture("lib-a"));

    assert_eq!(head["protocol"], "skills/2");
    assert_eq!(
        head["engine"],
        format!(
            "super-skills/{} sqlite/{}",
            env!("CARGO_PKG_VERSION"),
            rusqlite::version()
        )
    );
}

#[test]
fn head_with_tree_names_the_skills_of_each_category_and_leaves_out_a_skill_with_none() {
    let library = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/skills-search");
    let (is_error, head) = Door::over(&[&library]).call("head", &json!({ "include": ["tree"] }));

    assert!(!is_error, "{head}");
    assert_eq!(
        head["tree"],
        json!({
            "coding-standards": ["fx-coding-rules", "fx-failure-policy", "fx-gap-ts", "fx-ts-errors"],
            "design": ["fx-design-sketch", "fx-validation-plan"],
            "diagrams": ["fx-diagrams", "fx-old-diagrams"],
            "performance": ["fx-latency"],
            "testing": ["fx-debugging", "fx-proptest", "fx-test-doubles", "fx-test-first", "fx-unit-tests"]
        })
    );
    assert_eq!(head["skills"], 15, "fx-release-notes has no category");
}

#[test]
fn a_vocabulary_file_beside_a_folder_is_not_read() {
    let temp = tempfile::tempdir().unwrap();
    let library = temp.path().join("lib");
    copy_tree(&fixture("lib-a"), &library);
    let vocabulary = json!({
        "version": "7",
        "about": "A small vocabulary.",
        "kinds": { "header": "kind", "request": "kinds",
                   "terms": [{ "term": "rule", "about": "How work must be done." }] },
        "touches": { "header": "touches", "request": "touches",
                     "terms": [{ "term": "latency", "about": "Time to answer.", "aliases": ["lag"] }] }
    });
    fs::create_dir_all(temp.path().join("vocab")).unwrap();
    fs::write(temp.path().join("vocab/terms.json"), vocabulary.to_string()).unwrap();

    let door = Door::over(&[&library]);
    let plain: Value = serde_json::from_str(&head_text(&door, &json!({}))).unwrap();
    let with: Value =
        serde_json::from_str(&head_text(&door, &json!({ "include": ["vocabulary"] }))).unwrap();

    assert_eq!(the_plain_fields(&with), plain);
    assert_eq!(with["vocabulary"], "2");
    assert_eq!(with["terms"], groups(EMBEDDED_TERMS));
    assert_eq!(plain["version"], head_of(&fixture("lib-a"))["version"]);
}

// Callers compare `head` answers, so an answer without the argument must not
// change by one byte.
#[test]
fn without_include_the_answer_is_byte_for_byte_the_answer_of_no_arguments() {
    for libraries in [vec![frozen_library()], vec![fixture("lib-a")]] {
        let paths: Vec<&Path> = libraries.iter().map(PathBuf::as_path).collect();
        let door = Door::over(&paths);
        let bare = head_text(&door, &json!({}));
        assert_eq!(head_text(&door, &json!({ "include": [] })), bare);
        assert_eq!(head_text(&door, &json!({ "include": null })), bare);
        let no_arguments = call_tool("head", &paths, "");
        assert_eq!(
            String::from_utf8(no_arguments.stdout).unwrap(),
            format!("{bare}\n")
        );
        let fields: Vec<String> = serde_json::from_str::<serde_json::Map<String, Value>>(&bare)
            .unwrap()
            .keys()
            .cloned()
            .collect();
        assert_eq!(
            fields,
            [
                "protocol",
                "library",
                "version",
                "skills",
                "vocabulary",
                "engine"
            ]
        );
    }
}
