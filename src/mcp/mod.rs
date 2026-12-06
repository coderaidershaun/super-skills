//! Entry function of the `mcp` command; a stub until its job builds it.

use crate::ServeOptions;
use std::process::ExitCode;

/// Serves the four tools over MCP on stdio and returns the exit code.
pub fn run(_options: &ServeOptions) -> ExitCode {
    eprintln!("super-skills mcp: not built yet");
    ExitCode::from(1)
}
