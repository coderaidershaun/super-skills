//! What the `call` door does with a call it cannot answer: a refusal is one `{code, message}`
//! line with exit 1, and wrong use of the command is one error line on stderr with exit 2.

use std::process::Command;

use serde_json::json;

use super::{Door, fixture};
use crate::call_tool;

#[test]
fn a_library_folder_that_does_not_exist_is_wrong_use_with_one_error_line() {
    let temp = tempfile::tempdir().unwrap();
    let output = call_tool("head", &[&temp.path().join("nope")], "{}");

    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert_eq!(stderr.lines().count(), 1, "{stderr}");
    assert!(stderr.starts_with("error: "), "{stderr}");
}

#[test]
fn only_with_no_library_is_wrong_use() {
    let output = call_tool("head", &[], "{}");

    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
}

#[test]
fn call_with_no_tool_is_wrong_use() {
    let output = Command::new(env!("CARGO_BIN_EXE_super-skills"))
        .arg("call")
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
}

#[test]
fn a_name_that_is_no_tool_is_refused_as_unknown_tool() {
    let door = Door::over(&[&fixture("lib-a")]);

    let (is_error, refusal) = door.call("nope", &json!({}));

    assert!(is_error);
    assert_eq!(
        refusal,
        json!({ "code": "unknown_tool", "message": "no tool nope" })
    );
}

#[test]
fn empty_stdin_is_an_empty_object_of_arguments() {
    let output = call_tool("head", &[&fixture("lib-a")], "");
    let with_braces = call_tool("head", &[&fixture("lib-a")], "{}");

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(output.stdout, with_braces.stdout);
}

#[test]
fn stdin_that_is_not_json_is_refused_as_bad_arguments() {
    let output = call_tool("search", &[&fixture("lib-a")], "{ not json");

    assert_eq!(output.status.code(), Some(1));
    let refusal: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(refusal["code"], "bad_arguments");
}
