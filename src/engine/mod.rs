//! The skill library engine: reads skill folders and their headers, checks skills against the
//! rules for their header and text, and searches a library with request forms.

pub mod check;
mod intents;
mod metadata;
mod optional_file;
mod references;
mod rules;
mod stdout;

pub use references::KnownSkills;
pub use rules::{Finding, Rule, Skill, SkillFile, check_skill};

use std::io;
use std::path::{Path, PathBuf};

use crate::search;
use stdout::StdoutError;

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
