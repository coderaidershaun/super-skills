//! Provides tests of what the `call` door does with a call it cannot answer, to support scripts and people at a shell
//! so that a refusal is one `{code, message}` line with exit 1 and wrong use is an `error:` line with exit 2.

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

/// A person who has only the binary learns the tools and where their arguments go from the help.
#[test]
fn call_help_names_each_tool_and_says_the_arguments_go_on_stdin() {
    let output = Command::new(env!("CARGO_BIN_EXE_super-skills"))
        .args(["call", "--help"])
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(0));
    let help = String::from_utf8(output.stdout).unwrap();
    assert!(
        help.contains("Tools: head, search, describe, ingest."),
        "{help}"
    );
    assert!(help.contains("go on stdin"), "{help}");
    assert!(help.contains("| super-skills call search"), "{help}");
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
        json!({ "code": "unknown_tool", "message": "no tool nope; the tools are head, search, \
                  describe, ingest, each with its JSON arguments on stdin" })
    );
}

#[test]
fn describe_refuses_a_list_whose_pending_names_alone_exceed_the_limit() {
    let library = fixture("lib-a");
    let names = serde_json::to_string(&vec!["alpha"; 1300]).expect("names");
    let arguments = format!(r#"{{"skills":{names}}}"#);
    let output = call_tool("describe", &[&library], &arguments);
    assert_eq!(output.status.code(), Some(1));
    #[derive(serde::Deserialize)]
    struct Refusal {
        code: String,
        message: String,
    }
    let refusal: Refusal = serde_json::from_slice(&output.stdout).expect("refusal");
    assert_eq!(refusal.code, "bad_arguments");
    assert!(refusal.message.contains("fewer skills"));
}

#[test]
fn stdin_that_is_not_json_is_refused_as_bad_arguments() {
    let output = call_tool("search", &[&fixture("lib-a")], "{ not json");

    assert_eq!(output.status.code(), Some(1));
    let refusal: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(refusal["code"], "bad_arguments");
}
