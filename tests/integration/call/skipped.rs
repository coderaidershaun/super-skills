//! A folder in a library that holds no `SKILL.md` is no skill: the tools leave it out and
//! `head` names it, so that a person sees why a skill is missing.

use std::fs;
use std::os::unix::fs::symlink;
use std::path::Path;

use serde_json::{Value, json};

use super::{Door, fixture};
use crate::call_tool;

fn write_skill(library: &Path, name: &str) {
    fs::create_dir_all(library.join(name)).expect("make the skill folder");
    fs::write(library.join(name).join("SKILL.md"), format!("# {name}\n")).expect("write SKILL.md");
}

fn head_with(server: &Door, include: &[&str]) -> Value {
    let (is_error, head) = server.call("head", &json!({ "include": include }));
    assert!(!is_error, "{head}");
    head
}

fn keys(answer: &Value) -> Vec<&str> {
    let object = answer.as_object().expect("an object");
    object.keys().map(String::as_str).collect()
}

#[test]
fn head_names_each_served_skill_once_in_name_order_after_its_own_shadowing() {
    let temp = tempfile::tempdir().expect("temp folder");
    let first = temp.path().join("first");
    let second = temp.path().join("second");
    // `alpha-b/SKILL.md` sorts before `alpha/SKILL.md` as a path, and after it as a name.
    for name in ["alpha-b", "alpha", "zeta"] {
        write_skill(&first, name);
    }
    for name in ["alpha", "beta"] {
        write_skill(&second, name);
    }
    let server = Door::over(&[&first, &second]);
    let plain = server.head();

    let with_names = head_with(&server, &["names"]);

    assert_eq!(
        with_names["names"],
        json!(["alpha", "alpha-b", "beta", "zeta"])
    );
    assert_eq!(with_names["skills"], 4);
    assert_eq!(
        keys(&with_names),
        [
            "protocol",
            "library",
            "version",
            "skills",
            "vocabulary",
            "engine",
            "names"
        ]
    );
    for field in keys(&plain) {
        assert_eq!(with_names[field], plain[field], "{field}");
    }
}

#[test]
fn head_names_a_skipped_folder_once_and_the_door_prints_no_warning() {
    let temp = tempfile::tempdir().expect("temp folder");
    let root = temp.path().canonicalize().expect("the temp folder");
    let (first, second, outside) = (root.join("first"), root.join("second"), root.join("out"));
    write_skill(&first, "good");
    write_skill(&second, "other");
    fs::create_dir_all(&outside).expect("a folder outside the libraries");
    fs::write(outside.join("real.md"), "# Elsewhere\n").expect("a file outside");
    // Folders with a skill's name and no SKILL.md of their own.
    for skipped in [
        first.join("empty"),
        second.join("empty"),
        second.join("zeta"),
    ] {
        fs::create_dir_all(&skipped).expect("make the folder");
        fs::write(skipped.join("README.md"), "No skill here.\n").expect("write a file");
    }
    fs::create_dir_all(first.join("link-file")).expect("make the folder");
    symlink(outside.join("real.md"), first.join("link-file/SKILL.md")).expect("link a file");
    // Entries that were never skill folders, so nothing names them.
    fs::create_dir_all(first.join(".hidden")).expect("a hidden folder");
    fs::create_dir_all(first.join("Not_A_Skill")).expect("a folder with another kind of name");
    fs::write(first.join("notes"), "a file\n").expect("a file with a skill's name");
    symlink(&outside, first.join("linked")).expect("link a folder");

    let server = Door::over(&[&first, &second]);
    let head = head_with(&server, &["skipped"]);

    assert_eq!(head["skipped"], json!(["empty", "link-file", "zeta"]));
    assert_eq!(head["skills"], 2);
    let output = call_tool(
        "search",
        &[&first, &second],
        r#"{"requests":[{"id":"T1"}]}"#,
    );
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
}

#[test]
fn a_library_with_no_such_folder_gives_an_empty_list() {
    let door = Door::over(&[&fixture("lib-b")]);

    assert_eq!(head_with(&door, &["skipped"])["skipped"], json!([]));
}

#[test]
fn head_answers_the_parts_in_one_order_and_refuses_a_part_it_does_not_know() {
    let server = Door::over(&[&fixture("lib-a")]);

    let all = head_with(&server, &["tree", "skipped", "names", "vocabulary"]);

    assert_eq!(
        keys(&all),
        [
            "protocol",
            "library",
            "version",
            "skills",
            "vocabulary",
            "engine",
            "terms",
            "names",
            "skipped",
            "tree"
        ]
    );
    assert_eq!(all["names"], json!(["alpha", "beta"]));
    assert_eq!(all["skipped"], json!(["not-a-skill"]));

    let (is_error, refusal) = server.call("head", &json!({ "include": ["names", "folders"] }));
    assert!(is_error, "{refusal}");
    assert_eq!(
        refusal,
        json!({ "code": "bad_arguments",
                "message": "`include` may hold only \"vocabulary\", \"names\", \"skipped\" and \"tree\", got \"folders\"" })
    );
}
