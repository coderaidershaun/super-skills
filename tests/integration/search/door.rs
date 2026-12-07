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
