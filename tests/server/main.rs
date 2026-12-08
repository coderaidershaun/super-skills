//! Provides the tests of the server through `super-skills-client` over a fixture library with `--only`, as a harness starts it,
//! to support every tool so that a few tests also run the `call` door or raw stdio.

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

/// The fixture library of the server tests: 7 skills, more than one page of `search` holds
/// under a small budget.
fn fixture_library() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/skills-server")
}

/// The arguments of a door command over the fixture library served alone.
fn door_arguments(command: &[&str]) -> Vec<OsString> {
    let mut arguments: Vec<OsString> = command.iter().map(OsString::from).collect();
    arguments.extend(["--only".into(), "--library".into()]);
    arguments.push(fixture_library().into_os_string());
    arguments
}

/// `super-skills mcp` over the fixture library, after the handshake.
async fn start_server() -> Server {
    Server::start(BINARY, door_arguments(&["mcp"]))
        .await
        .expect("start super-skills mcp and run the handshake")
}

/// `super-skills mcp` over `library` served alone, after the handshake.
async fn start_server_over(library: &Path) -> Server {
    let arguments: [&std::ffi::OsStr; 4] = [
        "mcp".as_ref(),
        "--only".as_ref(),
        "--library".as_ref(),
        library.as_os_str(),
    ];
    Server::start(BINARY, arguments)
        .await
        .expect("start super-skills mcp and run the handshake")
}

/// A library in `folder` of one skill, `many`, whose `SKILL.md` and `files - 1` other files of
/// short names make `files` files.
fn many_files_library(folder: &Path, files: usize) -> PathBuf {
    let library = folder.join("many-files");
    let skill = library.join("many");
    fs::create_dir_all(&skill).expect("make the skill folder");
    fs::write(
        skill.join("SKILL.md"),
        "---\nname: many\ndescription: A skill with many files.\n---\n\n# Many\n",
    )
    .expect("write SKILL.md");
    for number in 1..files {
        fs::write(
            skill.join(format!("part-{number:03}.md")),
            format!("part {number}\n"),
        )
        .expect("write a file");
    }
    library
}

/// One run of `super-skills call <tool>` over the fixture library: whether it refused, and its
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

/// The library version that `head` reports over the fixture library.
async fn library_version(server: &Server) -> String {
    let head = server.call("head", json!({})).await.expect("head");
    let head: Value = serde_json::from_str(&head.text).expect("the text is JSON");
    head["version"].as_str().expect("a version").to_owned()
}

/// The folder of the store that holds the skill folders of the fixture library.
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

/// Each `{skill, file, path}` of an `ingest` answer names by `path`, which is `dir`, `skill` and
/// `file` joined, a file on disk with the bytes of `library`; and its `sha256`, when the call
/// asked for hashes, is the hash of those bytes.
fn assert_files_match(answer: &Value, library: &Path) {
    let dir = PathBuf::from(answer["dir"].as_str().expect("a dir"));
    for file in answer["files"].as_array().expect("`files` is a list") {
        let skill = file["skill"].as_str().expect("a skill");
        let name = file["file"].as_str().expect("a file");
        let path = PathBuf::from(file["path"].as_str().expect("a path"));
        assert!(path.is_absolute(), "{file}");
        assert_eq!(path, dir.join(skill).join(name), "{file}");
        let source = library.join(skill).join(name);
        assert_eq!(sha256_of(&path), sha256_of(&source), "{file}");
        if let Some(sha256) = file.get("sha256") {
            assert_eq!(sha256, &json!(sha256_of(&source)), "{file}");
        }
    }
}
