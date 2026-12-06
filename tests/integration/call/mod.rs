//! Integration tests of the tools through `super-skills call`: each call starts the binary
//! once, writes the arguments on stdin and reads one JSON line.

mod errors;
mod head;
mod served_set;
mod shadowing;
mod skipped;

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::call_tool;

pub(super) fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/skills-serve")
        .join(name)
}

pub(super) fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

pub(super) fn copy_tree(from: &Path, to: &Path) {
    fs::create_dir_all(to).expect("make folder");
    for entry in fs::read_dir(from).expect("read folder") {
        let entry = entry.expect("entry");
        let target = to.join(entry.file_name());
        if entry.file_type().expect("file type").is_dir() {
            copy_tree(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), target).expect("copy file");
        }
    }
}

/// The `call` door over a fixed list of library folders, served alone.
pub(super) struct Door {
    libraries: Vec<PathBuf>,
}

impl Door {
    pub(super) fn over(libraries: &[&Path]) -> Door {
        Door {
            libraries: libraries.iter().map(|path| path.to_path_buf()).collect(),
        }
    }

    /// The raw answer line of one call and whether the door refused it.
    pub(super) fn call_text(&self, tool: &str, arguments: &Value) -> (bool, String) {
        let libraries: Vec<&Path> = self.libraries.iter().map(PathBuf::as_path).collect();
        let output = call_tool(tool, &libraries, &arguments.to_string());
        let stderr = String::from_utf8_lossy(&output.stderr);
        let is_error = match output.status.code() {
            Some(0) => false,
            Some(1) => true,
            other => panic!("call {tool} exited with {other:?}: {stderr}"),
        };
        let line = String::from_utf8(output.stdout).expect("UTF-8");
        let text = line.strip_suffix('\n').expect("one line");
        assert!(!text.contains('\n'), "more than one line: {line}");
        (is_error, text.to_owned())
    }

    /// The answer of one call, parsed, and whether the door refused it.
    pub(super) fn call(&self, tool: &str, arguments: &Value) -> (bool, Value) {
        let (is_error, text) = self.call_text(tool, arguments);
        let value = serde_json::from_str(&text).expect("the line is JSON");
        (is_error, value)
    }

    pub(super) fn head(&self) -> Value {
        let (is_error, value) = self.call("head", &json!({}));
        assert!(!is_error, "head failed: {value}");
        value
    }
}
