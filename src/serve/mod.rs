//! Serves the tools through two doors: one function takes a tool's name and its JSON arguments and
//! gives the answer or a refusal of the form `{code, message}`, which both doors write alike.

mod call;
mod describe;
mod head;
mod ingest;
mod mcp;
mod search;
mod served;
mod store;

pub(crate) use call::run as call;
pub(crate) use mcp::run as mcp;

use std::io::{self, Write};
use std::path::PathBuf;
use std::process::ExitCode;

use serde::Serialize;
use serde_json::Value;

use crate::search::SearchError;
use served::Served;

/// The most bytes of one answer, so that no harness diverts it to a file.
const MAX_ANSWER_BYTES: usize = 10_000;

/// The options that `mcp` and `call` share (D3).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct ServeOptions {
    /// Folders of skill folders, in the order given: an earlier folder hides a later one.
    pub(crate) libraries: Vec<PathBuf>,
    /// Leave the embedded library out.
    pub(crate) only_given_libraries: bool,
    /// Where `ingest` writes; `None` means `.super-skills`.
    pub(crate) store: Option<PathBuf>,
}

/// A refused call: the `code` a program branches on and a message for a person.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
struct ToolError {
    code: &'static str,
    message: String,
}

impl ToolError {
    fn new(code: &'static str, message: impl Into<String>) -> ToolError {
        ToolError {
            code,
            message: message.into(),
        }
    }

    /// The refusal as the JSON text that both doors give: `{"code": ..., "message": ...}`.
    fn to_json(&self) -> String {
        serde_json::to_string(self).expect("a code and a message are JSON")
    }
}

impl From<SearchError> for ToolError {
    fn from(error: SearchError) -> ToolError {
        ToolError::new(error.code(), error.to_string())
    }
}

/// One `error:` line on stderr for a door that gives no answer, and the exit `code` it ends with.
fn fail(message: &str, code: u8) -> ExitCode {
    // The exit code says what happened; a closed stderr cannot change it.
    let _ = writeln!(io::stderr(), "error: {message}");
    ExitCode::from(code)
}

/// Runs the tool `name` with `arguments` over the served libraries.
///
/// # Errors
/// A [`ToolError`] with the code `unknown_tool` for a name that is no tool,
/// or the refusal of the tool itself.
fn tool(served: &Served, name: &str, arguments: &Value) -> Result<Value, ToolError> {
    match name {
        "head" => head::head(served, arguments),
        "search" => search::search(served, arguments),
        "describe" => describe::describe(served, arguments),
        "ingest" => ingest::ingest(served, arguments),
        other => Err(ToolError::new("unknown_tool", format!("no tool {other}"))),
    }
}
