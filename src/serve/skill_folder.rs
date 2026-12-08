//! Provides the disk work of `add`, reading and writing one skill folder of the project, to support copying a skill by name
//! so that a folder is only ever left as it was, or holds exactly the skill's files.

use std::fs;
use std::io::{self, ErrorKind};
use std::path::Path;

use super::add::{Action, Planned};

/// `None` when nothing is at `folder`, else whether it is a plain folder that holds exactly
/// `files`, with the same bytes, and no other file.
pub(super) fn holds_exactly(
    folder: &Path,
    files: &[(String, Vec<u8>)],
) -> io::Result<Option<bool>> {
    match fs::symlink_metadata(folder) {
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
        Ok(metadata) if !metadata.is_dir() => return Ok(Some(false)),
        Ok(_) => {}
    }
    let mut on_disk = Vec::new();
    every_file_below(folder, folder, &mut on_disk)?;
    on_disk.sort();
    let mut wanted: Vec<&str> = files.iter().map(|(path, _)| path.as_str()).collect();
    wanted.sort_unstable();
    if on_disk != wanted {
        return Ok(Some(false));
    }
    for (path, bytes) in files {
        if fs::read(folder.join(path))? != *bytes {
            return Ok(Some(false));
        }
    }
    Ok(Some(true))
}

/// Every file below `folder`, as a path from `base` with `/` between its parts. A link counts as
/// a file, so a folder that holds one is never the same as the skill.
fn every_file_below(base: &Path, folder: &Path, files: &mut Vec<String>) -> io::Result<()> {
    for entry in fs::read_dir(folder)? {
        let path = entry?.path();
        if fs::symlink_metadata(&path)?.is_dir() {
            every_file_below(base, &path, files)?;
        } else {
            let relative = path.strip_prefix(base).expect("below the folder");
            files.push(relative.to_string_lossy().replace('\\', "/"));
        }
    }
    Ok(())
}

/// Writes the skill folder: a folder that is replaced is removed first, so no old file stays.
pub(super) fn write(skill: &Planned) -> io::Result<()> {
    match skill.action {
        Action::Unchanged => return Ok(()),
        Action::Replace => match fs::symlink_metadata(&skill.folder) {
            Ok(metadata) if metadata.is_dir() => fs::remove_dir_all(&skill.folder)?,
            Ok(_) => fs::remove_file(&skill.folder)?,
            Err(error) => return Err(error),
        },
        Action::Add => {}
    }
    for (path, bytes) in &skill.files {
        let file = skill.folder.join(path);
        fs::create_dir_all(file.parent().expect("a file of a skill has a folder"))?;
        fs::write(file, bytes)?;
    }
    Ok(())
}
