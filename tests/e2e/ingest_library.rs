//! `ingest` of every skill of the embedded library makes a byte copy of `library/` under `dir`, and
//! every path that the library's text gives a reader, `<skill>/<file>.md`, is a file there.

use std::collections::BTreeSet;
use std::fs;
use std::process::Command;

use crate::support::{
    files_below, ingest_every_skill, library_folder, skill_names, start_server, temp_home,
};

/// Code spans of the library that look like a path and whose first folder is no skill, each with
/// why it names no file of the library. A span that a rename left behind, such as one that still
/// starts with an old skill name, is not here and fails the test.
const NOT_LIBRARY_PATHS: [(&str, &str); 9] = [
    (
        "$SCRATCH/round-1-prompt.md",
        "the prompt file of round 1 in the reader's scratch folder",
    ),
    (
        "$SCRATCH/round-2-prompt.md",
        "the prompt file of round 2 in the reader's scratch folder",
    ),
    (
        "<lang>/measure.md",
        "a placeholder for the language folder of a skill",
    ),
    (
        "<skill>/<file>.md",
        "a placeholder for the path form that a skill text uses",
    ),
    (
        "${TMPDIR:-/tmp}/validation-<task-slug>-<yyyymmdd-hhmm>.md",
        "the temporary file that a validation file is written to",
    ),
    (
        "<rulebook>/SKILL.md",
        "a placeholder for the name of a rulebook",
    ),
    (
        "$SCRATCH/round-2.md",
        "a file of the reader's scratch folder",
    ),
    (
        "docs/tests.md",
        "a file of the project that the reader works on",
    ),
    (
        "tests/integration/README.md",
        "a file of the project that the reader works on",
    ),
];

/// The backticked spans of a Markdown text that look like `<folder>/<file>.md`.
fn path_spans(text: &str) -> Vec<&str> {
    text.split('`')
        .skip(1)
        .step_by(2)
        .filter(|span| span.ends_with(".md") && span.contains('/'))
        .filter(|span| !span.contains(char::is_whitespace))
        .collect()
}

#[tokio::test]
async fn ingest_of_every_skill_is_a_byte_copy_of_the_library_folder() {
    let home = temp_home();
    let project = tempfile::tempdir().expect("make a temp project");
    let server = start_server(home.path(), &[]).await;

    let dir = ingest_every_skill(&server, project.path()).await;

    // `--exclude` leaves out hidden files such as `.DS_Store`, which the library neither serves
    // nor ships.
    let diff = Command::new("diff")
        .arg("-r")
        .arg("--exclude=.*")
        .arg(library_folder())
        .arg(&dir)
        .output()
        .expect("run diff -r");
    let printed = String::from_utf8_lossy(&diff.stdout);
    assert!(
        printed.is_empty() && diff.status.success(),
        "diff -r library/ dir printed:\n{printed}"
    );
    assert_eq!(files_below(&library_folder()), files_below(&dir));
    // The exclude above must not hide a temp file that `ingest` left behind: `dir` holds no
    // hidden file at all.
    let hidden = Command::new("find")
        .arg(&dir)
        .args(["-name", ".*"])
        .output()
        .expect("run find");
    let hidden = String::from_utf8_lossy(&hidden.stdout);
    assert!(
        hidden.is_empty(),
        "ingest left hidden files in dir:\n{hidden}"
    );
    server.stop().await.expect("stop the server");
}

#[tokio::test]
async fn every_skill_path_that_the_library_gives_a_reader_is_a_file_under_dir() {
    let home = temp_home();
    let project = tempfile::tempdir().expect("make a temp project");
    let server = start_server(home.path(), &[]).await;
    let skills: BTreeSet<String> = skill_names(&server).await.into_iter().collect();
    let dir = ingest_every_skill(&server, project.path()).await;

    let mut missing = Vec::new();
    let mut outside = BTreeSet::new();
    let mut checked = 0;
    for file in files_below(&library_folder()) {
        let text = fs::read_to_string(library_folder().join(&file)).expect("read a library file");
        for span in path_spans(&text) {
            let first_folder = span.split('/').next().expect("a span has a first part");
            if skills.contains(first_folder) {
                checked += 1;
                if !dir.join(span).is_file() {
                    missing.push(format!("{file}: `{span}`"));
                }
            } else {
                outside.insert(span.to_owned());
            }
        }
    }

    assert!(
        missing.is_empty(),
        "spans that name no file under dir: {missing:#?}"
    );
    assert!(checked > 0, "the library holds no span of a skill path");
    let known: BTreeSet<String> = NOT_LIBRARY_PATHS
        .iter()
        .map(|(span, _)| (*span).to_owned())
        .collect();
    assert_eq!(outside, known, "spans whose first folder is no skill");
    server.stop().await.expect("stop the server");
}
