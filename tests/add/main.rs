//! Provides tests of `super-skills list` and `super-skills add`, with the layer and links of each skill, over the test libraries
//! in temp project and home folders, to support a person who picks skills by name so that `add` writes whole skills only where asked.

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
        "alpha  atom      First alpha, from library a.\n\
         beta   atom      Beta skill.\n\
         gamma  atom      Gamma skill.\n"
    );
    assert!(project.snapshot().is_empty());
}

#[test]
fn list_of_the_embedded_library_names_each_of_its_skills() {
    let project = Project::new();
    let output = project.run(&["list"]);
    assert!(output.status.success(), "{}", stderr(&output));
    let library = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("library");
    let skills = std::fs::read_dir(library)
        .expect("read the library folder")
        .filter(|entry| {
            let folder = entry.as_ref().expect("a folder entry").path();
            folder.join("SKILL.md").is_file()
        })
        .count();
    assert_eq!(stdout(&output).lines().count(), skills);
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
fn a_skill_named_twice_is_added_once() {
    let project = Project::new();
    let output = run(
        &project,
        &["add", "alpha", "beta", "alpha", "--for", "claude"],
    );
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        "added .claude/skills/alpha\nadded .claude/skills/beta\n"
    );
}

// `add alpha beta | head -1` closes stdout after the first line; the second skill must still arrive.
#[test]
fn add_writes_every_skill_when_no_one_reads_its_stdout() {
    let project = Project::new();
    let args = with_libraries(&["add", "alpha", "beta", "--for", "claude"]);
    let args: Vec<&str> = args.iter().map(String::as_str).collect();

    let code = project.run_with_closed_stdout(&args);

    assert_eq!(code, Some(0));
    let written = project.snapshot();
    assert!(written.contains_key(".claude/skills/alpha/SKILL.md"));
    assert!(written.contains_key(".claude/skills/beta/SKILL.md"));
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

const LAYERS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/skills-layers");

/// Runs `command` over the library of layers alone.
fn run_layers(project: &Project, command: &[&str]) -> std::process::Output {
    let mut args = command.to_vec();
    args.extend(["--only", "--library", LAYERS]);
    project.run(&args)
}

/// The name and the layer of each line of a list.
fn layers_listed(output: &std::process::Output) -> Vec<(String, String)> {
    stdout(output)
        .lines()
        .map(|line| {
            let mut words = line.split_whitespace();
            let name = words.next().expect("a name").to_owned();
            let layer = words.next().expect("a layer").to_owned();
            (name, layer)
        })
        .collect()
}

/// The library of layers holds an organism and a cycle on purpose, as another person's library
/// may, and an atom that names a skill in its text; the check finds those and nothing else.
#[test]
fn the_check_of_the_library_of_layers_finds_only_the_organisms_and_the_name_in_the_text() {
    let output = Project::new().run(&["check", LAYERS]);
    assert_eq!(output.status.code(), Some(1), "{}", stdout(&output));
    let findings: Vec<(String, String)> = stdout(&output)
        .lines()
        .filter(|line| !line.starts_with("ok "))
        .map(|line| {
            let mut parts = line.split(": ");
            let file = parts.next().expect("a file");
            let skill = file.rsplit('/').nth(1).expect("a skill folder");
            (skill.to_owned(), parts.next().expect("a rule").to_owned())
        })
        .collect();
    let expected: Vec<(String, String)> = [
        ("organism", "M15"),
        ("ping", "M15"),
        ("pong", "M15"),
        ("replacing-atom", "B6"),
    ]
    .iter()
    .map(|(skill, rule)| ((*skill).to_owned(), (*rule).to_owned()))
    .collect();
    assert_eq!(findings, expected);
}

#[test]
fn list_prints_the_layer_of_each_skill_and_a_cycle_is_two_organisms() {
    let project = Project::new();
    let output = run_layers(&project, &["list"]);
    assert!(output.status.success(), "{}", stderr(&output));
    let expected = [
        ("atom", "atom"),
        ("molecule", "molecule"),
        ("organism", "organism"),
        ("ping", "organism"),
        ("pong", "organism"),
        ("replacing-atom", "atom"),
    ];
    let expected: Vec<(String, String)> = expected
        .iter()
        .map(|(name, layer)| ((*name).to_owned(), (*layer).to_owned()))
        .collect();
    assert_eq!(layers_listed(&output), expected);
}

#[test]
fn list_with_layers_prints_only_the_skills_of_those_layers() {
    let project = Project::new();
    let output = run_layers(
        &project,
        &["list", "--layer", "atom", "--layer", "molecule"],
    );
    assert!(output.status.success(), "{}", stderr(&output));
    let names: Vec<String> = layers_listed(&output)
        .into_iter()
        .map(|(name, _)| name)
        .collect();
    assert_eq!(names, ["atom", "molecule", "replacing-atom"]);

    let wrong = run_layers(&project, &["list", "--layer", "cell"]);
    assert_eq!(wrong.status.code(), Some(2));
}

#[test]
fn describe_gives_the_layer_and_the_sorted_links_of_each_skill() {
    let output = assert_cmd::Command::cargo_bin("super-skills")
        .expect("binary")
        .args(["call", "describe", "--only", "--library", LAYERS])
        .write_stdin(r#"{"skills":["molecule","organism","replacing-atom"]}"#)
        .output()
        .expect("run binary");
    assert!(output.status.success(), "{}", stderr(&output));
    let answer: serde_json::Value = serde_json::from_slice(&output.stdout).expect("JSON");
    let shown: Vec<(String, String)> = answer["skills"]
        .as_array()
        .expect("a list of skills")
        .iter()
        .map(|skill| (skill["layer"].to_string(), skill["links"].to_string()))
        .collect();
    let expected = [
        (r#""molecule""#, r#"["atom","replacing-atom"]"#),
        (r#""organism""#, r#"["molecule"]"#),
        (r#""atom""#, "[]"),
    ];
    let expected: Vec<(String, String)> = expected
        .iter()
        .map(|(layer, links)| ((*layer).to_owned(), (*links).to_owned()))
        .collect();
    assert_eq!(shown, expected);
}

#[test]
fn add_with_links_adds_every_part_of_an_organism_and_without_it_the_organism_alone() {
    let project = Project::new();
    let alone = run_layers(&project, &["add", "organism", "--for", "claude"]);
    assert!(alone.status.success(), "{}", stderr(&alone));
    assert_eq!(stdout(&alone), "added .claude/skills/organism\n");

    let whole = run_layers(
        &project,
        &["add", "organism", "--for", "claude", "--with-links"],
    );
    assert!(whole.status.success(), "{}", stderr(&whole));
    assert_eq!(
        stdout(&whole),
        "unchanged .claude/skills/organism\n\
         added .claude/skills/molecule\n\
         added .claude/skills/atom\n\
         added .claude/skills/replacing-atom\n"
    );
}

#[test]
fn add_with_links_adds_each_half_of_a_cycle_once() {
    let project = Project::new();
    let output = run_layers(
        &project,
        &["add", "ping", "pong", "--for", "claude", "--with-links"],
    );
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        "added .claude/skills/ping\nadded .claude/skills/pong\n"
    );
}

#[test]
fn add_with_links_checks_every_part_before_the_first_write() {
    let project = Project::new();
    project.write(".claude/skills/atom/SKILL.md", "my own atom\n");
    let before = project.snapshot();

    let refused = run_layers(
        &project,
        &["add", "organism", "--for", "claude", "--with-links"],
    );
    assert_eq!(refused.status.code(), Some(1), "{}", stderr(&refused));
    assert!(stderr(&refused).contains("atom"), "{}", stderr(&refused));
    assert_eq!(project.snapshot(), before, "a refusal writes nothing");
}
