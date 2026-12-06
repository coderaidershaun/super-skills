//! Entry function of the `call` command; a stub until its job builds it.

use crate::ServeOptions;
use std::process::ExitCode;

/// Runs one tool with JSON arguments from stdin; returns 0, 1 for a refusal, 2 for wrong use.
pub fn run(_tool: &str, _options: &ServeOptions) -> ExitCode {
    eprintln!("super-skills call: not built yet");
    ExitCode::from(1)
}
