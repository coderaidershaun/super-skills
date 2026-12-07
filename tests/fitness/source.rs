//! The source files of the package as text, for the fitness tests that guard a rule of the architecture.
//! No compiler checks those rules, so the tests read text, and they all find and name the files through this one reader.

use std::fs;
use std::path::Path;

/// One source file of the package.
pub struct SourceFile {
    /// The path from the package root, with `/` between its parts, as an assertion message names it.
    pub path: String,
    pub text: String,
}

impl SourceFile {
    /// Each line of the file with its number, counted from 1.
    pub fn lines(&self) -> impl Iterator<Item = (usize, &str)> {
        self.text
            .lines()
            .enumerate()
            .map(|(index, line)| (index + 1, line))
    }

    /// The numbered lines that hold code. A line that is only a comment is left out, because a
    /// comment may name in words what the code of its file must not name.
    pub fn code_lines(&self) -> impl Iterator<Item = (usize, &str)> {
        self.lines()
            .filter(|(_, line)| !line.trim_start().starts_with("//"))
    }

    /// The number of the line that holds the byte at `offset`, counted from 1.
    pub fn line_at(&self, offset: usize) -> usize {
        self.text[..offset].matches('\n').count() + 1
    }
}

/// Every `.rs` file below `folder`, which is a path from the package root, sorted by path.
pub fn rust_files(folder: &str) -> Vec<SourceFile> {
    files_with("rs", folder)
}

/// Every file below `folder`, at any depth, whose name ends with `.` and `extension`, sorted by path.
pub fn files_with(extension: &str, folder: &str) -> Vec<SourceFile> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files = Vec::new();
    add_files(root, &root.join(folder), extension, &mut files);
    files.sort_by(|one, other| one.path.cmp(&other.path));
    files
}

fn add_files(root: &Path, folder: &Path, extension: &str, files: &mut Vec<SourceFile>) {
    let entries = fs::read_dir(folder)
        .unwrap_or_else(|error| panic!("cannot list {}: {error}", folder.display()));
    for entry in entries {
        let path = entry.expect("an entry of a folder of the package").path();
        if path.is_dir() {
            add_files(root, &path, extension, files);
        } else if path.extension().is_some_and(|end| end == extension) {
            let text = fs::read_to_string(&path)
                .unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()));
            files.push(SourceFile {
                path: path_from(root, &path),
                text,
            });
        }
    }
}

fn path_from(root: &Path, path: &Path) -> String {
    let parts: Vec<_> = path
        .strip_prefix(root)
        .expect("a file below the package root")
        .components()
        .map(|part| part.as_os_str().to_string_lossy())
        .collect();
    parts.join("/")
}
