//! Library crate of super-skills: the engine, the four tools and the entry function of each command.
//! The types here are the arguments of those entry functions, so `src/cli.rs` converts into them.

pub mod call;
pub mod check;
pub mod engine;
pub mod init;
pub mod mcp;
pub mod tool;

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
