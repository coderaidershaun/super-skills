//! The `call` door answers the search with a budget and with every hash, and answers a refusal
//! with its code.

use std::fs;
use std::os::unix::fs::PermissionsExt;

use serde_json::{Value, json};

use super::answer::{go_service, main_library, run_search, rust_loop};
use crate::call::{Door, copy_tree};

#[test]
fn door_answers_with_a_budget_and_every_hash() {
    let door = Door::over(&[&main_library()]);

    for arguments in [
        json!({ "requests": [rust_loop(), go_service()] }),
        json!({ "requests": [rust_loop(), go_service()], "token_budget": 300 }),
        json!({ "requests": [rust_loop()], "token_budget": 300, "keep_hashes": true }),
        json!({ "requests": [rust_loop()], "token_budget": 40, "keep_hashes": false }),
    ] {
        let (is_error, text) = door.call_text("search", &arguments);

        assert!(!is_error, "{arguments}: {text}");
    }
    let tight = json!({ "requests": [rust_loop()], "token_budget": 40 });
    let (_, answer) = door.call("search", &tight);
    assert_eq!(answer["results"][0]["over_budget"], true);
}

#[test]
fn door_refuses_a_bad_cursor_and_a_bad_form_and_answers_the_version_of_head() {
    let door = Door::over(&[&main_library()]);
    let arguments = json!({ "requests": [rust_loop(), go_service()] });
    let garbled = json!({ "requests": [rust_loop()], "cursor": "eyJvIjoxMH0" });
    let not_a_form = json!({ "requests": [{ "id": ["T1"] }] });

    let (_, answer) = door.call("search", &arguments);
    let (garbled_is_error, garbled) = door.call("search", &garbled);
    let (bad_is_error, bad) = door.call("search", &not_a_form);

    assert!(garbled_is_error);
    assert_eq!(garbled["code"], "bad_cursor");
    assert!(bad_is_error);
    assert_eq!(bad["code"], "bad_arguments");
    assert_eq!(answer["index_version"], door.head()["version"]);
}

// The cost of a keyword query grows far faster than its words, so a pasted task description must not reach it.
#[test]
fn a_need_or_a_term_of_more_than_30_words_is_refused() {
    let search = |field: &str, words: usize| {
        let text = vec!["word"; words].join("-");
        let value = if field == "activity" {
            format!(r#""{text}""#)
        } else {
            format!(r#"["{text}"]"#)
        };
        let arguments = format!(r#"{{"requests":[{{"id":"ok"}},{{"id":"t","{field}":{value}}}]}}"#);
        run_search(&[main_library()], &arguments)
    };

    for field in ["needs", "activity", "touches", "must_have", "artefacts"] {
        assert_eq!(search(field, 30).status.code(), Some(0), "{field}");
        let refused = search(field, 31);
        let refusal = String::from_utf8_lossy(&refused.stdout);
        assert_eq!(refused.status.code(), Some(1), "{field}: {refusal}");
        assert!(
            refusal.starts_with(r#"{"code":"bad_arguments""#),
            "{field}: {refusal}"
        );
    }
}

#[test]
fn unreadable_skill_file_gives_unreadable() {
    let temp = tempfile::tempdir().expect("temp folder");
    let copy = temp.path().join("skills-search");
    copy_tree(&main_library(), &copy);
    let skill_file = copy.join("fx-test-first/SKILL.md");
    fs::set_permissions(&skill_file, fs::Permissions::from_mode(0o000)).expect("chmod 000");
    if fs::read(&skill_file).is_ok() {
        eprintln!("this user can read a file of mode 000, so the test asserts nothing");
        return;
    }

    let output = run_search(
        std::slice::from_ref(&copy),
        &json!({ "requests": [rust_loop()] }).to_string(),
    );

    fs::set_permissions(&skill_file, fs::Permissions::from_mode(0o644)).expect("chmod back");
    assert_eq!(output.status.code(), Some(1));
    let refusal: Value = serde_json::from_slice(&output.stdout).expect("JSON");
    assert_eq!(refusal["code"], "unreadable");
    let message = refusal["message"].as_str().expect("message");
    assert!(message.contains("fx-test-first"), "{message}");
}

// A refusal that names no path leaves the person to guess which of many files to look at.
#[test]
fn unreadable_folder_of_a_skill_is_named_with_the_reason_by_head_and_by_search() {
    let temp = tempfile::tempdir().expect("temp folder");
    let copy = temp.path().join("skills-search");
    copy_tree(&main_library(), &copy);
    let locked = copy.join("fx-test-first/locked");
    fs::create_dir(&locked).expect("make folder");
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o000)).expect("chmod 000");
    if fs::read_dir(&locked).is_ok() {
        eprintln!("this user can list a folder of mode 000, so the test asserts nothing");
        return;
    }
    let door = Door::over(&[&copy]);

    let head = door.call("head", &json!({}));
    let search = door.call("search", &json!({ "requests": [rust_loop()] }));

    fs::set_permissions(&locked, fs::Permissions::from_mode(0o755)).expect("chmod back");
    for (is_error, refusal) in [head, search] {
        assert!(is_error, "{refusal}");
        assert_eq!(refusal["code"], "unreadable");
        let message = refusal["message"].as_str().expect("message");
        assert!(message.contains("fx-test-first/locked"), "{message}");
        assert!(message.contains("denied"), "{message}");
    }
}
