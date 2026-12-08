//! Provides the `init` command to support setting up a project for one harness or for every harness
//! so that each harness starts the server with its own store and the person sees the steps left to take.

mod registration;
mod steps;

use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use registration::{Form, ParseError};
use steps::{TrustStep, UserRegistration};

/// What `init` knows of one agent harness. One more harness is one more row of [`HARNESSES`],
/// one more [`Form`] only when its registration file has a form of its own, and one more
/// [`TrustStep`] only when its trust step is more than one line of text.
struct Harness {
    /// The name on the command line.
    name: &'static str,
    /// The project file that the harness reads its MCP servers from, relative to the project.
    registration_file: &'static str,
    form: Form,
    /// The folder that `ingest` writes into, relative to the project.
    store: &'static str,
    /// The project folder the harness reads skills of its own from, which `add` writes into.
    skills_folder: &'static str,
    trust_step: TrustStep,
    /// How the person registers the server for the user, in every project, instead.
    user_registration: UserRegistration,
}

/// Every harness that `init` registers the server in, in the order that the command line lists them.
const HARNESSES: [Harness; 4] = [
    Harness {
        name: "claude",
        registration_file: ".mcp.json",
        form: Form::ClaudeJson,
        store: ".claude/super-skills",
        skills_folder: ".claude/skills",
        trust_step: TrustStep::Text(
            "Claude Code asks you to approve the project server super-skills at the next \
             interactive start of `claude` in this folder.",
        ),
        user_registration: UserRegistration::Command("claude mcp add --scope user"),
    },
    Harness {
        name: "codex",
        registration_file: ".codex/config.toml",
        form: Form::CodexToml,
        store: ".agents/super-skills",
        skills_folder: ".agents/skills",
        trust_step: TrustStep::TextAndCodexProjectTable(
            "Codex loads .codex/config.toml only in a trusted project. Trust this one: \
             start `codex` here and accept the trust prompt, or add these lines to \
             ~/.codex/config.toml:",
        ),
        user_registration: UserRegistration::Command("codex mcp add"),
    },
    Harness {
        name: "agy",
        registration_file: ".agents/mcp_config.json",
        form: Form::AgyJson,
        store: ".agents/super-skills",
        skills_folder: ".agents/skills",
        trust_step: TrustStep::Text(
            "Antigravity asks before each call of an MCP tool, and a headless `agy -p` run \
             denies it. Allow the server: add \"mcp(super-skills/*)\" to permissions.allow in \
             ~/.gemini/antigravity-cli/settings.json, or pass \
             --settings '{\"permissions\":{\"allow\":[\"mcp(super-skills/*)\"]}}' to one session.",
        ),
        user_registration: UserRegistration::Command("agy mcp add"),
    },
    Harness {
        name: "cursor",
        registration_file: ".cursor/mcp.json",
        form: Form::CursorJson,
        store: ".cursor/super-skills",
        skills_folder: ".cursor/skills",
        trust_step: TrustStep::Text(
            "Cursor loads a project server only once it is approved: run \
             `cursor-agent mcp enable super-skills` here, or approve it in Cursor. A headless \
             `cursor-agent -p` run rejects each MCP call that is not allowed: add \
             \"Mcp(super-skills:*)\" to permissions.allow in .cursor/cli.json or \
             ~/.cursor/cli-config.json.",
        ),
        user_registration: UserRegistration::Text(
            "copy the super-skills entry of .cursor/mcp.json into ~/.cursor/mcp.json",
        ),
    },
];

/// The skills folders that `add` writes into when no harness is named. Claude Code reads only
/// `.claude/skills`; Codex and Antigravity read `.agents/skills`; Cursor reads both, so it needs
/// no folder of its own here.
const DEFAULT_SKILLS_FOLDERS: [&str; 2] = [".claude/skills", ".agents/skills"];

/// The skills folder of each harness of `names`, each folder once, in the order of the table;
/// for no names, [`DEFAULT_SKILLS_FOLDERS`].
pub(crate) fn skills_folders(names: &[String]) -> Vec<&'static str> {
    if names.is_empty() {
        return DEFAULT_SKILLS_FOLDERS.to_vec();
    }
    let mut folders = Vec::new();
    for harness in HARNESSES
        .iter()
        .filter(|harness| names.iter().any(|name| name == harness.name))
    {
        if !folders.contains(&harness.skills_folder) {
            folders.push(harness.skills_folder);
        }
    }
    folders
}

/// The name of each harness, as the command line takes it.
pub(crate) fn harness_names() -> impl Iterator<Item = &'static str> {
    HARNESSES.iter().map(|harness| harness.name)
}

/// Whether `init` writes its files or only names them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum InitMode {
    Write,
    DryRun,
}

/// Why `init` stopped. Each error names the file it was about.
#[derive(Debug, thiserror::Error)]
enum InitError {
    #[error("cannot find the current folder: {0}")]
    CurrentFolder(std::io::Error),
    #[error("cannot read {path}: {source}")]
    Read {
        path: PathBuf,
        source: std::io::Error,
    },
    #[error("cannot parse {path}, left as it is: {source}")]
    Parse { path: PathBuf, source: ParseError },
    #[error("cannot write {path}: {source}")]
    Write {
        path: PathBuf,
        source: std::io::Error,
    },
    #[error("cannot write {path}: {source}; the temp file {temp} is left")]
    WriteLeftTemp {
        path: PathBuf,
        source: std::io::Error,
        temp: PathBuf,
    },
}

/// One file that a run writes, with its new bytes.
struct FileWrite {
    path: PathBuf,
    content: String,
}

/// Registers the server for the harness of `name`, one of [`harness_names`], or for every harness
/// when `name` is `None`, and returns the exit code.
pub(crate) fn run(name: Option<&str>, mode: InitMode) -> ExitCode {
    let harnesses: Vec<&Harness> = match name {
        Some(name) => vec![
            HARNESSES
                .iter()
                .find(|harness| harness.name == name)
                .expect("the command line takes only the name of a harness of the table"),
        ],
        None => HARNESSES.iter().collect(),
    };
    match init(&harnesses, mode) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            // The person gets exactly one line, whatever the parser put in its message.
            // The exit code says what happened; a closed stderr cannot change it.
            let _ = writeln!(
                std::io::stderr(),
                "super-skills init: {}",
                error.to_string().replace('\n', " ")
            );
            ExitCode::from(1)
        }
    }
}

/// Decides every write of every harness before the first one, so a file that cannot be parsed
/// stops the run with nothing written. A store that two harnesses share is planned once.
fn init(harnesses: &[&Harness], mode: InitMode) -> Result<(), InitError> {
    let project = std::env::current_dir().map_err(InitError::CurrentFolder)?;
    let mut planned: Vec<(PathBuf, Option<FileWrite>)> = Vec::new();
    for harness in harnesses {
        planned.push((
            PathBuf::from(harness.registration_file),
            planned_registration(harness)?,
        ));
        let gitignore = Path::new(harness.store).join(".gitignore");
        if !planned.iter().any(|(path, _)| *path == gitignore) {
            planned.push((gitignore, planned_gitignore(harness)?));
        }
    }
    // A reader such as `head` that closes the pipe early must not stop the writes that are left,
    // so a line that stdout does not take is dropped.
    let mut stdout = std::io::stdout().lock();
    for (path, file) in planned {
        let verb = match (file, mode) {
            (None, _) => "unchanged",
            (Some(_), InitMode::DryRun) => "would write",
            (Some(file), InitMode::Write) => {
                write_through_temp_file(&file)?;
                "wrote"
            }
        };
        let _ = writeln!(stdout, "{verb} {}", path.display());
    }
    for line in steps::lines(harnesses, &project) {
        let _ = writeln!(stdout, "{line}");
    }
    Ok(())
}

fn planned_registration(harness: &Harness) -> Result<Option<FileWrite>, InitError> {
    let path = PathBuf::from(harness.registration_file);
    let existing = match std::fs::read_to_string(&path) {
        Ok(text) => Some(text),
        Err(error) if error.kind() == ErrorKind::NotFound => None,
        Err(source) => return Err(InitError::Read { path, source }),
    };
    match registration::merge(harness.form, existing.as_deref(), harness.store) {
        Ok(content) => Ok(content.map(|content| FileWrite { path, content })),
        Err(source) => Err(InitError::Parse { path, source }),
    }
}

/// The store gets a `.gitignore` of `*` only when it has none; one that is there is the person's.
fn planned_gitignore(harness: &Harness) -> Result<Option<FileWrite>, InitError> {
    let path = Path::new(harness.store).join(".gitignore");
    match std::fs::symlink_metadata(&path) {
        Ok(_) => Ok(None),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(Some(FileWrite {
            path,
            content: "*\n".to_owned(),
        })),
        Err(source) => Err(InitError::Read { path, source }),
    }
}

/// Writes a temp file beside the target and renames it over the target, so a reader never sees half a file.
/// The temp file sits in the same folder, so the rename stays on one file system.
fn write_through_temp_file(file: &FileWrite) -> Result<(), InitError> {
    let write_error = |source| InitError::Write {
        path: file.path.clone(),
        source,
    };
    let folder = file.path.parent().unwrap_or(Path::new(""));
    if !folder.as_os_str().is_empty() {
        std::fs::create_dir_all(folder).map_err(write_error)?;
    }
    let file_name = file
        .path
        .file_name()
        .expect("every planned path ends in a file name")
        .to_string_lossy();
    let temp = folder.join(format!(".{file_name}.{}.tmp", std::process::id()));
    let written = std::fs::write(&temp, &file.content)
        .and_then(|()| keep_permissions(&file.path, &temp))
        .and_then(|()| std::fs::rename(&temp, &file.path));
    let Err(source) = written else {
        return Ok(());
    };
    match std::fs::remove_file(&temp) {
        Ok(()) => Err(write_error(source)),
        Err(cleanup) if cleanup.kind() == ErrorKind::NotFound => Err(write_error(source)),
        Err(_) => Err(InitError::WriteLeftTemp {
            path: file.path.clone(),
            source,
            temp,
        }),
    }
}

/// A file that is replaced keeps its permissions, so a private file stays private.
fn keep_permissions(target: &Path, temp: &Path) -> std::io::Result<()> {
    match std::fs::metadata(target) {
        Ok(metadata) => std::fs::set_permissions(temp, metadata.permissions()),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error),
    }
}
