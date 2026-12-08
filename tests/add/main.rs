//! Provides tests of `super-skills list` and `super-skills add` over the test libraries, in temp project and home folders,
//! to support a person who picks skills by name so that `add` writes whole skills only where asked and never loses a change.

#[path = "../init/project.rs"]
mod project;

use project::{Project, stderr, stdout};

const FIXTURES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/skills-serve");

/// The arguments that serve the two test libraries and nothing else, after `command`.
fn with_libraries(command: &[&str]) -> Vec<String> {
    let mut args: Vec<String> = command.iter().map(|arg| (*arg).to_owned()).collect();
    args.extend([
        "--only".to_owned(),
        "--library".to_owned(),
        format!("{FIXTURES}/lib-a"),
        "--library".to_owned(),
        format!("{FIXTURES}/lib-b"),
    ]);
    args
}

fn run(project: &Project, command: &[&str]) -> std::process::Output {
    let args = with_libraries(command);
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    project.run(&args)
}

#[test]
fn list_prints_each_served_skill_once_in_name_order_with_its_description() {
    let project = Project::new();
    let output = run(&project, &["list"]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        "alpha  First alpha, from library a.\nbeta   Beta skill.\ngamma  Gamma skill.\n"
    );
    assert!(project.snapshot().is_empty());
}

#[test]
fn list_of_the_embedded_library_names_its_29_skills() {
    let project = Project::new();
    let output = project.run(&["list"]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(stdout(&output).lines().count(), 29);
}

#[test]
fn add_with_no_harness_copies_every_file_of_the_served_skill_into_both_default_folders() {
    let project = Project::new();
    let output = run(&project, &["add", "alpha"]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        "added .claude/skills/alpha\nadded .agents/skills/alpha\n"
    );
    let expected_skill = std::fs::read_to_string(format!("{FIXTURES}/lib-a/alpha/SKILL.md"))
        .expect("read the fixture");
    let expected_note = std::fs::read_to_string(format!("{FIXTURES}/lib-a/alpha/sub/note.md"))
        .expect("read the fixture");
    for folder in [".claude/skills/alpha", ".agents/skills/alpha"] {
        assert_eq!(project.read(&format!("{folder}/SKILL.md")), expected_skill);
        assert_eq!(
            project.read(&format!("{folder}/sub/note.md")),
            expected_note
        );
    }
    let files: Vec<String> = project
        .snapshot()
        .into_keys()
        .filter(|path| !path.ends_with('/'))
        .collect();
    assert_eq!(
        files.len(),
        4,
        "the hidden alpha of lib-b adds no file: {files:?}"
    );
}

#[test]
fn add_for_named_harnesses_writes_each_skills_folder_once() {
    let project = Project::new();
    let output = run(
        &project,
        &[
            "add", "beta", "gamma", "--for", "codex", "--for", "agy", "--for", "cursor",
        ],
    );
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        "added .agents/skills/beta\nadded .cursor/skills/beta\n\
         added .agents/skills/gamma\nadded .cursor/skills/gamma\n"
    );
}

#[test]
fn a_second_add_changes_no_byte_and_a_dry_run_writes_nothing() {
    let project = Project::new();
    let dry = run(&project, &["add", "beta", "--dry-run"]);
    assert!(dry.status.success(), "{}", stderr(&dry));
    assert!(project.snapshot().is_empty());
    assert_eq!(
        stdout(&dry),
        "would add .claude/skills/beta\nwould add .agents/skills/beta\n"
    );

    assert!(run(&project, &["add", "beta"]).status.success());
    let before = project.snapshot();
    let again = run(&project, &["add", "beta"]);
    assert!(again.status.success(), "{}", stderr(&again));
    assert_eq!(project.snapshot(), before);
    assert_eq!(
        stdout(&again),
        "unchanged .claude/skills/beta\nunchanged .agents/skills/beta\n"
    );
}

#[test]
fn a_changed_skill_folder_is_kept_until_force_replaces_it_whole() {
    let project = Project::new();
    assert!(
        run(&project, &["add", "alpha", "--for", "claude"])
            .status
            .success()
    );
    project.write(".claude/skills/alpha/SKILL.md", "my own edit\n");
    project.write(".claude/skills/alpha/extra.md", "my own file\n");
    let before = project.snapshot();

    let refused = run(&project, &["add", "alpha", "beta", "--for", "claude"]);
    assert_eq!(refused.status.code(), Some(1), "{}", stderr(&refused));
    assert!(stderr(&refused).contains("--force"), "{}", stderr(&refused));
    assert_eq!(
        project.snapshot(),
        before,
        "a refusal writes nothing, beta too"
    );

    let forced = run(&project, &["add", "alpha", "--for", "claude", "--force"]);
    assert!(forced.status.success(), "{}", stderr(&forced));
    assert_eq!(stdout(&forced), "replaced .claude/skills/alpha\n");
    let fresh = Project::new();
    assert!(
        run(&fresh, &["add", "alpha", "--for", "claude"])
            .status
            .success()
    );
    assert_eq!(project.snapshot(), fresh.snapshot());
}

#[test]
fn an_unknown_skill_is_refused_by_name_and_writes_nothing() {
    let project = Project::new();
    let output = run(&project, &["add", "beta", "nope"]);
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains("nope"), "{}", stderr(&output));
    assert!(project.snapshot().is_empty());
}

#[test]
fn add_with_no_skill_or_an_unknown_harness_is_wrong_use() {
    let project = Project::new();
    for args in [&["add"][..], &["add", "beta", "--for", "nope"]] {
        let output = run(&project, args);
        assert_eq!(output.status.code(), Some(2), "{args:?}");
    }
    assert!(project.snapshot().is_empty());
}
