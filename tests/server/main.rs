//! Tests of the `mcp` door: each starts the built binary over a fixture library with `--only` and
//! speaks MCP to it through `super-skills-client`, as an end user's harness does.

mod calls;
mod describe;
mod handshake;
mod ingest;
mod store;
mod tool_list;

use std::ffi::OsString;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};

use serde_json::Value;
use super_skills_client::Server;

const BINARY: &str = env!("CARGO_BIN_EXE_super-skills");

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
