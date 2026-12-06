//! `head`: the version rule, the vocabulary and the embedded library.

use std::fs;
use std::path::Path;
use std::process::Command;

use serde_json::{Value, json};

use super::{Door, copy_tree, fixture};

fn head_of(library: &Path) -> Value {
    Door::over(&[library]).head()
}

#[test]
fn the_version_is_known_for_a_fixed_folder() {
    // sha256 of "alpha/SKILL.md\t<hash>\nalpha/sub/note.md\t<hash>\nbeta/SKILL.md\t<hash>\nvocabulary\t2\n"
    let mut preimage = String::new();
    for path in ["alpha/SKILL.md", "alpha/sub/note.md", "beta/SKILL.md"] {
        let bytes = fs::read(fixture("lib-a").join(path)).unwrap();
        preimage += &format!("{path}\t{}\n", super::sha256_hex(&bytes));
    }
    preimage += "vocabulary\t2\n";

    assert_eq!(
        head_of(&fixture("lib-a"))["version"],
        format!("sha256:{}", super::sha256_hex(preimage.as_bytes()))
    );
}

#[test]
fn with_no_library_the_embedded_one_loads() {
    let output = Command::new(env!("CARGO_BIN_EXE_super-skills"))
        .args(["call", "head"])
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let head: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(head["library"], "super-skills");
    assert_eq!(head["vocabulary"], "2");
    assert!(head["skills"].is_u64(), "{head}");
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
fn a_vocabulary_file_beside_the_library_is_not_read() {
    for beside in [
        r#"{"version":"1","terms":[]}"#,
        "{ not json",
        r#"{"version":1}"#,
    ] {
        let temp = tempfile::tempdir().unwrap();
        let library = temp.path().join("lib");
        copy_tree(&fixture("lib-a"), &library);
        let without = head_of(&library);
        fs::create_dir_all(temp.path().join("vocab")).unwrap();
        fs::write(temp.path().join("vocab/terms.json"), beside).unwrap();

        let with = head_of(&library);

        assert_eq!(with["vocabulary"], "2", "{beside}");
        assert_eq!(with, without, "{beside}");
    }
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
