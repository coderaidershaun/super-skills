//! Integration tests: each one meets the outside world the way a caller does, through the built
//! `super-skills` binary and real files.

mod call;
mod check;
mod search;

use std::io::{ErrorKind, Write};
use std::path::Path;
use std::process::{Command, Output, Stdio};

/// One run of `super-skills call <tool>` over `libraries` alone, with `stdin`.
pub fn call_tool(tool: &str, libraries: &[&Path], stdin: &str) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_super-skills"));
    command.args(["call", tool, "--only"]);
    for library in libraries {
        command.arg("--library").arg(library);
    }
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("start super-skills call");
    let mut pipe = child.stdin.take().expect("stdin");
    // A command that refuses its options exits before it reads stdin, so the pipe may be closed.
    match pipe.write_all(stdin.as_bytes()) {
        Err(error) if error.kind() != ErrorKind::BrokenPipe => {
            panic!("write the arguments: {error}")
        }
        _ => {}
    }
    drop(pipe);
    child.wait_with_output().expect("run super-skills call")
}
