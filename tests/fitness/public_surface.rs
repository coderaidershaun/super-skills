//! The public surface of the crate: one promise, the function `run`, and no exported macro.
//! The compiler accepts any `pub` item at the root of the crate, so a promise made by mistake breaks no other test, and these tests read the source.

use std::ffi::OsString;
use std::fs;
use std::path::Path;
use std::process::ExitCode;

use regex::Regex;

/// The text of one file of the package, by its path from the package root.
fn source(path: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
    fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()))
}

#[test]
fn the_crate_promises_the_one_function_run() {
    let root = source("src/lib.rs");

    let public: Vec<&str> = root
        .lines()
        .filter(|line| line.starts_with("pub "))
        .collect();
    assert_eq!(
        public,
        ["pub use cli::run;"],
        "each `pub` line of src/lib.rs is a promise to every caller of the published crate"
    );
    assert!(
        root.lines().any(|line| line == "#![deny(unreachable_pub)]"),
        "src/lib.rs must hold `#![deny(unreachable_pub)]`, so that the compiler refuses a `pub` that no caller can reach"
    );
    // The signature of the promise, as code that must compile.
    let _promise = |args: Vec<OsString>| -> ExitCode { super_skills::run(args) };
}

#[test]
fn no_file_of_the_crate_exports_a_macro() {
    let exported: Vec<String> = crate::source::rust_files("src")
        .iter()
        .flat_map(|file| {
            file.lines()
                .filter(|(_, line)| line.contains("macro_export"))
                .map(|(number, _)| format!("{}:{number}", file.path))
                .collect::<Vec<_>>()
        })
        .collect();

    assert!(
        exported.is_empty(),
        "a `#[macro_export]` macro is public at the root of the crate from whatever file holds it, and no `pub` line of src/lib.rs shows it: {exported:?}\n\
         Keep the macro inside the crate: without the attribute it is in reach of the code after it."
    );
}

#[test]
fn no_file_of_the_crate_allows_a_lint_and_every_expected_lint_gives_its_reason() {
    // An attribute runs to its first `]`. The lint level may stand inside another attribute.
    let allow_attribute = Regex::new(r"#!?\[[^\]]*\ballow\(").expect("the pattern is valid");
    let expect_attribute =
        Regex::new(r"#!?\[[^\]]*\bexpect\([^\]]*\]").expect("the pattern is valid");

    let mut broken = Vec::new();
    for file in crate::source::rust_files("src") {
        for found in allow_attribute.find_iter(&file.text) {
            broken.push(format!(
                "{}:{} holds an `allow(` attribute",
                file.path,
                file.line_at(found.start())
            ));
        }
        for found in expect_attribute.find_iter(&file.text) {
            if !found.as_str().contains("reason =") {
                broken.push(format!(
                    "{}:{} holds an `expect(` attribute with no `reason`",
                    file.path,
                    file.line_at(found.start())
                ));
            }
        }
    }

    assert!(
        broken.is_empty(),
        "`#![deny(unreachable_pub)]` guards the public surface only while no attribute of src/ switches a lint off without a trace:\n{}\n\
         Correct the code so that the lint passes. Where it cannot pass, write an `expect(` attribute with a `reason`: \
         it says why, and it fails the build once the exception is no longer needed.",
        broken.join("\n")
    );
}
