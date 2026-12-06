//! `head` with `include: ["vocabulary"]` adds the terms of the vocabulary that the binary holds,
//! and without it answers exactly the text it answered before the argument was read.

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::call::{Door, copy_tree, fixture};
use crate::call_tool;

const EMBEDDED_TERMS: &str = include_str!("../../vocab/terms.json");

/// The raw text of the `head` answer, so two answers compare byte for byte.
fn head_text(server: &Door, arguments: &Value) -> String {
    let (is_error, text) = server.call_text("head", arguments);
    assert!(!is_error, "{text}");
    text
}

fn started(libraries: &[&Path]) -> Door {
    Door::over(libraries)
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
fn the_served_vocabulary_answers_its_terms_with_their_about_and_the_same_version() {
    let server = started(&[&frozen_library()]);
    let plain: Value = serde_json::from_str(&head_text(&server, &json!({}))).unwrap();
    let with: Value =
        serde_json::from_str(&head_text(&server, &json!({ "include": ["vocabulary"] }))).unwrap();

    assert_eq!(
        the_plain_fields(&with),
        plain,
        "version and the rest unchanged"
    );
    assert_eq!(with["terms"], groups(EMBEDDED_TERMS));
    let kinds = &with["terms"]["kinds"];
    assert_eq!(kinds["request"], "kinds");
    assert_eq!(kinds["terms"][0]["term"], "rule");
    assert_eq!(
        kinds["terms"][0]["about"],
        "Standards for how a type of work must be done."
    );
    for group in [
        "kinds",
        "categories",
        "facts",
        "scope_keys",
        "activities",
        "touches",
        "qualities",
        "artefacts",
    ] {
        assert!(with["terms"][group]["terms"].is_array(), "group {group}");
    }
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

    let server = started(&[&library]);
    let plain: Value = serde_json::from_str(&head_text(&server, &json!({}))).unwrap();
    let with: Value =
        serde_json::from_str(&head_text(&server, &json!({ "include": ["vocabulary"] }))).unwrap();

    assert_eq!(the_plain_fields(&with), plain);
    assert_eq!(with["vocabulary"], "2");
    assert_eq!(with["terms"], groups(EMBEDDED_TERMS));
    assert_eq!(
        plain["version"],
        started(&[&fixture("lib-a")]).head()["version"]
    );
}

#[test]
fn a_folder_library_with_no_vocabulary_beside_it_answers_the_terms_of_the_binary() {
    let server = started(&[&fixture("lib-a")]);
    let with: Value =
        serde_json::from_str(&head_text(&server, &json!({ "include": ["vocabulary"] }))).unwrap();

    assert_eq!(with["vocabulary"], "2");
    assert_eq!(with["terms"], groups(EMBEDDED_TERMS));
}

// Callers compare `head` answers, so an answer without the argument must not
// change by one byte.
#[test]
fn without_include_the_answer_is_byte_for_byte_the_answer_of_no_arguments() {
    for libraries in [vec![frozen_library()], vec![fixture("lib-a")]] {
        let paths: Vec<&Path> = libraries.iter().map(PathBuf::as_path).collect();
        let server = started(&paths);
        let bare = head_text(&server, &json!({}));
        assert_eq!(head_text(&server, &json!({ "include": [] })), bare);
        assert_eq!(head_text(&server, &json!({ "include": null })), bare);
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

#[test]
fn an_unknown_include_is_refused_with_its_name() {
    let server = started(&[&fixture("lib-a")]);
    let (is_error, value) = server.call("head", &json!({ "include": ["skills"] }));
    assert!(is_error, "{value}");
    assert_eq!(value["code"], "bad_arguments");
    assert!(
        value["message"].as_str().unwrap().contains("\"skills\""),
        "{value}"
    );

    let (is_error, value) = server.call("head", &json!({ "include": "vocabulary" }));
    assert!(is_error, "{value}");
    assert_eq!(value["code"], "bad_arguments");
}
