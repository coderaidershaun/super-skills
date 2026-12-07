//! The public surface of the crate: one promise, the function `run`, and the 35 names that `search` lends to the tests of this package.
//! A wider surface is silent, because a name made public by mistake breaks no other test, so these tests read the source.

use std::ffi::OsString;
use std::fs;
use std::path::Path;
use std::process::ExitCode;

use regex::Regex;

/// The names that `src/search/mod.rs` lends to the tests, sorted. A name joins it only when a test imports it.
const DOOR_NAMES: [&str; 35] = [
    "AskedTerm",
    "CARD_WORDS",
    "Candidate",
    "Evidence",
    "FileChoice",
    "FileEntry",
    "FileRole",
    "FormTerms",
    "Found",
    "Gap",
    "Index",
    "IndexFile",
    "IndexVersion",
    "KeywordTable",
    "Kind",
    "Need",
    "OpenWhen",
    "Placement",
    "Question",
    "RequestForm",
    "SearchError",
    "SearchRequest",
    "SkillEntry",
    "SkillMetadata",
    "TermField",
    "TextQuery",
    "Tier",
    "choose_files",
    "estimated_tokens",
    "language_gaps",
    "lookup_a",
    "lookup_b",
    "lookup_c",
    "required_skills",
    "search",
];

/// How the path of this file ends. The file lists every name of the door, so it is left out when
/// the tests are read for a name.
const THIS_FILE: &str = "fitness/public_surface.rs";

fn text_of(path: &Path) -> String {
    fs::read_to_string(path)
        .unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()))
}

/// The text of one file of the package, by its path from the package root.
fn source(path: &str) -> String {
    text_of(&Path::new(env!("CARGO_MANIFEST_DIR")).join(path))
}

fn public_lines(text: &str) -> Vec<&str> {
    text.lines()
        .filter(|line| line.starts_with("pub "))
        .collect()
}

/// The names inside the `pub use …;` statements of `text`, sorted. A rename or a nested group gives
/// a name that is not on the list, so the test of the door fails on it.
fn lent_names(text: &str) -> Vec<String> {
    let statement = Regex::new(r"(?m)^pub use ([^;]+);").expect("the pattern is valid");
    let mut names = Vec::new();
    for found in statement.captures_iter(text) {
        let path = &found[1];
        let last = path.rsplit("::").next().unwrap_or(path);
        let group = last.trim_matches(['{', '}']);
        names.extend(
            group
                .split(',')
                .map(str::trim)
                .filter(|name| !name.is_empty())
                .map(str::to_owned),
        );
    }
    names.sort();
    names
}

/// The code of every `.rs` file under `tests/` but this one, line after line. What follows `//` on
/// a line is left out, because a name that only a comment holds is imported by no test.
fn code_of_the_tests() -> String {
    crate::source::rust_files("tests")
        .iter()
        .filter(|file| !file.path.ends_with(THIS_FILE))
        .flat_map(|file| file.lines())
        .map(|(_, line)| line.split("//").next().unwrap_or(line))
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn the_crate_promises_the_one_function_run_and_hides_the_module_that_it_lends_to_its_tests() {
    let root = source("src/lib.rs");

    assert_eq!(
        public_lines(&root),
        ["pub mod search;", "pub use cli::run;"],
        "each `pub` line of src/lib.rs is a promise to every caller of the published crate"
    );
    assert!(
        root.contains("\n#[doc(hidden)]\npub mod search;\n"),
        "`pub mod search;` is no promise, so the line before it must be `#[doc(hidden)]`"
    );
    assert!(
        root.lines().any(|line| line == "#![deny(unreachable_pub)]"),
        "src/lib.rs must hold `#![deny(unreachable_pub)]`, so that the compiler refuses a `pub` that no caller can reach"
    );
    // The signature of the promise, as code that must compile.
    let _promise = |args: Vec<OsString>| -> ExitCode { super_skills::run(args) };
}

#[test]
fn the_binary_names_the_one_promise_of_the_crate_and_nothing_else_of_it() {
    let binary = source("src/main.rs");
    let named = Regex::new(r"\bsuper_skills\b(?:::\w+)?").expect("the pattern is valid");

    let others: Vec<&str> = binary
        .lines()
        .filter(|line| !line.trim_start().starts_with("//"))
        .flat_map(|line| named.find_iter(line))
        .map(|found| found.as_str())
        .filter(|name| *name != "super_skills::run")
        .collect();

    assert!(
        others.is_empty(),
        "src/main.rs names the library crate only as `super_skills::run` (D2), and it holds {others:?}: \
         the module `search` is lent to the tests, and the binary is no test"
    );
}

#[test]
fn the_door_of_search_lends_the_listed_names_and_no_other() {
    let door = source("src/search/mod.rs");

    let not_use: Vec<&str> = public_lines(&door)
        .into_iter()
        .filter(|line| !line.starts_with("pub use "))
        .collect();
    assert!(
        not_use.is_empty(),
        "src/search/mod.rs lends a name only with `pub use`: {not_use:?}"
    );
    assert!(
        !door.contains("::*"),
        "a glob in src/search/mod.rs lends names that this test cannot list"
    );
    assert_eq!(
        lent_names(&door),
        DOOR_NAMES,
        "the `pub use` lines of src/search/mod.rs and the list of this test must hold the same names: \
         a name that no test reads is `pub(crate)`"
    );
}

/// The names that `tests` takes from the door: each name after `super_skills::search::`, alone or
/// in a group in braces. A word that only stands in another path is none of them.
fn imported_names(tests: &str) -> Vec<&str> {
    let taken = Regex::new(r"super_skills::search::(\{[^}]*\}|\w+)").expect("the pattern is valid");
    let mut names = Vec::new();
    for found in taken.captures_iter(tests) {
        let (_, [path]) = found.extract();
        let group = path.trim_matches(['{', '}']);
        names.extend(group.split(',').map(str::trim));
    }
    names
}

#[test]
fn every_name_that_the_door_lends_is_imported_by_a_test() {
    let tests = code_of_the_tests();
    let imported = imported_names(&tests);

    let unread: Vec<&str> = DOOR_NAMES
        .into_iter()
        .filter(|name| !imported.contains(name))
        .collect();

    assert!(
        unread.is_empty(),
        "no test imports {unread:?} from `super_skills::search`: make each one `pub(crate)` in src/search/mod.rs and take it off the list of this test"
    );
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
