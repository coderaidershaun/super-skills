//! The direction of the dependencies between the top modules of `src/`: each one names only the modules that the table of this file allows, and only through their root files, which keep every child module private.
//! An import against the direction compiles and passes every other test, and the tree then stops telling how the code works, so these tests read the source.

use regex::Regex;

use crate::source::{SourceFile, rust_files};

/// Each top module of `src/`, and the other top modules that its files may name after `crate::`.
/// A change of the architecture changes one row here, in the same commit.
const MAY_NAME: [(&str, &[&str]); 7] = [
    ("cli", &["check", "init", "serve"]),
    ("serve", &["library", "search", "vocabulary"]),
    ("check", &["library", "search", "vocabulary"]),
    ("search", &["library", "vocabulary"]),
    ("init", &[]),
    ("library", &[]),
    ("vocabulary", &[]),
];

/// The top module that a file of `src/` belongs to: the first part of its path below `src/`,
/// without `.rs`. The two root files of the package belong to none, and get a name with no row.
fn top_module(file: &SourceFile) -> &str {
    let below = file.path.strip_prefix("src/").unwrap_or(&file.path);
    let first = below.split('/').next().unwrap_or(below);
    first.strip_suffix(".rs").unwrap_or(first)
}

/// The other top modules that a file of `top` may name. A name with no row may name none.
fn may_name(top: &str) -> &'static [&'static str] {
    MAY_NAME
        .iter()
        .find(|(module, _)| *module == top)
        .map_or(&[], |(_, others)| *others)
}

/// Whether `super` in this file is the root of the crate, where every top module is in reach:
/// true of a file that lies in `src/` itself, and of the `mod.rs` of a top module.
fn is_root_file_of_a_top_module(file: &SourceFile) -> bool {
    let below = file.path.strip_prefix("src/").unwrap_or(&file.path);
    match below.split_once('/') {
        None => true,
        Some((_, rest)) => rest == "mod.rs",
    }
}

#[test]
fn the_root_of_the_crate_declares_exactly_the_top_modules_of_the_table() {
    let files = rust_files("src");
    let root = files
        .iter()
        .find(|file| file.path == "src/lib.rs")
        .expect("src/lib.rs is the root file of the crate");
    let declaration =
        Regex::new(r"^\s*(?:pub(?:\([^)]*\))?\s+)?mod\s+(\w+)").expect("the pattern is valid");

    let declared: Vec<(usize, &str)> = root
        .lines()
        .filter_map(|(number, line)| {
            let (_, [name]) = declaration.captures(line)?.extract();
            Some((number, name))
        })
        .collect();

    let mut broken = Vec::new();
    for (number, name) in &declared {
        if !MAY_NAME.iter().any(|(module, _)| module == name) {
            broken.push(format!(
                "src/lib.rs:{number} declares `{name}`, which has no row in the table"
            ));
        }
    }
    for (module, _) in MAY_NAME {
        if !declared.iter().any(|(_, name)| *name == module) {
            broken.push(format!(
                "the table has a row for `{module}`, which no `mod` line of src/lib.rs declares"
            ));
        }
    }

    assert!(
        broken.is_empty(),
        "the `mod` lines of src/lib.rs and the table of this test hold the same top modules:\n{}\n\
         Give a new top module a row that says which top modules its files may name, in the same commit, and take away the row of a module that is gone.",
        broken.join("\n")
    );
}

#[test]
fn a_file_names_after_crate_only_its_own_top_module_or_one_that_the_table_allows() {
    let named = Regex::new(r"\bcrate::(\w*)").expect("the pattern is valid");

    let mut broken = Vec::new();
    for file in rust_files("src") {
        let own = top_module(&file);
        let allowed = may_name(own);
        for (number, line) in file.lines() {
            for found in named.captures_iter(line) {
                let (_, [name]) = found.extract();
                if name.is_empty() {
                    broken.push(format!(
                        "{}:{number} follows `crate::` with no name, such as a group in braces, where this test cannot read which top modules the path names: write one path for each, `crate::<module>::…`",
                        file.path
                    ));
                } else if name != own && !allowed.contains(&name) {
                    broken.push(format!(
                        "{}:{number} writes `crate::{name}`, and a file of `{own}` may write `crate::{own}` or `crate::` with one of {allowed:?}",
                        file.path
                    ));
                }
            }
        }
    }

    assert!(
        broken.is_empty(),
        "a file of src/ follows `crate::` only with the name of its own top module or of one that the table of this test allows:\n{}\n\
         Move the code into a module that may depend on the other, or hand it what it needs as an argument. \
         Only if the architecture itself changes, change the row of the table in the same commit.",
        broken.join("\n")
    );
}

#[test]
fn a_file_reaches_another_top_module_only_through_its_root_file() {
    // What follows the name of a top module: a path, or a group in braces up to its first end.
    let reach = Regex::new(r"\bcrate::(\w+)::(\{[^}]*|[\w:*{]+)").expect("the pattern is valid");
    // A child module is a lower-case part with a name or a group after it. A function with a
    // type argument, `name::<T>`, is none.
    let child = Regex::new(r"\b([a-z_][a-z0-9_]*)::[\w{*]").expect("the pattern is valid");

    let mut broken = Vec::new();
    for file in rust_files("src") {
        let own = top_module(&file);
        for found in reach.captures_iter(&file.text) {
            let start = found.get(0).expect("a match holds its own text").start();
            let (_, [top, rest]) = found.extract();
            if top == own {
                continue;
            }
            if let Some(named) = child.captures(rest) {
                broken.push(format!(
                    "{}:{} names `{}`, a child module of `{top}`",
                    file.path,
                    file.line_at(start),
                    &named[1]
                ));
            }
        }
    }

    assert!(
        broken.is_empty(),
        "a file names a child module only inside its own top module; of another top module it names what the root file lends:\n{}\n\
         Let the `mod.rs` of that module lend the name with `pub(crate) use`, or give it a function there, and write `crate::<module>::<name>`.",
        broken.join("\n")
    );
}

#[test]
fn no_file_climbs_out_of_its_top_module_with_super() {
    let mut broken = Vec::new();
    for file in rust_files("src") {
        let is_root_file = is_root_file_of_a_top_module(&file);
        for (number, line) in file.lines() {
            // Inside an inline module of a root file, which rustfmt indents, the glob gives the
            // names of the file itself. On the first column it would give every top module.
            let is_glob_of_an_inline_module =
                line.starts_with(' ') && line.trim() == "use super::*;";
            if line.contains("super::super") {
                broken.push(format!("{}:{number} writes `super::super`", file.path));
            } else if is_root_file && line.contains("super::") && !is_glob_of_an_inline_module {
                broken.push(format!(
                    "{}:{number} writes `super::` in the root file of a top module, where `super` is the root of the crate",
                    file.path
                ));
            }
        }
    }

    assert!(
        broken.is_empty(),
        "a path with `super` must stay inside the top module of its file, or it reaches another top module with no `crate::` for these tests to read:\n{}\n\
         Write the path from `crate::`. The root file of a top module holds no `super::` but the line `use super::*;` of an inline test module.",
        broken.join("\n")
    );
}

#[test]
fn the_root_of_the_crate_has_no_other_name_than_crate() {
    // `use crate as root;` and `extern crate self as root;` give the root a name that the tests
    // of this file do not follow, and so does `use super as root;` in the root file of a top module.
    let renamed =
        Regex::new(r"\b(?:crate|super)\s+as\b|\bextern\s+crate\b").expect("the pattern is valid");

    let mut broken = Vec::new();
    for file in rust_files("src") {
        for (number, line) in file.code_lines() {
            if renamed.is_match(line) {
                broken.push(format!("{}:{number} writes `{}`", file.path, line.trim()));
            }
        }
    }

    assert!(
        broken.is_empty(),
        "the code of src/ names the root of the crate only as `crate` and a parent module only as `super`, so that the tests of this file read every path that leaves a top module:\n{}\n\
         Write the path from `crate::`.",
        broken.join("\n")
    );
}

#[test]
fn every_module_below_the_root_of_the_crate_is_private() {
    // The one module with a path from outside: the door that `search` lends to the tests (D2).
    let lent = ("src/lib.rs", "pub mod search;");
    let declaration =
        Regex::new(r"^\s*pub(?:\([^)]*\))?\s+mod\s+\w+").expect("the pattern is valid");

    let mut broken = Vec::new();
    for file in rust_files("src") {
        for (number, line) in file.code_lines() {
            if declaration.is_match(line) && (file.path.as_str(), line) != lent {
                broken.push(format!("{}:{number} writes `{}`", file.path, line.trim()));
            }
        }
    }

    assert!(
        broken.is_empty(),
        "a `mod` line of src/ has no `pub`, so the compiler refuses a path from another module into a child, and each module is read through what its root file lends:\n{}\n\
         Keep the `mod` line private and lend the one name that the other module needs, with `pub(super) use` or `pub(crate) use` in the root file.",
        broken.join("\n")
    );
}
