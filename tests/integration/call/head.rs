//! Provides tests of `head` through the `call` door, to support callers that compare answers so that hidden files change
//! no version, the tree and vocabulary are right, and an answer without `include` is byte for byte that of no arguments.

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

/// The library of the server tests: 7 skills with files in subfolders of none.
fn server_library() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/skills-server")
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
fn hidden_files_and_folders_change_neither_the_version_nor_the_count() {
    let served = server_library();
    let before = head_of(&served);
    let temp = tempfile::tempdir().unwrap();
    let library = temp.path().join("library");
    copy_tree(&served, &library);
    fs::write(library.join("srv-tdd/.DS_Store"), "junk").unwrap();
    fs::create_dir_all(library.join(".hidden-skill")).unwrap();
    fs::write(library.join(".hidden-skill/SKILL.md"), "hidden").unwrap();

    let copy = head_of(&library);

    assert_eq!(before["skills"], 7);
    assert_eq!(copy["version"], before["version"]);
    assert_eq!(copy["skills"], before["skills"]);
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
fn head_with_tree_lists_the_skills_of_each_category_and_leaves_out_a_skill_with_none() {
    let library = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/skills-search");
    let (is_error, head) = Door::over(&[&library]).call("head", &json!({ "include": ["tree"] }));

    assert!(!is_error, "{head}");
    let tree = head["tree"].as_object().expect("the tree is a map");
    let names: serde_json::Map<String, Value> = tree
        .iter()
        .map(|(category, skills)| {
            let skills = skills.as_array().expect("a list of skills");
            let names = skills.iter().map(|skill| skill["skill"].clone()).collect();
            (category.clone(), Value::Array(names))
        })
        .collect();
    assert_eq!(
        Value::Object(names),
        json!({
            "coding-standards": ["fx-coding-rules", "fx-failure-policy", "fx-gap-ts", "fx-ts-errors"],
            "design": ["fx-design-sketch", "fx-validation-plan"],
            "diagrams": ["fx-diagrams", "fx-old-diagrams"],
            "performance": ["fx-latency"],
            "testing": ["fx-debugging", "fx-proptest", "fx-test-doubles", "fx-test-first", "fx-unit-tests"]
        })
    );
    assert_eq!(head["skills"], 15, "fx-release-notes has no category");
    assert_eq!(
        tree["design"][0],
        json!({ "skill": "fx-design-sketch", "layer": "molecule",
                "card": "Design sketch before code, with boxes, arrows and one named pattern." })
    );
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
    assert_eq!(with["vocabulary"], "3");
    assert_eq!(with["terms"], groups(EMBEDDED_TERMS));
    assert_eq!(plain["version"], head_of(&fixture("lib-a"))["version"]);
}

// Callers compare `head` answers, so an answer without the argument must not
// change by one byte.
#[test]
fn without_include_the_answer_is_byte_for_byte_the_answer_of_no_arguments() {
    for libraries in [vec![server_library()], vec![fixture("lib-a")]] {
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
