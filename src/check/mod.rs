//! Entry function of the `check` command; a stub until its job builds it.

use std::path::Path;
use std::process::ExitCode;

/// Checks a folder of skills and returns the exit code.
pub fn run(_folder: &Path) -> ExitCode {
    eprintln!("super-skills check: not built yet");
    ExitCode::from(1)
}
