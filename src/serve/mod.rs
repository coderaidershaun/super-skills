//! Provides the tools through two doors, MCP and `call`, and the person's commands `list` and `add` over the same libraries,
//! to support orchestrators and people alike so that every way in reads one version of the library and refuses alike.

mod add;
mod call;
mod describe;
mod head;
mod ingest;
mod list;
mod mcp;
mod search;
mod served;
mod skill_folder;
mod store;

pub(crate) use add::run as add;
pub(crate) use call::run as call;
pub(crate) use list::run as list;
pub(crate) use mcp::run as mcp;

use std::io::{self, Write};
use std::path::PathBuf;
use std::process::ExitCode;

use serde::Serialize;
use serde_json::Value;

use crate::search::{Layer, SearchError};
use served::Served;

/// The name of each layer of a skill, as `list` prints it and `--layer` takes it.
pub(crate) fn layer_names() -> impl Iterator<Item = &'static str> {
    Layer::ALL.into_iter().map(Layer::name)
}

/// The most bytes of an answer of `describe` or `ingest`, so that no harness diverts it to a file.
const MAX_ANSWER_BYTES: usize = 10_000;

/// The options that `mcp` and `call` share (D3).
#[derive(Debug, Default)]
pub(crate) struct ServeOptions {
    /// Folders of skill folders, in the order given: an earlier folder hides a later one.
    pub(crate) libraries: Vec<PathBuf>,
    /// Leave the embedded library out.
    pub(crate) only_given_libraries: bool,
    /// Where `ingest` writes; `None` means `.super-skills`.
    pub(crate) store: Option<PathBuf>,
}

/// A refused call: the `code` a program branches on and a message for a person.
#[derive(Debug, PartialEq, Serialize)]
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
    /// The message is the error and each of its sources, joined by `: `, so the caller reads why.
    fn from(error: SearchError) -> ToolError {
        let mut message = error.to_string();
        let mut source = std::error::Error::source(&error);
        while let Some(cause) = source {
            message.push_str(&format!(": {cause}"));
            source = cause.source();
        }
        ToolError::new(error.code(), message)
    }
}

/// One `error:` line on stderr for a door that gives no answer, and the exit `code` it ends with.
fn fail(message: &str, code: u8) -> ExitCode {
    // The exit code says what happened; a closed stderr cannot change it.
    let _ = writeln!(io::stderr(), "error: {message}");
    ExitCode::from(code)
}

/// The name of each tool, in the order a caller uses them.
const TOOL_NAMES: [&str; 4] = ["head", "search", "describe", "ingest"];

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
        other => Err(ToolError::new(
            "unknown_tool",
            format!(
                "no tool {other}; the tools are {}, each with its JSON arguments on stdin",
                TOOL_NAMES.join(", ")
            ),
        )),
    }
}
