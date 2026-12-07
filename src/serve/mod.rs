//! Serves the tools through two doors: one function takes a tool's name and its JSON arguments and
//! gives the answer or a refusal of the form `{code, message}`, which both doors write alike.

mod call;
mod describe;
mod head;
mod ingest;
mod mcp;
mod search;

pub(crate) use call::run as call;
pub(crate) use mcp::run as mcp;

use std::io::{self, Write};
use std::path::PathBuf;
use std::process::ExitCode;

use serde::Serialize;
use serde_json::Value;

use crate::library::{Embedded, Libraries, LibraryError};

/// The options that `mcp` and `call` share (D3).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct ServeOptions {
    /// Folders of skill folders, in the order given: an earlier folder hides a later one.
    pub libraries: Vec<PathBuf>,
    /// Leave the embedded library out.
    pub only_given_libraries: bool,
    /// Where `ingest` writes; `None` means `.super-skills`.
    pub store: Option<PathBuf>,
}

/// The libraries that every tool reads, opened once from the options of a door.
#[derive(Debug)]
pub(crate) struct Served {
    libraries: Libraries,
    /// Where `ingest` writes, relative to the `root` of each call.
    store: PathBuf,
}

impl Served {
    /// The folders of `options` in their order, then the embedded library
    /// unless `options` leaves it out.
    ///
    /// # Errors
    /// [`LibraryError::NoLibrary`] for a folder that does not exist or is not
    /// a folder.
    pub(crate) fn open(options: &ServeOptions) -> Result<Served, LibraryError> {
        let embedded = if options.only_given_libraries {
            Embedded::Left
        } else {
            Embedded::Last
        };
        let libraries = Libraries::open(&options.libraries, embedded)?;
        let store = options
            .store
            .clone()
            .unwrap_or_else(|| PathBuf::from(".super-skills"));
        Ok(Served { libraries, store })
    }
}

/// A refused call: the `code` a program branches on and a message for a person.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub(crate) struct ToolError {
    pub code: &'static str,
    pub message: String,
}

impl ToolError {
    fn new(code: &'static str, message: impl Into<String>) -> ToolError {
        ToolError {
            code,
            message: message.into(),
        }
    }

    /// The refusal as the JSON text that both doors give: `{"code": ..., "message": ...}`.
    pub(crate) fn to_json(&self) -> String {
        serde_json::to_string(self).expect("a code and a message are JSON")
    }
}

/// One `error:` line on stderr for a door that gives no answer, and the exit `code` it ends with.
pub(crate) fn fail(message: &str, code: u8) -> ExitCode {
    // The exit code says what happened; a closed stderr cannot change it.
    let _ = writeln!(io::stderr(), "error: {message}");
    ExitCode::from(code)
}

/// Runs the tool `name` with `arguments` over the served libraries.
///
/// # Errors
/// A [`ToolError`] with the code `unknown_tool` for a name that is no tool,
/// or the refusal of the tool itself.
pub(crate) fn tool(served: &Served, name: &str, arguments: &Value) -> Result<Value, ToolError> {
    match name {
        "head" => head::head(&served.libraries, arguments),
        "search" => search::search(&served.libraries, arguments),
        "describe" => describe::describe(&served.libraries, arguments),
        "ingest" => ingest::ingest(&served.libraries, &served.store, arguments),
        other => Err(ToolError::new("unknown_tool", format!("no tool {other}"))),
    }
}
