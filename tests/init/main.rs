//! Provides tests of `super-skills init [harness]` in temp project and home folders to support setting up a project safely
//! so that a run writes only its registration and store, keeps every other entry, and never writes under the home folder.

mod expected;
mod project;

use expected::{
    AGY_FILE, CASES, CLAUDE_FILE, CODEX_FILE, CODEX_REGISTRATION, CURSOR_FILE, expected_steps,
};
use project::{Project, stderr, stdout};

#[test]
fn a_first_run_creates_only_the_registration_and_the_store() {
    let expected: [&[&str]; 4] = [
        &[
            ".claude/",
            ".claude/super-skills/",
            ".claude/super-skills/.gitignore",
            ".mcp.json",
        ],
        &[
            ".agents/",
            ".agents/super-skills/",
            ".agents/super-skills/.gitignore",
            ".codex/",
            ".codex/config.toml",
        ],
        &[
            ".agents/",
            ".agents/mcp_config.json",
            ".agents/super-skills/",
            ".agents/super-skills/.gitignore",
        ],
        &[
            ".cursor/",
            ".cursor/mcp.json",
            ".cursor/super-skills/",
            ".cursor/super-skills/.gitignore",
        ],
    ];
    for (case, expected) in CASES.iter().zip(expected) {
        let project = Project::new();
        let output = project.run(&["init", case.harness]);
        assert!(
            output.status.success(),
            "{}: {}",
            case.harness,
            stderr(&output)
        );
        let snapshot = project.snapshot();
        let paths: Vec<&str> = snapshot.keys().map(String::as_str).collect();
        assert_eq!(paths, expected, "{}", case.harness);
        assert_eq!(
            project.read(case.registration_file),
            case.registration,
            "{}",
            case.harness
        );
        assert_eq!(project.read(&case.gitignore()), "*\n", "{}", case.harness);
    }
}

#[test]
fn a_second_run_changes_no_byte_and_a_dry_run_after_it_names_no_file_to_write() {
    for case in &CASES {
        let project = Project::new();
        assert!(project.run(&["init", case.harness]).status.success());
        let before = project.snapshot();
        let output = project.run(&["init", case.harness]);
        assert!(
            output.status.success(),
            "{}: {}",
            case.harness,
            stderr(&output)
        );
        assert_eq!(project.snapshot(), before, "{}", case.harness);
        let text = stdout(&output);
        assert!(
            text.contains(&format!("unchanged {}\n", case.registration_file)),
            "{text}"
        );
        assert!(
            text.contains(&format!("unchanged {}\n", case.gitignore())),
            "{text}"
        );

        let output = project.run(&["init", case.harness, "--dry-run"]);
        assert!(
            output.status.success(),
            "{}: {}",
            case.harness,
            stderr(&output)
        );
        assert_eq!(project.snapshot(), before, "{}", case.harness);
        assert!(
            !stdout(&output).contains("would write"),
            "{}",
            stdout(&output)
        );
    }
}

#[test]
fn a_file_that_already_holds_the_entry_in_its_own_layout_is_not_rewritten() {
    let own_layouts = [
        r#"{"mcpServers":{"super-skills":{"env":{},"args":["mcp","--store",".claude/super-skills"],"command":"super-skills","type":"stdio"}}}"#,
        "[mcp_servers.super-skills]\nargs = [ \"mcp\", \"--store\", \".agents/super-skills\" ]   # mine\ncommand = 'super-skills'\n",
        r#"{ "mcpServers": { "super-skills": { "args": ["mcp", "--store", ".agents/super-skills"], "command": "super-skills" } } }"#,
        r#"{"mcpServers":{"super-skills":{"args":["mcp","--store",".cursor/super-skills"],"command":"super-skills","type":"stdio"}}}"#,
    ];
    for (case, own_layout) in CASES.iter().zip(own_layouts) {
        let project = Project::new();
        project.write(case.registration_file, own_layout);
        let output = project.run(&["init", case.harness]);
        assert!(
            output.status.success(),
            "{}: {}",
            case.harness,
            stderr(&output)
        );
        assert_eq!(
            project.read(case.registration_file),
            own_layout,
            "{}",
            case.harness
        );
    }
}

#[test]
fn a_run_keeps_every_other_server_and_key() {
    let other_json = r#"{
  "other": true,
  "mcpServers": {
    "files": {
      "command": "files-server",
      "args": []
    },
    "super-skills": {
      "command": "old"
    }
  }
}
"#;
    let claude_after = r#"{
  "other": true,
  "mcpServers": {
    "files": {
      "command": "files-server",
      "args": []
    },
    "super-skills": {
      "type": "stdio",
      "command": "super-skills",
      "args": [
        "mcp",
        "--store",
        ".claude/super-skills"
      ],
      "env": {}
    }
  }
}
"#;
    let agy_after = r#"{
  "other": true,
  "mcpServers": {
    "files": {
      "command": "files-server",
      "args": []
    },
    "super-skills": {
      "command": "super-skills",
      "args": [
        "mcp",
        "--store",
        ".agents/super-skills"
      ]
    }
  }
}
"#;
    let cursor_after = r#"{
  "other": true,
  "mcpServers": {
    "files": {
      "command": "files-server",
      "args": []
    },
    "super-skills": {
      "type": "stdio",
      "command": "super-skills",
      "args": [
        "mcp",
        "--store",
        ".cursor/super-skills"
      ]
    }
  }
}
"#;
    for (harness, file, after) in [
        ("claude", CLAUDE_FILE, claude_after),
        ("agy", AGY_FILE, agy_after),
        ("cursor", CURSOR_FILE, cursor_after),
    ] {
        let project = Project::new();
        project.write(file, other_json);
        let output = project.run(&["init", harness]);
        assert!(output.status.success(), "{harness}: {}", stderr(&output));
        assert_eq!(project.read(file), after, "{harness}");
    }
}

#[test]
fn a_codex_run_keeps_every_other_table_and_comment() {
    let before = "# my settings\nmodel = \"o3\" # the model\n\n[mcp_servers.files]\ncommand = \"files-server\" # serves files\n";
    let project = Project::new();
    project.write(CODEX_FILE, before);
    let output = project.run(&["init", "codex"]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(
        project.read(CODEX_FILE),
        format!("{before}\n{CODEX_REGISTRATION}")
    );
}

#[test]
fn a_codex_run_replaces_an_old_entry_in_its_place() {
    let before = "[mcp_servers.super-skills]\ncommand = \"old\"\n\n# the file server\n[mcp_servers.files]\ncommand = \"files-server\"\n";
    let project = Project::new();
    project.write(CODEX_FILE, before);
    let output = project.run(&["init", "codex"]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(
        project.read(CODEX_FILE),
        format!(
            "{CODEX_REGISTRATION}\n# the file server\n[mcp_servers.files]\ncommand = \"files-server\"\n"
        )
    );
}

#[test]
fn a_file_that_cannot_be_parsed_is_left_byte_for_byte() {
    let broken: [(&str, &str, &str); 8] = [
        ("claude", CLAUDE_FILE, "{\"mcpServers\": {"),
        ("claude", CLAUDE_FILE, "[]\n"),
        ("claude", CLAUDE_FILE, "{\"mcpServers\": []}\n"),
        ("codex", CODEX_FILE, "[mcp_servers\ncommand = 1\n"),
        ("codex", CODEX_FILE, "mcp_servers = 3\n"),
        ("agy", AGY_FILE, "{\"mcpServers\": {},}\n"),
        ("agy", AGY_FILE, "\"text\"\n"),
        ("cursor", CURSOR_FILE, "{\"mcpServers\": 1}\n"),
    ];
    for (harness, file, content) in broken {
        let project = Project::new();
        project.write(file, content);
        let before = project.snapshot();
        let output = project.run(&["init", harness]);
        assert_eq!(output.status.code(), Some(1), "{harness} {content:?}");
        assert_eq!(project.snapshot(), before, "{harness} {content:?}");
        let message = stderr(&output);
        assert_eq!(
            message.lines().count(),
            1,
            "{harness} {content:?}: {message}"
        );
        assert!(message.ends_with('\n'), "{message:?}");
        assert!(message.contains(file), "{harness} {content:?}: {message}");
    }
}

#[test]
fn a_dry_run_writes_nothing_and_names_each_file() {
    for case in &CASES {
        let project = Project::new();
        let output = project.run(&["init", case.harness, "--dry-run"]);
        assert!(
            output.status.success(),
            "{}: {}",
            case.harness,
            stderr(&output)
        );
        assert!(project.snapshot().is_empty(), "{}", case.harness);
        let text = stdout(&output);
        assert!(
            text.contains(&format!("would write {}\n", case.registration_file)),
            "{text}"
        );
        assert!(
            text.contains(&format!("would write {}\n", case.gitignore())),
            "{text}"
        );
    }
}

#[test]
fn each_run_prints_the_steps_it_does_not_take() {
    for case in &CASES {
        let project = Project::new();
        let output = project.run(&["init", case.harness]);
        assert!(
            output.status.success(),
            "{}: {}",
            case.harness,
            stderr(&output)
        );
        let printed = stdout(&output);
        let project_path = std::fs::canonicalize(project.path()).expect("project path");
        for line in expected_steps(case.harness, &project_path.to_string_lossy()) {
            assert!(
                printed.lines().any(|printed_line| printed_line == line),
                "{}: missing {line:?} in\n{printed}",
                case.harness
            );
        }
    }
}

// `init | head -1` closes stdout after the first line; every file must still be written.
#[test]
fn a_run_writes_every_file_when_no_one_reads_its_stdout() {
    let project = Project::new();

    let code = project.run_with_closed_stdout(&["init"]);

    assert_eq!(code, Some(0));
    let written = project.snapshot();
    for file in [
        ".mcp.json",
        ".codex/config.toml",
        ".agents/mcp_config.json",
        ".cursor/mcp.json",
        ".cursor/super-skills/.gitignore",
    ] {
        assert!(written.contains_key(file), "{file} is missing");
    }
}

#[test]
fn an_unknown_harness_is_wrong_use() {
    let project = Project::new();
    let output = project.run(&["init", "nope"]);
    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    assert!(stderr(&output).contains("nope"), "{}", stderr(&output));
    assert!(project.snapshot().is_empty());
}

#[test]
fn a_run_with_no_harness_registers_every_harness_and_plans_a_shared_store_once() {
    let project = Project::new();
    let output = project.run(&["init"]);
    assert!(output.status.success(), "{}", stderr(&output));
    let printed = stdout(&output);
    for case in &CASES {
        assert_eq!(
            project.read(case.registration_file),
            case.registration,
            "{}",
            case.harness
        );
        assert_eq!(project.read(&case.gitignore()), "*\n", "{}", case.harness);
        let wrote = format!("wrote {}", case.gitignore());
        assert_eq!(
            printed.lines().filter(|line| *line == wrote).count(),
            1,
            "{printed}"
        );
    }
    let project_path = std::fs::canonicalize(project.path()).expect("project path");
    let mut steps = vec!["Steps that init does not take:".to_owned()];
    for case in &CASES {
        steps.extend(
            expected_steps(case.harness, &project_path.to_string_lossy())
                .into_iter()
                .skip(1),
        );
    }
    let printed_steps: Vec<&str> = printed
        .lines()
        .skip_while(|line| !line.starts_with("Steps"))
        .collect();
    assert_eq!(printed_steps, steps);

    let before = project.snapshot();
    let again = project.run(&["init"]);
    assert!(again.status.success(), "{}", stderr(&again));
    assert_eq!(project.snapshot(), before);
    assert!(!stdout(&again).contains("wrote "), "{}", stdout(&again));
}

#[test]
fn a_run_with_no_harness_writes_nothing_when_one_file_cannot_be_parsed() {
    let project = Project::new();
    project.write(AGY_FILE, "{\"mcpServers\": {},}\n");
    let before = project.snapshot();
    let output = project.run(&["init"]);
    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert_eq!(project.snapshot(), before);
}
