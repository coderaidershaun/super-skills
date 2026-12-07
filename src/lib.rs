//! Serves a library of skills to agent orchestrators and finds the skills of a task with a deterministic search.
//! This root holds the one promise of the crate, the function `run`, and declares the module of each job and of the data that the jobs share.
//!
//! Priorities, in order: correctness (the deterministic match of skills to a task, by the search and over MCP), simplicity, extensibility (programming languages of the library, agent harnesses).
//! Never: answer the same request in two ways over the same version of the library.
//! Never: let a harness list the skills of the library as skills of its own.

#![deny(unreachable_pub)]

mod check;
mod cli;
mod init;
mod library;
/// No promise: the names that the tests of this package read. It may change with any version.
#[doc(hidden)]
pub mod search;
mod serve;
mod vocabulary;

pub use cli::run;
