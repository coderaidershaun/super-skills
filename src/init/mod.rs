//! Entry function of the `init` command (D9): registers the server in the project in the current folder
//! for one harness, makes the store folder, and prints the steps that only the person can take.

mod registration;
mod steps;

use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use registration::{Form, ParseError};

/// The agent harness that `init` registers the server in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Harness {
    Claude,
    Codex,
    Agy,
}

/// Whether `init` writes its files or only names them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum InitMode {
    Write,
    DryRun,
}

/// The files of one harness, relative to the project.
struct Layout {
    registration_file: &'static str,
    form: Form,
    store: &'static str,
}

impl Layout {
    fn of(harness: Harness) -> Self {
        match harness {
            Harness::Claude => Layout {
                registration_file: ".mcp.json",
                form: Form::ClaudeJson,
                store: ".claude/super-skills",
            },
            Harness::Codex => Layout {
                registration_file: ".codex/config.toml",
                form: Form::CodexToml,
                store: ".agents/super-skills",
            },
            Harness::Agy => Layout {
                registration_file: ".agents/mcp_config.json",
                form: Form::AgyJson,
                store: ".agents/super-skills",
            },
        }
    }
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

/// Registers the server for one harness and returns the exit code.
pub(crate) fn run(harness: Harness, mode: InitMode) -> ExitCode {
    match init(harness, mode) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            // The person gets exactly one line, whatever the parser put in its message.
            eprintln!(
                "super-skills init: {}",
                error.to_string().replace('\n', " ")
            );
            ExitCode::from(1)
        }
    }
}

/// Decides every write before the first one, so a file that cannot be parsed stops the run with nothing written.
fn init(harness: Harness, mode: InitMode) -> Result<(), InitError> {
    let project = std::env::current_dir().map_err(InitError::CurrentFolder)?;
    let layout = Layout::of(harness);
    let registration = planned_registration(&layout)?;
    let gitignore = planned_gitignore(&layout)?;
    for (path, planned) in [
        (Path::new(layout.registration_file), registration),
        (&Path::new(layout.store).join(".gitignore"), gitignore),
    ] {
        match (planned, mode) {
            (None, _) => println!("unchanged {}", path.display()),
            (Some(_), InitMode::DryRun) => println!("would write {}", path.display()),
            (Some(file), InitMode::Write) => {
                write_through_temp_file(&file)?;
                println!("wrote {}", file.path.display());
            }
        }
    }
    for line in steps::lines(harness, &project, layout.store) {
        println!("{line}");
    }
    Ok(())
}

fn planned_registration(layout: &Layout) -> Result<Option<FileWrite>, InitError> {
    let path = PathBuf::from(layout.registration_file);
    let existing = match std::fs::read_to_string(&path) {
        Ok(text) => Some(text),
        Err(error) if error.kind() == ErrorKind::NotFound => None,
        Err(source) => return Err(InitError::Read { path, source }),
    };
    match registration::merge(layout.form, existing.as_deref(), layout.store) {
        Ok(content) => Ok(content.map(|content| FileWrite { path, content })),
        Err(source) => Err(InitError::Parse { path, source }),
    }
}

/// The store gets a `.gitignore` of `*` only when it has none; one that is there is the person's.
fn planned_gitignore(layout: &Layout) -> Result<Option<FileWrite>, InitError> {
    let path = Path::new(layout.store).join(".gitignore");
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
