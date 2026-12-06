//! Languages over a library with language files: a language is covered when a served skill
//! names it in its claims, its scope or a file, and an `open_when` item that names a skill
//! is followed by that skill's language files for the languages of the form.

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use super::answer::result;

fn languages_library() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/skills-languages")
}

fn code_in(language: &str) -> Value {
    result(
        &[languages_library()],
        &json!({ "requests": [{ "id": "L",
                                "facts": { "writes_code": true, "languages": [language] } }] }),
    )
}

fn digest(result: &Value) -> &Value {
    let items = result["items"].as_array().expect("items");
    let found = items.iter().find(|item| item["skill"] == "code-essentials");
    found.expect("the digest is an item")
}

const ERRORS_WHEN: &str = "you design error types or error messages";

#[test]
fn rust_gets_the_rust_file_of_the_digest_and_each_rust_file_after_its_open_when_item() {
    let rust = code_in("rust");

    let digest = digest(&rust);
    assert_eq!(
        digest["files"],
        json!([{ "path": "rust.md", "role": "language", "language": "rust",
                 "sha256": digest["files"][0]["sha256"] }])
    );
    assert_eq!(
        digest["open_when"],
        json!([
            { "skill": "code-error-writing", "when": ERRORS_WHEN },
            { "skill": "code-error-writing", "file": "rust-anyhow.md", "when": ERRORS_WHEN },
            { "skill": "code-error-writing", "file": "rust.md", "when": ERRORS_WHEN },
        ])
    );
    assert_eq!(rust["gaps"], json!([]));
}

#[test]
fn python_gets_no_language_file_and_the_gap_line() {
    let python = code_in("python");

    let digest = digest(&python);
    assert!(digest.get("files").is_none(), "{digest}");
    assert_eq!(
        digest["open_when"],
        json!([{ "skill": "code-error-writing", "when": ERRORS_WHEN }])
    );
    assert_eq!(
        python["gaps"],
        json!([{ "need": "languages:python", "reason": "no skill claims the language python" }])
    );
}

#[test]
fn a_language_named_only_by_a_file_or_a_scope_is_covered() {
    let ts = code_in("ts");
    let go = code_in("go");

    assert_eq!(ts["gaps"], json!([]));
    assert_eq!(
        digest(&ts)["open_when"],
        json!([
            { "skill": "code-error-writing", "when": ERRORS_WHEN },
            { "skill": "code-error-writing", "file": "ts.md", "when": ERRORS_WHEN },
        ])
    );
    assert_eq!(go["gaps"], json!([]));
}
