//! Tests of the server through `super-skills-client`: each starts the built binary over a fixture
//! library with `--only`, as an end user's harness does; a few also run the `call` door or raw stdio.

mod calls;
mod describe;
mod handshake;
mod ingest;
mod store;
mod tool_list;

use std::ffi::OsString;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use super_skills_client::Server;

const BINARY: &str = env!("CARGO_BIN_EXE_super-skills");

/// The default store, under the `root` of each call.
const STORE: &str = ".super-skills";

/// The frozen library of rex 0.18.0: 25 skills, enough to fill a page of `search`.
fn frozen_library() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/rex-0.18.0/library")
}

/// The arguments of a door command over the frozen library served alone.
fn door_arguments(command: &[&str]) -> Vec<OsString> {
    let mut arguments: Vec<OsString> = command.iter().map(OsString::from).collect();
    arguments.extend(["--only".into(), "--library".into()]);
    arguments.push(frozen_library().into_os_string());
    arguments
}

/// `super-skills mcp` over the frozen library, after the handshake.
async fn start_server() -> Server {
    Server::start(BINARY, door_arguments(&["mcp"]))
        .await
        .expect("start super-skills mcp and run the handshake")
}

/// One run of `super-skills call <tool>` over the frozen library: whether it refused, and its
/// line without the newline.
fn call_door(tool: &str, arguments: &Value) -> (bool, String) {
    let mut child = Command::new(BINARY)
        .args(door_arguments(&["call", tool]))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("start super-skills call");
    let mut stdin = child.stdin.take().expect("stdin was set to piped");
    stdin
        .write_all(arguments.to_string().as_bytes())
        .expect("write the arguments");
    drop(stdin);
    let output = child.wait_with_output().expect("run super-skills call");
    let is_error = match output.status.code() {
        Some(0) => false,
        Some(1) => true,
        other => panic!("call {tool} exited with {other:?}"),
    };
    let line = String::from_utf8(output.stdout).expect("UTF-8");
    let text = line.strip_suffix('\n').expect("one line");
    (is_error, text.to_owned())
}

/// The library version that `head` reports over the frozen library.
async fn library_version(server: &Server) -> String {
    let head = server.call("head", json!({})).await.expect("head");
    let head: Value = serde_json::from_str(&head.text).expect("the text is JSON");
    head["version"].as_str().expect("a version").to_owned()
}

/// The folder of the store that holds the skill folders of the frozen library.
async fn version_folder(server: &Server, root: &Path) -> PathBuf {
    let version = library_version(server).await;
    let digits = &version.strip_prefix("sha256:").expect("sha256: version")[..12];
    root.join(STORE).join(digits)
}

/// Every file below `folder`, as a path from it with `/` between its parts, sorted.
fn files_below(folder: &Path) -> Vec<String> {
    let mut files = Vec::new();
    let mut folders = vec![folder.to_path_buf()];
    while let Some(next) = folders.pop() {
        for entry in fs::read_dir(&next).expect("read a folder") {
            let path = entry.expect("an entry").path();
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

/// A successful answer of `ingest` as JSON, or a panic with the refusal.
async fn ingested(server: &Server, arguments: Value) -> Value {
    let answer = server
        .call("ingest", arguments.clone())
        .await
        .expect("ingest");
    assert!(!answer.is_error, "ingest {arguments}: {}", answer.text);
    serde_json::from_str(&answer.text).expect("the text is JSON")
}

/// A refusal of `ingest` as JSON, or a panic with the answer.
async fn refused(server: &Server, arguments: Value) -> Value {
    let answer = server
        .call("ingest", arguments.clone())
        .await
        .expect("a result, not an MCP error");
    assert!(answer.is_error, "ingest {arguments}: {}", answer.text);
    serde_json::from_str(&answer.text).expect("the text is JSON")
}

fn sha256_of(path: &Path) -> String {
    let bytes = fs::read(path).unwrap_or_else(|error| panic!("read {}: {error}", path.display()));
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// Each `{skill, file, sha256}` of an `ingest` answer holds the bytes of the library and is on
/// disk under `dir` with that sha256.
fn assert_files_match(answer: &Value) {
    let dir = PathBuf::from(answer["dir"].as_str().expect("a dir"));
    for file in answer["files"].as_array().expect("`files` is a list") {
        let skill = file["skill"].as_str().expect("a skill");
        let path = file["file"].as_str().expect("a file");
        let sha256 = file["sha256"].as_str().expect("a sha256");
        assert_eq!(sha256_of(&dir.join(skill).join(path)), sha256, "{file}");
        let source = frozen_library().join(skill).join(path);
        assert_eq!(sha256_of(&source), sha256, "{file}");
    }
}
