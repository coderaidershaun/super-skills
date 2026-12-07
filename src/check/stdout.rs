//! Prints a command's output to stdout. Kept in one place so every command
//! treats a reader that stops early the same way.

use std::io::{self, ErrorKind, Write};

/// Failure to write the output of a command.
#[derive(thiserror::Error, Debug)]
#[error("failed to write to stdout")]
pub(super) struct StdoutError {
    #[source]
    source: io::Error,
}

/// Write `line` to stdout followed by a newline. A reader such as `head`
/// closing the pipe early is a normal way to use a command, not a failure.
///
/// # Errors
/// [`StdoutError`] if the line cannot be written.
pub(super) fn print_line_to_stdout(line: &str) -> Result<(), StdoutError> {
    let mut stdout = io::stdout().lock();
    let written = stdout
        .write_all(format!("{line}\n").as_bytes())
        .and_then(|()| stdout.flush());
    match written {
        Err(source) if source.kind() == ErrorKind::BrokenPipe => Ok(()),
        other => other.map_err(|source| StdoutError { source }),
    }
}
