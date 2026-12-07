//! Serves a library of skills to agent orchestrators and finds the skills of a task with a deterministic search.
//! This root of the library crate declares the module of each job and of the data that the jobs share, and holds the types that the entry functions of the commands take.
//!
//! Priorities, in order: correctness (the deterministic match of skills to a task, by the search and over MCP), simplicity, extensibility (programming languages of the library, agent harnesses).
//! Never: answer the same request in two ways over the same version of the library.
//! Never: let a harness list the skills of the library as skills of its own.

pub mod check;
pub mod init;
pub(crate) mod library;
pub mod search;
pub mod serve;
pub(crate) mod vocabulary;

use std::path::PathBuf;

/// The options that `mcp` and `call` share (D3).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ServeOptions {
    /// Folders of skill folders, in the order given: an earlier folder hides a later one.
    pub libraries: Vec<PathBuf>,
    /// Leave the embedded library out.
    pub only_given_libraries: bool,
    /// Where `ingest` writes; `None` means `.super-skills`.
    pub store: Option<PathBuf>,
}

/// The agent harness that `init` registers the server in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Harness {
    Claude,
    Codex,
    Agy,
}

/// Whether `init` writes its files or only names them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InitMode {
    Write,
    DryRun,
}
