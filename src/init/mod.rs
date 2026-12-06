//! Entry function of the `init` command; a stub until its job builds it.

use crate::{Harness, InitMode};
use std::process::ExitCode;

/// Registers the server for one harness and returns the exit code.
pub fn run(_harness: Harness, _mode: InitMode) -> ExitCode {
    eprintln!("super-skills init: not built yet");
    ExitCode::from(1)
}
