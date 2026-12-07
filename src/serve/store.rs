//! The store on disk that the tool `ingest` writes: each copy that the store lacks, written through
//! a temp file and a rename, and the refusal of a store that holds something else or is unwritable.

use std::fs::{self, OpenOptions};
use std::io::{self, ErrorKind, Write};
use std::path::Path;

use super::ToolError;
use crate::library::sha256_hex;

/// The store is a cache, never a part of the project's history.
const GITIGNORE: &[u8] = b"*\n";

/// One file to copy, with the bytes the library serves.
#[derive(Debug)]
pub(super) struct FileCopy<'a> {
    pub(super) skill: &'a str,
    pub(super) file: &'a str,
    pub(super) bytes: Vec<u8>,
    pub(super) sha256: String,
}

/// Writes each copy that the store lacks, below `version_folder` of `root`. Every place is checked
/// before the first write; a temp file that the call did not make, a refused write, or a place
/// that changes during the call can still end the call after the `.gitignore`, folders or earlier
/// copies are written.
pub(super) fn store_copies(
    root: &Path,
    store: &Path,
    version_folder: &Path,
    copies: &[FileCopy],
) -> Result<(), ToolError> {
    for copy in copies {
        check_place(root, version_folder, copy)?;
    }
    make_folders(root, store)?;
    write_new(&root.join(store).join(".gitignore"), GITIGNORE)?;
    for copy in copies {
        let file = version_folder.join(copy.skill).join(copy.file);
        let folder = file.parent().expect("a file of the store has a folder");
        make_folders(root, folder)?;
        write_new(&root.join(&file), &copy.bytes)?;
    }
    Ok(())
}

/// Refuses the call when the place of `copy` in the store holds anything but nothing or the same
/// bytes: other bytes, or a link on the way to it, which is never followed.
fn check_place(root: &Path, version_folder: &Path, copy: &FileCopy) -> Result<(), ToolError> {
    let file = version_folder.join(copy.skill).join(copy.file);
    let mut path = root.to_path_buf();
    for component in file.components() {
        path.push(component);
        let metadata = match fs::symlink_metadata(&path) {
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(()),
            Err(error) => return Err(unwritable(&path, &error)),
            Ok(metadata) => metadata,
        };
        let is_file = path == root.join(&file);
        if is_file && !metadata.is_file() {
            return Err(store_changed(&path, "is not a plain file"));
        }
        if !is_file && !metadata.is_dir() {
            return Err(store_changed(&path, "is not a plain folder"));
        }
    }
    let bytes = fs::read(&path).map_err(|error| unwritable(&path, &error))?;
    if sha256_hex(&bytes) != copy.sha256 {
        return Err(store_changed(
            &path,
            "holds other bytes than the library serves",
        ));
    }
    Ok(())
}

/// Makes each missing folder of `relative` below `root`. A folder that another writer made first
/// is fine; a link that took its place is not.
fn make_folders(root: &Path, relative: &Path) -> Result<(), ToolError> {
    let mut path = root.to_path_buf();
    for component in relative.components() {
        path.push(component);
        match fs::create_dir(&path) {
            Ok(()) => {}
            Err(error) if error.kind() == ErrorKind::AlreadyExists => {
                let metadata =
                    fs::symlink_metadata(&path).map_err(|error| unwritable(&path, &error))?;
                if !metadata.is_dir() {
                    return Err(store_changed(&path, "is not a plain folder"));
                }
            }
            Err(error) => return Err(unwritable(&path, &error)),
        }
    }
    Ok(())
}

/// Writes `bytes` to `path` when nothing is there, through a temp file and a rename, so no reader
/// ever sees half a file. Two writers of one path write the same bytes, so the last rename wins
/// with no harm.
fn write_new(path: &Path, bytes: &[u8]) -> Result<(), ToolError> {
    match fs::symlink_metadata(path) {
        Ok(_) => return Ok(()),
        Err(error) if error.kind() == ErrorKind::NotFound => {}
        Err(error) => return Err(unwritable(path, &error)),
    }
    let name = path
        .file_name()
        .expect("a path of the store ends in a file name")
        .to_string_lossy();
    let temp = path.with_file_name(format!(".{name}.{}.tmp", std::process::id()));
    // `create_new` never opens a file or a link that is already there; such a file is not this
    // call's, so it is left.
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temp)
        .map_err(|error| match error.kind() {
            ErrorKind::AlreadyExists => {
                store_changed(&temp, "is there, and this call did not make it")
            }
            _ => unwritable(&temp, &error),
        })?;
    let written = file.write_all(bytes);
    drop(file);
    let written = written.and_then(|()| fs::rename(&temp, path));
    let Err(error) = written else {
        return Ok(());
    };
    match fs::remove_file(&temp) {
        Ok(()) => Err(unwritable(path, &error)),
        Err(cleanup) if cleanup.kind() == ErrorKind::NotFound => Err(unwritable(path, &error)),
        Err(cleanup) => Err(ToolError::new(
            UNWRITABLE,
            format!(
                "{} cannot be written ({error}), and its temp file {} stays ({cleanup})",
                path.display(),
                temp.display()
            ),
        )),
    }
}

/// A store that holds something else in the place of a file or folder of this call: a person must
/// look at the store, which is a cache they may delete.
fn store_changed(path: &Path, what: &str) -> ToolError {
    ToolError::new("store_changed", format!("{} {what}", path.display()))
}

/// The code of a store that the system does not let the server use, such as a folder with no
/// write permission or a full disk, whatever the store holds.
const UNWRITABLE: &str = "unwritable";

fn unwritable(path: &Path, error: &io::Error) -> ToolError {
    ToolError::new(
        UNWRITABLE,
        format!("{} cannot be used: {error}", path.display()),
    )
}
