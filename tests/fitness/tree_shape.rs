//! The shape of the tree of source files: no file is longer than the line limit, no folder of `src/` holds fewer than two children, and every file opens with a comment of one or two lines that says what it is for.
//! No compiler and no other test reads the size of a file or its opening comment, and the map of the codebase that a reader starts from is only as true as those comments are present.

use std::fs;
use std::path::{Path, PathBuf};

use crate::source::{SourceFile, rust_files};

/// The most lines of one `.rs` file.
const MAX_LINES: usize = 500;

/// The most lines of the opening comment of one `.rs` file (`AGENTS.md`).
const MAX_COMMENT_LINES: usize = 2;

/// The folders whose `.rs` files keep to the line limit.
const SIZED: [&str; 3] = ["src", "tests", "client"];

/// The folder of the shell scripts of the package. Its `.sh` files keep to the line limit too.
const SCRIPTS: &str = "scripts";

/// The folders whose `.rs` files open with a comment.
const COMMENTED: [&str; 3] = ["src", "tests", "client/src"];

/// The data of the tests. It holds no source file of the package, so no rule of this file reads it.
const FIXTURES: &str = "tests/fixtures/";

/// Every `.rs` file of the package below `folders`.
fn source_files(folders: &[&str]) -> Vec<SourceFile> {
    folders
        .iter()
        .flat_map(|folder| rust_files(folder))
        .filter(|file| !file.path.starts_with(FIXTURES))
        .collect()
}

/// Each folder below `folder`, sorted.
fn folders_below(folder: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for path in entries(folder) {
        if path.is_dir() {
            found.extend(folders_below(&path));
            found.push(path);
        }
    }
    found.sort();
    found
}

fn entries(folder: &Path) -> Vec<PathBuf> {
    fs::read_dir(folder)
        .unwrap_or_else(|error| panic!("cannot list {}: {error}", folder.display()))
        .map(|entry| entry.expect("an entry of a folder of the package").path())
        .collect()
}

#[test]
fn no_source_file_is_longer_than_the_line_limit() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));

    let mut too_long: Vec<String> = source_files(&SIZED)
        .iter()
        .filter_map(|file| {
            let lines = file.text.lines().count();
            (lines > MAX_LINES).then(|| format!("{} has {lines} lines", file.path))
        })
        .collect();
    for script in entries(&root.join(SCRIPTS)) {
        // A script is a `.sh` file. Another entry, such as a file that the system writes into the
        // folder, is none.
        if script.extension().is_none_or(|end| end != "sh") {
            continue;
        }
        let lines = fs::read_to_string(&script)
            .unwrap_or_else(|error| panic!("cannot read {}: {error}", script.display()))
            .lines()
            .count();
        if lines > MAX_LINES {
            too_long.push(format!(
                "{} has {lines} lines",
                script.strip_prefix(root).unwrap_or(&script).display()
            ));
        }
    }

    assert!(
        too_long.is_empty(),
        "a `.rs` file or a `.sh` script has at most {MAX_LINES} lines, so that a reader can hold the whole of it:\n{}\n\
         Split the file by what its parts are for, each part in a file that says so in its opening comment. Do not raise the limit.",
        too_long.join("\n")
    );
}

#[test]
fn no_folder_of_src_holds_fewer_than_two_modules_beside_its_mod_rs() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));

    let mut lonely = Vec::new();
    for folder in folders_below(&root.join("src")) {
        // A child is a module: a folder, or a `.rs` file. Another file makes no module.
        let others: Vec<String> = entries(&folder)
            .iter()
            .filter(|entry| entry.is_dir() || entry.extension().is_some_and(|end| end == "rs"))
            .filter(|entry| !entry.ends_with("mod.rs"))
            .map(|entry| {
                entry
                    .strip_prefix(&folder)
                    .unwrap_or(entry)
                    .display()
                    .to_string()
            })
            .collect();
        if others.len() < 2 {
            lonely.push(format!(
                "{} holds only {others:?} beside its `mod.rs`",
                folder.strip_prefix(root).unwrap_or(&folder).display()
            ));
        }
    }

    assert!(
        lonely.is_empty(),
        "a folder of src/ with fewer than two children adds a level to the tree that tells a reader nothing:\n{}\n\
         Keep the module as one file beside its parent until it has two parts, or move the code of the child into the `mod.rs`.",
        lonely.join("\n")
    );
}

/// The lines of the opening comment of `text`: the `//!` lines from the top of the file up to the
/// first line that is a bare `//!` or is no such comment.
fn opening_comment(text: &str) -> Vec<&str> {
    text.lines()
        .take_while(|line| line.starts_with("//! "))
        .collect()
}

#[test]
fn every_source_file_opens_with_a_comment_that_says_what_it_is_for() {
    let silent: Vec<String> = source_files(&COMMENTED)
        .iter()
        .filter_map(|file| {
            let first = file.text.lines().next().unwrap_or_default();
            let says_something = first
                .strip_prefix("//! ")
                .is_some_and(|words| words.chars().any(char::is_alphabetic));
            (!says_something).then(|| format!("{} opens with `{first}`", file.path))
        })
        .collect();

    assert!(
        silent.is_empty(),
        "the first line of a `.rs` file starts with `//! ` and says in words what the file is for, because the map of the codebase prints that sentence:\n{}\n\
         Write one or two lines of `//!` comment at the very top of the file: why it exists, not what its name already says.",
        silent.join("\n")
    );
}

#[test]
fn the_opening_comment_of_a_source_file_is_one_or_two_lines() {
    let long: Vec<String> = source_files(&COMMENTED)
        .iter()
        .filter_map(|file| {
            let lines = opening_comment(&file.text).len();
            (lines > MAX_COMMENT_LINES)
                .then(|| format!("{} opens with a comment of {lines} lines", file.path))
        })
        .collect();

    assert!(
        long.is_empty(),
        "the opening comment of a `.rs` file has at most {MAX_COMMENT_LINES} lines, as AGENTS.md says, so that a reader takes in what the file is for at one look:\n{}\n\
         Say it in one or two lines. What else a reader must know goes after a bare `//!` line, or on the item it is about.",
        long.join("\n")
    );
}
