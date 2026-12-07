//! Entry function of the `check` command: checks one skill folder, or a folder of skill folders,
//! against the rules of a skill, prints the report and turns the result into the exit code (D6).

mod finding;
mod intents;
mod metadata;
mod references;
mod rules;
mod skills;

use std::io::{self, ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use crate::search;

/// The exit code when a rule is broken or a path cannot be checked.
const FAILED: u8 = 1;
/// The exit code when the path given is no folder and no `SKILL.md`.
const WRONG_USE: u8 = 2;

/// Checks the skills of `folder`: prints `ok <path>` for each skill that passes and
/// `<path>: <rule>: <what is wrong>` for each finding on stdout. A finding or a path that cannot
/// be checked gives one `error:` line on stderr and exit 1; a file that is not `SKILL.md` exit 2.
pub(crate) fn run(folder: &Path) -> ExitCode {
    let checked = skills::check(folder).and_then(|report| {
        print_lines(&report.lines)?;
        report.verdict()
    });
    match checked {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            let code = match error {
                SkillsError::NotSkillFile { .. } => WRONG_USE,
                _ => FAILED,
            };
            // The exit code says what happened; a closed stderr cannot change it.
            let _ = writeln!(io::stderr(), "error: {}", error_line(&error));
            ExitCode::from(code)
        }
    }
}

/// Writes each line to stdout. A reader such as `head` that closes the pipe early is a normal way
/// to use the command, not a failure: the lines it did not read are dropped.
fn print_lines(lines: &[String]) -> Result<(), SkillsError> {
    let mut stdout = io::stdout().lock();
    for line in lines {
        let written = writeln!(stdout, "{line}").and_then(|()| stdout.flush());
        match written {
            Ok(()) => {}
            Err(error) if error.kind() == ErrorKind::BrokenPipe => return Ok(()),
            Err(source) => return Err(SkillsError::Stdout { source }),
        }
    }
    Ok(())
}

/// The error and each of its sources, joined by `: `, as one line.
fn error_line(error: &SkillsError) -> String {
    let mut line = error.to_string();
    let mut source = std::error::Error::source(error);
    while let Some(cause) = source {
        line.push_str(&format!(": {cause}"));
        source = cause.source();
    }
    line
}

/// Failure of a check of skills.
#[derive(thiserror::Error, Debug)]
enum SkillsError {
    #[error("cannot read {}", path.display())]
    Read {
        path: PathBuf,
        #[source]
        source: io::Error,
    },

    #[error("{} does not exist", path.display())]
    Missing { path: PathBuf },

    #[error("{} is a folder with no SKILL.md and no skill folder in it", path.display())]
    NoSkillFile { path: PathBuf },

    #[error("{} is not named SKILL.md; give a SKILL.md file or a skill folder", path.display())]
    NotSkillFile { path: PathBuf },

    #[error("{findings} findings in {skills_with_findings} of {skills} skills")]
    Findings {
        findings: usize,
        skills_with_findings: usize,
        skills: usize,
    },

    #[error("failed to write to stdout")]
    Stdout {
        #[source]
        source: io::Error,
    },

    #[error(transparent)]
    Search(#[from] search::SearchError),
}

impl SkillsError {
    fn read(path: &Path) -> impl FnOnce(io::Error) -> SkillsError {
        let path = path.to_path_buf();
        move |source| SkillsError::Read { path, source }
    }
}
