//! Provides a library of skills and a deterministic search over it to support agent orchestrators and the people who run them so that each task gets the same skills every time.
//! This root holds the one promise of the crate, the function `run`, and declares the module of each job and of the data that the jobs share.
//!
//! Priorities, in order: correctness (the deterministic match of skills to a task, by the search and over MCP), simplicity, extensibility (programming languages of the library, agent harnesses).
//! Never: answer the same request in two ways over the same version of the library.
//! Never: let a harness list the skills of the library as skills of its own, unless a person asks for it by name with `add`.

#![deny(unreachable_pub)]

mod check;
mod cli;
mod init;
mod library;
mod search;
mod serve;
mod vocabulary;

pub use cli::run;
