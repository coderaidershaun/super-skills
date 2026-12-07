//! Provides a test of the store that each harness's registration fills to support skills reaching an agent only by path
//! so that no harness lists the stored skills as its own skills, commands, agents or rules.

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::support::{command, ingest_every_skill, start_server, temp_home};

/// What one harness scans in a project: a child of one of `folders` at any depth, or an
/// instruction file of one of `instruction_files` at any depth. Any depth, because each harness
/// also reads these folders and files in sub-folders of the project.
struct Scanned {
    harness: &'static str,
    folders: &'static [&'static str],
    children: &'static [&'static str],
    instruction_files: &'static [&'static str],
}

/// Sources: the harness reports of this job and `docs/harnesses.md`, for Claude Code 2.1.337,
/// codex-cli 0.171.0 and agy 1.5.16; for Cursor, its rules and skills pages (see `docs/harnesses.md`).
const SCANNED: [Scanned; 5] = [
    Scanned {
        harness: "Claude Code",
        folders: &[".claude"],
        children: &[
            "skills",
            "commands",
            "agents",
            "rules",
            "output-styles",
            "workflows",
            "agent-memory",
        ],
        instruction_files: &["CLAUDE.md", "CLAUDE.local.md", "AGENTS.md"],
    },
    Scanned {
        harness: "Codex",
        folders: &[".agents", ".codex"],
        children: &["skills", "plugins", "agents"],
        instruction_files: &["AGENTS.md", "AGENTS.override.md"],
    },
    Scanned {
        harness: "Antigravity",
        folders: &[".agents", ".agent", "_agents", "_agent"],
        children: &[
            "skills",
            "rules",
            "agents",
            "plugins",
            "workflows",
            "hooks.json",
            "mcp_config.json",
            "AGENTS.md",
            "GEMINI.md",
            "skills.json",
            "rules.json",
            "agents.json",
            "plugins.json",
            "workflows.json",
        ],
        instruction_files: &["AGENTS.md", "GEMINI.md"],
    },
    Scanned {
        harness: "Antigravity",
        folders: &[".gemini"],
        children: &["config.json"],
        instruction_files: &[],
    },
    Scanned {
        harness: "Cursor",
        folders: &[".cursor", ".agents", ".claude", ".codex"],
        children: &["rules", "skills", "commands", "agents"],
        instruction_files: &["AGENTS.md", ".cursorrules"],
    },
];

/// The harnesses that `init` takes, each with its registration file.
const HARNESSES: [(&str, &str); 4] = [
    ("claude", ".mcp.json"),
    ("codex", ".codex/config.toml"),
    ("agy", ".agents/mcp_config.json"),
    ("cursor", ".cursor/mcp.json"),
];

/// The harness that scans `relative`, a path in a project with `/` between its parts, if any.
fn scanned_by(relative: &str) -> Option<&'static str> {
    let parts: Vec<&str> = relative.split('/').collect();
    let file_name = parts.last().expect("a path has a last part");
    SCANNED.iter().find_map(|scanned| {
        let in_scanned_folder = parts
            .windows(2)
            .any(|pair| scanned.folders.contains(&pair[0]) && scanned.children.contains(&pair[1]));
        let is_instruction_file = scanned.instruction_files.contains(file_name);
        (in_scanned_folder || is_instruction_file).then_some(scanned.harness)
    })
}

/// Every file below `folder`, hidden ones too, as a path from it with `/`.
fn every_file_below(folder: &Path) -> Vec<String> {
    let mut files = Vec::new();
    let mut folders = vec![folder.to_path_buf()];
    while let Some(next) = folders.pop() {
        for entry in fs::read_dir(&next).expect("read a folder") {
            let path = entry.expect("a folder entry").path();
            if path.is_dir() {
                folders.push(path);
            } else {
                let relative = path.strip_prefix(folder).expect("below the folder");
                files.push(relative.to_string_lossy().replace('\\', "/"));
            }
        }
    }
    files.sort();
    files
}

/// The `command` and `args` of the `super-skills` entry of a registration file.
fn registered_command(harness: &str, file: &Path) -> (String, Vec<String>) {
    let text = fs::read_to_string(file).expect("read the registration file");
    let strings = |values: Vec<Option<&str>>| -> Vec<String> {
        values
            .into_iter()
            .map(|value| value.expect("each argument is a string").to_owned())
            .collect()
    };
    if harness == "codex" {
        let document: toml_edit::DocumentMut = text.parse().expect("the file is TOML");
        let entry = &document["mcp_servers"]["super-skills"];
        let args = entry["args"].as_array().expect("`args` is an array");
        let command = entry["command"].as_str().expect("a command").to_owned();
        return (
            command,
            strings(args.iter().map(|value| value.as_str()).collect()),
        );
    }
    let document: Value = serde_json::from_str(&text).expect("the file is JSON");
    let entry = &document["mcpServers"]["super-skills"];
    let args = entry["args"].as_array().expect("`args` is a list");
    let command = entry["command"].as_str().expect("a command").to_owned();
    (command, strings(args.iter().map(Value::as_str).collect()))
}

#[test]
fn the_scan_rules_catch_a_skill_folder_and_pass_the_stores() {
    assert_eq!(scanned_by(".claude/skills/a/SKILL.md"), Some("Claude Code"));
    assert_eq!(scanned_by("sub/.agents/skills/a/SKILL.md"), Some("Codex"));
    assert_eq!(scanned_by("_agent/rules/a.md"), Some("Antigravity"));
    assert_eq!(
        scanned_by("x/.super-skills/abc/s/GEMINI.md"),
        Some("Antigravity")
    );
    assert_eq!(scanned_by(".claude/super-skills/abc/s/SKILL.md"), None);
    assert_eq!(scanned_by(".agents/super-skills/abc/s/SKILL.md"), None);
    assert_eq!(scanned_by("sub/.cursor/skills/a/SKILL.md"), Some("Cursor"));
    assert_eq!(scanned_by(".cursor/super-skills/abc/s/SKILL.md"), None);
}

#[tokio::test]
async fn the_store_of_each_harness_filled_with_every_skill_is_in_no_folder_a_harness_scans() {
    for (harness, registration) in HARNESSES {
        let home = temp_home();
        let project = tempfile::tempdir().expect("make a temp project");
        let init = command(home.path(), &["init", harness])
            .current_dir(project.path())
            .output()
            .expect("run super-skills init");
        assert_eq!(init.status.code(), Some(0), "init {harness}: {init:?}");

        let (program, args) = registered_command(harness, &project.path().join(registration));
        assert_eq!(program, "super-skills", "init {harness}");
        let [mcp, store_option, store] = args.as_slice() else {
            panic!("init {harness} registered {args:?}");
        };
        assert_eq!((mcp.as_str(), store_option.as_str()), ("mcp", "--store"));
        let server = start_server(home.path(), &["--store", store]).await;
        let dir = ingest_every_skill(&server, project.path()).await;
        server.stop().await.expect("stop the server");

        assert!(
            dir.starts_with(project.path().join(store)),
            "{harness}: {}",
            dir.display()
        );
        let files = every_file_below(project.path());
        let in_store = files
            .iter()
            .filter(|file| file.starts_with(&format!("{store}/")))
            .count();
        assert!(
            in_store > 100,
            "{harness}: the store holds {in_store} files"
        );
        for file in files.iter().filter(|file| file.as_str() != registration) {
            assert_eq!(
                scanned_by(file),
                None,
                "init {harness}: {file} is in a scanned place"
            );
        }
        let home_files: Vec<PathBuf> = fs::read_dir(home.path())
            .expect("read the temp home")
            .map(|entry| entry.expect("an entry").path())
            .collect();
        assert!(
            home_files.is_empty(),
            "init {harness} wrote under the home folder: {home_files:?}"
        );
    }
}
