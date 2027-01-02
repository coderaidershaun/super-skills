//! `super-skills check` runs the intent check, rule M14, with no option: each intent phrase must
//! find its own skill in the top five among the checked skills and the embedded library.

use std::io::Write;
use std::process::{Command, Output, Stdio};

use serde_json::Value;

use super::{check, copy_folder, repo_root, text_of, write};

/// Five `tide-almanac` skills and `lantern-keeper`, whose phrase "tide almanac" finds
/// the five almanacs first. Every phrase is far from the words of the embedded library, so an
/// edit of the library moves no result of this fixture.
const FIXTURE: &str = "tests/fixtures/skills-check-intents";

const FAILING_PHRASE_FINDING: &str = "tests/fixtures/skills-check-intents/lantern-keeper/SKILL.md: \
    M14: intent \"tide almanac\" does not find this skill in the top 5 of ";

/// The one M14 line of `output`, which must be its only finding.
fn one_m14_line(output: &Output) -> String {
    let stdout = text_of(&output.stdout);
    let findings: Vec<&str> = stdout
        .lines()
        .filter(|line| !line.starts_with("ok "))
        .collect();
    assert_eq!(findings.len(), 1, "one finding, got:\n{stdout}");
    findings[0].to_owned()
}

#[test]
fn the_intent_check_counts_words_as_search_does() {
    let temp = tempfile::tempdir().expect("temp dir");
    let skill = "tide-almanac";
    let source = repo_root().join(FIXTURE).join(skill).join("SKILL.md");
    let text = std::fs::read_to_string(source).expect("read fixture");
    let draft = temp.path().join(skill).join("SKILL.md");
    let words = vec!["tide-almanac"; 15].join(" ");
    write(&draft, &text.replace("open the tide almanac", &words));
    assert!(check(temp.path(), skill).status.success());

    write(
        &draft,
        &text.replace("open the tide almanac", &format!("open {words}")),
    );
    let output = check(temp.path(), skill);
    assert_eq!(output.status.code(), Some(1));
    let line = one_m14_line(&output);
    assert!(
        line.contains("M14:") && line.contains("31 words") && line.contains("30"),
        "{line}"
    );
}

#[test]
fn the_intent_check_indexes_the_when_lines_of_the_checked_files() {
    let temp = tempfile::tempdir().expect("temp dir");
    let skills = temp.path().join("skills");
    copy_folder(&repo_root().join(FIXTURE), &skills);
    let lantern = skills.join("lantern-keeper");
    let path = lantern.join("SKILL.md");
    let header = std::fs::read_to_string(&path).expect("read fixture");
    let files = "  files:
    - { path: east.md, role: topic, when: read the east tide almanac }
    - { path: west.md, role: topic, when: read the west tide almanac }
  intents:";
    write(&path, &header.replace("  intents:", files));
    write(&lantern.join("east.md"), "East tides.\n");
    write(&lantern.join("west.md"), "West tides.\n");

    // The file conditions bring the sixth-place skill into the top five.
    let output = check(temp.path(), "skills");
    assert!(output.status.success(), "{}", text_of(&output.stdout));
}

#[test]
fn check_gives_one_m14_finding_for_a_phrase_that_finds_other_skills_first() {
    let output = check(&repo_root(), FIXTURE);

    let line = one_m14_line(&output);
    assert!(
        line.starts_with(FAILING_PHRASE_FINDING) && line.ends_with(" skills; it ranks 6"),
        "got: {line}"
    );
    let stdout = text_of(&output.stdout);
    for passing in [
        "tide-almanac",
        "tide-almanac-east",
        "tide-almanac-north",
        "tide-almanac-south",
        "tide-almanac-west",
    ] {
        assert!(
            stdout.contains(&format!("ok {FIXTURE}/{passing}\n")),
            "{passing} passes, got:\n{stdout}"
        );
    }
    assert_eq!(
        text_of(&output.stderr),
        "error: 1 findings in 1 of 6 skills\n"
    );
    assert_eq!(output.status.code(), Some(1));
}

/// The names of the skills of the embedded library, as `head` answers them.
fn embedded_names() -> Vec<String> {
    let mut child = Command::new(env!("CARGO_BIN_EXE_super-skills"))
        .args(["call", "head"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("start super-skills call head");
    let mut stdin = child.stdin.take().expect("stdin was set to piped");
    stdin
        .write_all(br#"{"include":["names"]}"#)
        .expect("write the arguments");
    drop(stdin);
    let output = child
        .wait_with_output()
        .expect("run super-skills call head");
    let head: Value = serde_json::from_slice(&output.stdout).expect("head answers JSON");
    head["names"]
        .as_array()
        .expect("head answers names")
        .iter()
        .map(|name| name.as_str().expect("a name is text").to_owned())
        .collect()
}

// A skill being written is checked against the library it will join, so its copy in the binary,
// which it replaces, must not compete with it or be counted beside it.
#[test]
fn a_checked_skill_hides_the_embedded_skill_of_its_name() {
    let embedded = embedded_names();
    let name = embedded
        .first()
        .expect("the embedded library holds a skill");
    let temp = tempfile::tempdir().expect("temp dir");
    copy_folder(&repo_root().join(FIXTURE), &temp.path().join("skills"));
    write(
        &temp.path().join("skills").join(name).join("SKILL.md"),
        &format!(
            "---\nname: {name}\ndescription: Charts of the harbour buoys.\n\
             when_to_use: Use when a test needs the harbour buoys.\nmetadata:\n  \
             kind: reference\n  category: diagrams\n  intents:\n    - paint the red buoys\n    \
             - count the green buoys\n    - moor the harbour buoys\n---\nBody.\n"
        ),
    );

    let output = check(temp.path(), "skills");

    let line = one_m14_line(&output);
    let checked = 7;
    let searched = checked + embedded.len() - 1;
    assert!(
        line.ends_with(&format!("top 5 of {searched} skills; it ranks 6")),
        "{checked} checked skills and the embedded library less {name}, got: {line}"
    );
    assert!(
        text_of(&output.stdout).contains(&format!("ok skills/{name}\n")),
        "{name} passes"
    );
}
