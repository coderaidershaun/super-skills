//! Provides the integration tests of `super-skills check` over committed fixtures, temp copies and written skills,
//! to support the rules of a skill so that each rule is tried on the disk as a user's skills lie there.

mod intents;
mod metadata;
mod rules;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// The folder that the paths of the committed fixtures start from.
fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// One run of `super-skills check <path>` from `cwd`.
fn check(cwd: &Path, path: &str) -> Output {
    Command::new(env!("CARGO_BIN_EXE_super-skills"))
        .current_dir(cwd)
        .args(["check", path])
        .output()
        .expect("run super-skills check")
}

fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().expect("file has a folder")).expect("make folder");
    fs::write(path, text).expect("write file");
}

fn text_of(bytes: &[u8]) -> String {
    String::from_utf8(bytes.to_vec()).expect("utf8 output")
}

/// Copies every file at or below `from` to the same place below `to`.
fn copy_folder(from: &Path, to: &Path) {
    for entry in fs::read_dir(from).expect("read a fixture folder") {
        let path = entry.expect("read a fixture entry").path();
        let target = to.join(path.file_name().expect("a file name"));
        if path.is_dir() {
            copy_folder(&path, &target);
        } else {
            write(
                &target,
                &fs::read_to_string(&path).expect("read a fixture file"),
            );
        }
    }
}
