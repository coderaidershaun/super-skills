//! The temp project of the init tests: a project folder, a separate empty home folder,
//! a run of the binary in it, and a snapshot of every path it holds.

use std::collections::BTreeMap;
use std::path::Path;
use std::process::Output;

use assert_cmd::Command;
use tempfile::TempDir;

/// A temp project folder and a separate temp home folder that every run gets as `HOME`.
pub struct Project {
    root: TempDir,
    home: TempDir,
}

impl Project {
    pub fn new() -> Self {
        Project {
            root: TempDir::new().expect("temp project folder"),
            home: TempDir::new().expect("temp home folder"),
        }
    }

    pub fn path(&self) -> &Path {
        self.root.path()
    }

    pub fn write(&self, relative: &str, content: &str) {
        let path = self.path().join(relative);
        std::fs::create_dir_all(path.parent().expect("file in a folder")).expect("make folder");
        std::fs::write(path, content).expect("write input file");
    }

    pub fn read(&self, relative: &str) -> String {
        std::fs::read_to_string(self.path().join(relative)).expect("read file")
    }

    /// Runs the binary in the project and checks after it that the temp home folder is still empty.
    pub fn run(&self, args: &[&str]) -> Output {
        let output = Command::cargo_bin("super-skills")
            .expect("binary")
            .args(args)
            .current_dir(self.path())
            .env("HOME", self.home.path())
            .output()
            .expect("run binary");
        let home_entries = std::fs::read_dir(self.home.path())
            .expect("read temp home")
            .count();
        assert_eq!(home_entries, 0, "{args:?} wrote under the home folder");
        output
    }

    /// Runs the binary in the project with a stdout that no one reads, as `| head -0` leaves it,
    /// so every line it prints fails with a broken pipe. Returns the exit code.
    pub fn run_with_closed_stdout(&self, args: &[&str]) -> Option<i32> {
        let (reader, writer) = std::io::pipe().expect("make a pipe");
        drop(reader);
        let status = std::process::Command::new(env!("CARGO_BIN_EXE_super-skills"))
            .args(args)
            .current_dir(self.path())
            .env("HOME", self.home.path())
            .stdout(writer)
            .stderr(std::process::Stdio::null())
            .status()
            .expect("run binary");
        status.code()
    }

    /// Every path below the project, folders with a trailing `/`, each with the bytes of its file.
    pub fn snapshot(&self) -> BTreeMap<String, Vec<u8>> {
        let mut paths = BTreeMap::new();
        collect(self.path(), self.path(), &mut paths);
        paths
    }
}

fn collect(root: &Path, folder: &Path, paths: &mut BTreeMap<String, Vec<u8>>) {
    for entry in std::fs::read_dir(folder).expect("read folder") {
        let path = entry.expect("folder entry").path();
        let relative = path
            .strip_prefix(root)
            .expect("below root")
            .to_string_lossy()
            .into_owned();
        if path.is_dir() {
            paths.insert(format!("{relative}/"), Vec::new());
            collect(root, &path, paths);
        } else {
            paths.insert(relative, std::fs::read(&path).expect("read file"));
        }
    }
}

pub fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

pub fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}
