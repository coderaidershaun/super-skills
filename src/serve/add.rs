//! Provides the `add` command, which copies whole skills, and on request every skill they link to, into the skills folder
//! of each harness, to support a person who knows the skill they want so that their harness lists it as its own.

use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use super::served::{Scan, Served};
use super::skill_folder::{holds_exactly, write};
use super::{ServeOptions, fail};
use crate::library::{ReadError, SKILL_FILE};

const ADDED: u8 = 0;
const REFUSED: u8 = 1;
const WRONG_USE: u8 = 2;

/// What `add` does to one skill folder of the project.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Action {
    Add,
    Replace,
    Unchanged,
}

/// One skill folder to write, with every file of the skill and its bytes.
pub(super) struct Planned {
    pub(super) folder: PathBuf,
    pub(super) action: Action,
    pub(super) files: Vec<(String, Vec<u8>)>,
}

/// Copies every file of each of `skills` into `<folder>/<skill>/` for each of `folders`, relative
/// to the current folder, and with `with_links` each skill that they link to, directly or not.
/// A folder that holds other bytes is replaced only with `force`. Every folder is checked before
/// the first write, so a refusal writes nothing.
pub(crate) fn run(
    skills: &[String],
    folders: &[&str],
    force: bool,
    dry_run: bool,
    with_links: bool,
    options: &ServeOptions,
) -> ExitCode {
    let served = match Served::open(options) {
        Ok(served) => served,
        Err(error) => return fail(&error.to_string(), WRONG_USE),
    };
    let planned = match served
        .scan()
        .map_err(|error| error.message)
        .and_then(|scan| {
            let skills = if with_links {
                scan.layers.with_links(skills)
            } else {
                each_once(skills)
            };
            plan(&scan, &skills, folders, force)
        }) {
        Ok(planned) => planned,
        Err(message) => return fail(&message, REFUSED),
    };
    for skill in &planned {
        let verb = match (skill.action, dry_run) {
            (Action::Unchanged, _) => "unchanged",
            (Action::Add, true) => "would add",
            (Action::Replace, true) => "would replace",
            (Action::Add, false) => "added",
            (Action::Replace, false) => "replaced",
        };
        if !dry_run && let Err(error) = write(skill) {
            let message = format!("cannot write {}: {error}", skill.folder.display());
            return fail(&message, REFUSED);
        }
        // A reader such as `head` that closes the pipe early must not stop the copies that are
        // left, so a line that stdout does not take is dropped.
        let _ = writeln!(io::stdout(), "{verb} {}", skill.folder.display());
    }
    ExitCode::from(ADDED)
}

/// `names` in their order, each once, so a skill named twice is planned and written once.
fn each_once(names: &[String]) -> Vec<String> {
    let mut once: Vec<String> = Vec::new();
    for name in names {
        if !once.contains(name) {
            once.push(name.clone());
        }
    }
    once
}

/// Reads every file of each skill and decides the action of each skill folder.
fn plan(
    scan: &Scan,
    skills: &[String],
    folders: &[&str],
    force: bool,
) -> Result<Vec<Planned>, String> {
    let entries = scan.entries(skills).map_err(|error| error.message)?;
    let mut planned = Vec::new();
    for entry in entries {
        let mut files = Vec::new();
        let paths =
            std::iter::once(SKILL_FILE).chain(entry.files.iter().map(|file| file.path.as_str()));
        for path in paths {
            let bytes = scan.read(entry, path).map_err(|error| match error {
                ReadError::NotFound => {
                    format!("cannot read {}/{path}: the file is not there", entry.name)
                }
                // The message already names the file.
                ReadError::Unreadable(message) => message,
            })?;
            files.push((path.to_owned(), bytes));
        }
        for folder in folders {
            let folder = Path::new(folder).join(&entry.name);
            let action = match holds_exactly(&folder, &files)
                .map_err(|error| format!("cannot read {}: {error}", folder.display()))?
            {
                None => Action::Add,
                Some(true) => Action::Unchanged,
                Some(false) if force => Action::Replace,
                Some(false) => {
                    return Err(format!(
                        "{} is there and holds other files than the skill; pass --force to \
                         replace it",
                        folder.display()
                    ));
                }
            };
            planned.push(Planned {
                folder,
                action,
                files: files.clone(),
            });
        }
    }
    Ok(planned)
}
