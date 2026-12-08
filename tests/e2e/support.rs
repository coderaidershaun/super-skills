//! What every end-to-end test shares: the built binary served with its embedded library, started
//! through `super-skills-client` or the `call` door, always with a temp home folder.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use super_skills_client::Server;
use tempfile::TempDir;

pub const BINARY: &str = env!("CARGO_BIN_EXE_super-skills");

/// The number of skills that the embedded library holds (D11).
pub const SKILL_COUNT: usize = 31;

/// The most files that one `ingest` call copies (D4).
pub const MAX_INGEST_FILES: usize = 50;

/// The library folder of this repo, which the binary embeds.
pub fn library_folder() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("library")
}

/// A temp folder that stands in for the home folder of each process a test starts, so that a
/// process that wrongly writes under its home writes there and not under the real one.
pub fn temp_home() -> TempDir {
    tempfile::tempdir().expect("make a temp home folder")
}

/// `super-skills mcp` over the embedded library with `extra` arguments, after the handshake.
/// The client has no way to set the child's environment, so `env` starts the binary with `HOME`
/// set to `home`, as a harness starts a server with the environment it chooses.
pub async fn start_server(home: &Path, extra: &[&str]) -> Server {
    let home = format!("HOME={}", home.display());
    let mut arguments = vec![home.as_str(), BINARY, "mcp"];
    arguments.extend_from_slice(extra);
    Server::start("env", arguments)
        .await
        .expect("start super-skills mcp and run the handshake")
}

/// One tool call that must succeed, as JSON.
pub async fn answer(server: &Server, tool: &str, arguments: Value) -> Value {
    let answer = server
        .call(tool, arguments.clone())
        .await
        .unwrap_or_else(|error| panic!("{tool} {arguments}: {error}"));
    assert!(!answer.is_error, "{tool} {arguments}: {}", answer.text);
    serde_json::from_str(&answer.text).expect("an answer is JSON")
}

/// A `super-skills` command with `HOME` set to `home`.
pub fn command(home: &Path, arguments: &[&str]) -> Command {
    let mut command = Command::new(BINARY);
    command.args(arguments).env("HOME", home);
    command
}

/// One run of `super-skills call <tool>` over the embedded library, with `arguments` on stdin,
/// started in the temp home, a folder outside the repo, as an installed binary is.
pub fn call_door(home: &Path, tool: &str, arguments: &Value) -> Output {
    let mut child = command(home, &["call", tool])
        .current_dir(home)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("start super-skills call");
    let mut stdin = child.stdin.take().expect("stdin was set to piped");
    stdin
        .write_all(arguments.to_string().as_bytes())
        .expect("write the arguments");
    drop(stdin);
    child.wait_with_output().expect("run super-skills call")
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// Every file below `folder` as a path from it with `/`, sorted. Hidden files, such as a
/// `.DS_Store` that a file manager leaves, are skipped, because the library serves none.
pub fn files_below(folder: &Path) -> Vec<String> {
    let mut files = Vec::new();
    let mut folders = vec![folder.to_path_buf()];
    while let Some(next) = folders.pop() {
        let entries =
            fs::read_dir(&next).unwrap_or_else(|error| panic!("read {}: {error}", next.display()));
        for entry in entries {
            let path = entry.expect("a folder entry").path();
            let is_hidden = path
                .file_name()
                .is_some_and(|name| name.to_string_lossy().starts_with('.'));
            if is_hidden {
                continue;
            }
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

/// The names of the served skills, sorted, from `head`.
pub async fn skill_names(server: &Server) -> Vec<String> {
    let head = answer(server, "head", json!({ "include": ["names"] })).await;
    head["names"]
        .as_array()
        .expect("`names` is a list")
        .iter()
        .map(|name| name.as_str().expect("a name").to_owned())
        .collect()
}

/// The `describe` detail of each named skill, by name, following `more` until every name is
/// answered.
pub async fn describe_all(server: &Server, names: &[String]) -> BTreeMap<String, Value> {
    let mut details = BTreeMap::new();
    let mut left: Vec<String> = names.to_vec();
    while !left.is_empty() {
        let described = answer(server, "describe", json!({ "skills": left })).await;
        for detail in described["skills"].as_array().expect("`skills` is a list") {
            let name = detail["skill"].as_str().expect("a skill name").to_owned();
            details.insert(name, detail.clone());
        }
        let more: Vec<String> = described["more"]
            .as_array()
            .expect("`more` is a list")
            .iter()
            .map(|name| name.as_str().expect("a name").to_owned())
            .collect();
        assert!(
            more.len() < left.len(),
            "describe made no progress: {more:?}"
        );
        left = more;
    }
    details
}

/// The paths of the files of one `describe` detail, other than `SKILL.md`.
pub fn file_paths(detail: &Value) -> Vec<String> {
    detail["files"]
        .as_array()
        .expect("`files` is a list")
        .iter()
        .map(|file| file["path"].as_str().expect("a path").to_owned())
        .collect()
}

/// Copies every skill into a store under `root` in calls of at most 50 files, and answers `dir`.
pub async fn ingest_every_skill(server: &Server, root: &Path) -> PathBuf {
    let names = skill_names(server).await;
    let details = describe_all(server, &names).await;
    let mut batches: Vec<Vec<Value>> = vec![Vec::new()];
    let mut batch_files = 0;
    for (name, detail) in &details {
        let file_count = file_paths(detail).len() + 1;
        assert!(
            file_count <= MAX_INGEST_FILES,
            "{name} has {file_count} files"
        );
        if batch_files + file_count > MAX_INGEST_FILES {
            batches.push(Vec::new());
            batch_files = 0;
        }
        batches
            .last_mut()
            .expect("a batch")
            .push(json!({ "skill": name }));
        batch_files += file_count;
    }
    let root = root.to_str().expect("a UTF-8 temp path");
    let mut dirs = BTreeSet::new();
    let mut answered = 0;
    for items in batches {
        let ingested = answer(server, "ingest", json!({ "root": root, "items": items })).await;
        let files = ingested["files"].as_array().expect("files");
        assert!(files.len() <= MAX_INGEST_FILES);
        answered += files.len();
        dirs.insert(ingested["dir"].as_str().expect("a dir").to_owned());
    }
    let expected: usize = details
        .values()
        .map(|detail| file_paths(detail).len() + 1)
        .sum();
    assert_eq!(
        answered, expected,
        "each file of each skill is answered once"
    );
    assert_eq!(dirs.len(), 1, "every call answers the same dir: {dirs:?}");
    PathBuf::from(dirs.pop_first().expect("one dir"))
}
