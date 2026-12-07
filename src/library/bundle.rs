//! The skill library of this repo, embedded in the binary so that `cargo install` needs no
//! other file, and so that a check knows every file an embedded skill may name.

use std::path::{Path, PathBuf};

use include_dir::{Dir, include_dir};

static EMBEDDED_LIBRARY: Dir = include_dir!("$CARGO_MANIFEST_DIR/library");

/// The folder, relative to the repo root, of the embedded library.
pub(super) const LIBRARY_ROOT: &str = "library";

/// List every embedded file, paired with its contents, as a path relative to
/// the repo root: `library/<skill>/<file>`. A file or folder whose name starts
/// with `.` is left out, at any depth below the root.
#[must_use]
pub(super) fn walk() -> Vec<(PathBuf, &'static [u8])> {
    let mut entries = Vec::new();
    walk_dir(&EMBEDDED_LIBRARY, Path::new(LIBRARY_ROOT), &mut entries);
    entries
}

fn walk_dir(
    dir: &'static Dir<'static>,
    root_folder: &Path,
    entries: &mut Vec<(PathBuf, &'static [u8])>,
) {
    // File::path() is relative to the include_dir! root, not to `dir`, so it
    // is joined onto the root's folder name and never onto a per-level prefix.
    for file in dir.files().filter(|file| !is_hidden(file.path())) {
        entries.push((root_folder.join(file.path()), file.contents()));
    }
    for subdir in dir.dirs().filter(|subdir| !is_hidden(subdir.path())) {
        walk_dir(subdir, root_folder, entries);
    }
}

/// True for a name that starts with `.`, such as the `.DS_Store` file that
/// macOS leaves in a folder, or the `.gitkeep` of an empty library. Such a
/// file is never part of a skill.
fn is_hidden(path: &Path) -> bool {
    path.file_name()
        .is_some_and(|name| name.as_encoded_bytes().starts_with(b"."))
}

#[cfg(test)]
mod tests {
    use include_dir::{DirEntry, File};

    use super::*;

    static NESTED_HIDDEN: [DirEntry<'static>; 2] = [
        DirEntry::File(File::new("skill/.DS_Store", b"x")),
        DirEntry::File(File::new("skill/SKILL.md", b"x")),
    ];
    static HIDDEN_FOLDER: [DirEntry<'static>; 1] =
        [DirEntry::File(File::new(".hidden/SKILL.md", b"x"))];
    static ROOT_ENTRIES: [DirEntry<'static>; 4] = [
        DirEntry::File(File::new(".DS_Store", b"x")),
        DirEntry::File(File::new("README.md", b"x")),
        DirEntry::Dir(Dir::new("skill", &NESTED_HIDDEN)),
        DirEntry::Dir(Dir::new(".hidden", &HIDDEN_FOLDER)),
    ];
    static ROOT: Dir<'static> = Dir::new("", &ROOT_ENTRIES);

    // The real bundle may hold no hidden file, so this is the only test that
    // fails if the walk stops skipping them.
    #[test]
    fn walk_skips_hidden_files_and_folders_at_any_depth() {
        let mut entries = Vec::new();
        walk_dir(&ROOT, Path::new(LIBRARY_ROOT), &mut entries);
        let paths: Vec<PathBuf> = entries.into_iter().map(|(path, _)| path).collect();

        assert_eq!(
            paths,
            [
                PathBuf::from("library/README.md"),
                PathBuf::from("library/skill/SKILL.md")
            ]
        );
    }
}
