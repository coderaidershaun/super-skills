//! Entry function of the `check` command: checks one skill folder, or a folder of skill folders,
//! against the rules of a skill, and turns the result into the exit code (D6).

mod intents;
mod metadata;
mod optional_file;
mod references;
mod rules;
pub mod skills;
mod stdout;

pub use references::KnownSkills;
pub use rules::{Finding, Rule, Skill, SkillFile, check_skill};

use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use crate::search;
use stdout::StdoutError;

/// The exit code when a rule is broken or a path cannot be checked.
const FAILED: u8 = 1;
/// The exit code when the path given is no folder and no `SKILL.md`.
const WRONG_USE: u8 = 2;

/// Checks the skills of `folder`: prints `ok <path>` for each skill that passes and
/// `<path>: <rule>: <what is wrong>` for each finding on stdout. A finding or a path that cannot
/// be checked gives one `error:` line on stderr and exit 1; a file that is not `SKILL.md` exit 2.
pub fn run(folder: &Path) -> ExitCode {
    // The paths printed are the paths as written, so they are joined to no folder.
    match skills::run(Path::new(""), &[folder.to_path_buf()]) {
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
pub enum SkillsError {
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

    #[error(transparent)]
    Stdout(#[from] StdoutError),

    #[error(transparent)]
    Search(#[from] search::SearchError),
}

impl SkillsError {
    fn read(path: &Path) -> impl FnOnce(io::Error) -> SkillsError {
        let path = path.to_path_buf();
        move |source| SkillsError::Read { path, source }
    }
}
