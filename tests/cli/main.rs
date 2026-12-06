//! Tests of the command line surface: only what stays true after the commands are built.

use assert_cmd::Command;
use tempfile::TempDir;

/// Runs the binary in an empty folder with an empty home folder.
/// `folders` are made inside that folder first and `stdin` is what the binary reads.
fn run_with(args: &[&str], folders: &[&str], stdin: &str) -> (std::process::Output, TempDir) {
    let sandbox = TempDir::new().expect("temp folder");
    for folder in folders {
        std::fs::create_dir(sandbox.path().join(folder)).expect("input folder");
    }
    let output = Command::cargo_bin("super-skills")
        .expect("binary")
        .args(args)
        .current_dir(sandbox.path())
        .env("HOME", sandbox.path())
        .write_stdin(stdin)
        .output()
        .expect("run binary");
    (output, sandbox)
}

fn run(args: &[&str]) -> (std::process::Output, TempDir) {
    run_with(args, &[], "")
}

/// Every input is valid, so only the options themselves can be wrong use.
fn assert_accepted(args: &[&str], stdin: &str) {
    let (output, _sandbox) = run_with(args, &["a", "b", "somewhere"], stdin);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_ne!(output.status.code(), Some(2), "{args:?}: {stderr}");
    assert!(!stderr.contains("Usage:"), "{args:?}: {stderr}");
}

#[test]
fn help_lists_exactly_the_four_commands() {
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
    assert_eq!(commands, ["mcp", "call", "init", "check"]);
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

#[test]
fn serve_options_are_accepted_by_mcp_and_call() {
    let options = ["--library", "a", "--library", "b", "--only", "--store", "x"];
    assert_accepted(&[&["mcp"][..], &options].concat(), "");
    assert_accepted(&[&["call", "head"][..], &options].concat(), "{}");
}

#[test]
fn check_takes_a_folder() {
    assert_accepted(&["check", "somewhere"], "");
}

#[test]
fn init_accepts_each_harness_with_dry_run() {
    for harness in ["claude", "codex", "agy"] {
        assert_accepted(&["init", harness, "--dry-run"], "");
    }
}

#[test]
fn init_refuses_an_unknown_harness() {
    let (output, _sandbox) = run(&["init", "nope"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("nope"));
}
