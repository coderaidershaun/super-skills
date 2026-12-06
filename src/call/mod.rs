//! The `call` door: one tool run with JSON arguments from stdin, answered as one JSON line on
//! stdout, so that a script or a test reaches every tool with no MCP client.

use std::io::{self, Read, Write};
use std::process::ExitCode;

use serde_json::Value;

use crate::ServeOptions;
use crate::tool::{Served, ToolError, tool};

/// The exit code of an answer, of a refusal, and of wrong use of the command.
const ANSWERED: u8 = 0;
const REFUSED: u8 = 1;
const WRONG_USE: u8 = 2;

/// Runs one tool with JSON arguments from stdin; returns 0, 1 for a refusal, 2 for wrong use.
pub fn run(tool_name: &str, options: &ServeOptions) -> ExitCode {
    if options.only_given_libraries && options.libraries.is_empty() {
        return fail(
            "--only leaves no library; give at least one --library",
            WRONG_USE,
        );
    }
    let served = match Served::open(options) {
        Ok(served) => served,
        Err(error) => return fail(&error.to_string(), WRONG_USE),
    };
    let mut input = String::new();
    if let Err(error) = io::stdin().read_to_string(&mut input) {
        let message = format!("cannot read the arguments on stdin: {error}");
        return fail(&message, WRONG_USE);
    }
    let (line, code) = match arguments(&input).and_then(|args| tool(&served, tool_name, &args)) {
        Ok(answer) => (answer.to_string(), ANSWERED),
        Err(refusal) => (refusal_line(&refusal), REFUSED),
    };
    let mut stdout = io::stdout().lock();
    match writeln!(stdout, "{line}").and_then(|()| stdout.flush()) {
        Ok(()) => ExitCode::from(code),
        Err(error) => fail(
            &format!("cannot write the answer on stdout: {error}"),
            REFUSED,
        ),
    }
}

/// The arguments on stdin: empty input means `{}`.
fn arguments(input: &str) -> Result<Value, ToolError> {
    if input.trim().is_empty() {
        return Ok(Value::Object(serde_json::Map::new()));
    }
    serde_json::from_str(input).map_err(|error| ToolError {
        code: "bad_arguments",
        message: format!("the arguments on stdin are not JSON: {error}"),
    })
}

fn refusal_line(refusal: &ToolError) -> String {
    serde_json::to_string(refusal).expect("a code and a message are JSON")
}

/// One line on stderr for a call that gives no answer line.
fn fail(message: &str, code: u8) -> ExitCode {
    // The exit code says what happened; a closed stderr cannot change it.
    let _ = writeln!(io::stderr(), "error: {message}");
    ExitCode::from(code)
}
