//! The library's own headers: `check` finds nothing in `library/`, every skill has a `metadata`
//! map that a search reads, and every instruction to open another skill is declared in `open_when`.

use std::collections::BTreeMap;
use std::fs;

use serde_json::Value;

use crate::support::{
    SKILL_COUNT, command, describe_all, files_below, library_folder, skill_names, start_server,
    temp_home,
};

const SKILL_FILE: &str = "SKILL.md";

#[test]
fn check_of_the_library_folder_prints_ok_for_each_of_the_31_skills_and_no_finding() {
    let home = temp_home();

    let output = command(home.path(), &["check", "library"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("run super-skills check");

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(0), "{stdout}{stderr}");
    assert_eq!(stderr, "");
    let mut skills: Vec<String> = files_below(&library_folder())
        .iter()
        .filter_map(|file| file.strip_suffix("/SKILL.md"))
        .map(|skill| format!("ok library/{skill}"))
        .collect();
    skills.sort();
    assert_eq!(skills.len(), SKILL_COUNT);
    assert_eq!(stdout.lines().collect::<Vec<_>>(), skills);
}

// Ported from super-rex: a skill with no metadata map is never found by a search, and the agent
// that needed it never learns that it exists.
#[tokio::test]
async fn every_library_skill_has_a_metadata_map_that_a_search_reads() {
    let home = temp_home();
    let server = start_server(home.path(), &[]).await;

    let names = skill_names(&server).await;
    let details = describe_all(&server, &names).await;

    assert_eq!(names.len(), SKILL_COUNT, "{names:?}");
    let missing: Vec<&String> = details
        .iter()
        .filter(|(_, detail)| detail.get("kind").is_none() || detail.get("category").is_none())
        .map(|(name, _)| name)
        .collect();
    assert!(
        missing.is_empty(),
        "these skills have no metadata map that a search reads: {missing:?}"
    );
    server.stop().await.expect("stop the server");
}

/// The text of a file with the header of a `SKILL.md` cut off.
fn body_of(file: &str, text: &str) -> String {
    if file != SKILL_FILE {
        return text.to_owned();
    }
    let after_open = text.strip_prefix("---\n").unwrap_or(text);
    after_open
        .split_once("\n---\n")
        .map_or_else(|| text.to_owned(), |(_, body)| body.to_owned())
}

/// The backticked spans of `text` that look like `<skill>/<file>.md`, split at the first `/`.
fn path_spans(text: &str) -> Vec<(String, String)> {
    text.split('`')
        .skip(1)
        .step_by(2)
        .filter(|span| span.ends_with(".md") && !span.contains(char::is_whitespace))
        .filter_map(|span| span.split_once('/'))
        .map(|(skill, file)| (skill.to_owned(), file.to_owned()))
        .collect()
}

/// Whether the declared `open_when` items send a reader to `file` of `target`. An item that names
/// `target` and no file sends the reader to its `SKILL.md`, and, for a task in a language, to each
/// language file of `target` in that language, because a search follows the item with those (D7).
fn declares(items: &[Value], target: &Value, file: &str) -> bool {
    let name = &target["skill"];
    let is_language_file = target["files"]
        .as_array()
        .expect("`files` is a list")
        .iter()
        .any(|entry| entry["path"] == file && entry["role"] == "language");
    items.iter().any(|item| {
        &item["skill"] == name
            && match item["file"].as_str() {
                None => file == SKILL_FILE || is_language_file,
                Some(declared) => declared == file,
            }
    })
}

// Ported from super-rex, with the language files of D7: a text that sends an agent to another skill, or a file of one, that the
// header does not declare is invisible to a search and to an orchestrator, which read only headers.
#[tokio::test]
async fn every_library_instruction_to_open_another_skill_is_declared_in_its_header() {
    let home = temp_home();
    let server = start_server(home.path(), &[]).await;
    let names = skill_names(&server).await;
    let details: BTreeMap<String, Value> = describe_all(&server, &names).await;

    let mut problems = Vec::new();
    let mut spans_seen = 0;
    for file in files_below(&library_folder()) {
        let (holder, path) = file.split_once('/').expect("a file of a skill folder");
        let declared = details[holder]["relations"]["open_when"]
            .as_array()
            .cloned()
            .unwrap_or_default();
        let text = fs::read_to_string(library_folder().join(&file)).expect("read a library file");
        for (target, target_file) in path_spans(&body_of(path, &text)) {
            if target == holder || !details.contains_key(&target) {
                continue;
            }
            spans_seen += 1;
            if !declares(&declared, &details[&target], &target_file) {
                problems.push(format!(
                    "{file}: `{target}/{target_file}` has no open_when item"
                ));
            }
        }
    }

    assert!(
        spans_seen > 0,
        "the library sends no reader to another skill"
    );
    assert!(problems.is_empty(), "{problems:#?}");
    server.stop().await.expect("stop the server");
}
