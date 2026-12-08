//! Provides tests of the command line as a whole, the six commands that `--help` lists and `--version`,
//! to support the README's table of commands so that a command added or removed fails here first.

use assert_cmd::Command;
use tempfile::TempDir;

/// Runs the binary in an empty folder with an empty home folder.
fn run(args: &[&str]) -> (std::process::Output, TempDir) {
    let sandbox = TempDir::new().expect("temp folder");
    let output = Command::cargo_bin("super-skills")
        .expect("binary")
        .args(args)
        .current_dir(sandbox.path())
        .env("HOME", sandbox.path())
        .output()
        .expect("run binary");
    (output, sandbox)
}

#[test]
fn help_lists_exactly_the_six_commands() {
    let (output, _sandbox) = run(&["--help"]);
    assert!(output.status.success());
    let text = String::from_utf8_lossy(&output.stdout);
    let commands: Vec<&str> = text
        .lines()
        .skip_while(|line| !line.starts_with("Commands:"))
        .skip(1)
        .take_while(|line| line.starts_with("  "))
        .filter_map(|line| line.split_whitespace().next())
        .collect();
    assert_eq!(commands, ["mcp", "call", "init", "list", "add", "check"]);
}

#[test]
fn version_prints_the_crate_version() {
    let (output, _sandbox) = run(&["--version"]);
    assert!(output.status.success());
    let text = String::from_utf8_lossy(&output.stdout);
    assert_eq!(
        text.trim(),
        format!("super-skills {}", env!("CARGO_PKG_VERSION"))
    );
}
