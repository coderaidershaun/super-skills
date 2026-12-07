//! The one place of each outside crate that has one job: the code of `src/` names `rmcp` and `tokio` only behind the `mcp` door, `clap` only on the command line, and so on down the table of this file.
//! A second file that names such a crate compiles and passes every other test, and then the search knows the MCP protocol or a tool knows which door called it, so this test reads the source.

use regex::Regex;

use crate::source::rust_files;

/// Each outside crate with one job, and the only places of `src/` whose code may name it: a file,
/// or a folder, which ends with `/`. A change of the architecture changes one row here, in the same commit.
const HOMES: [(&str, &[&str]); 7] = [
    ("rmcp", &["src/serve/mcp/"]),
    ("tokio", &["src/serve/mcp/"]),
    ("clap", &["src/cli.rs"]),
    ("include_dir", &["src/library/bundle.rs"]),
    ("sha2", &["src/library/hash.rs"]),
    ("toml_edit", &["src/init/"]),
    // The tool `head` gives the SQLite version in its field `engine`.
    ("rusqlite", &["src/search/", "src/serve/head.rs"]),
];

#[test]
fn the_code_of_the_crate_names_each_outside_crate_with_one_job_only_in_its_home() {
    let files = rust_files("src");

    let mut broken = Vec::new();
    for (outside, homes) in HOMES {
        // Code names a crate by a path, `<crate>::`, or by an import of the crate itself.
        let named = Regex::new(&format!(r"\b{outside}::|\buse\s+{outside}\b"))
            .expect("the name of a crate is a valid pattern");
        for file in &files {
            let is_at_home = homes.iter().any(|home| file.path.starts_with(home));
            if is_at_home {
                continue;
            }
            for (number, line) in file.code_lines() {
                if named.is_match(line) {
                    broken.push(format!(
                        "{}:{number} names `{outside}`, which only {homes:?} may name",
                        file.path
                    ));
                }
            }
        }
    }

    assert!(
        broken.is_empty(),
        "an outside crate with one job is named in one place of src/, so that no other code knows it:\n{}\n\
         Move the code that needs the crate into its home, and hand the rest of the code values of this crate's own types. \
         Only if the crate gets one more home on purpose, add it to the table of this test in the same commit.",
        broken.join("\n")
    );
}

/// The words of the `use` statements of `text` that import from `outside`: the short name that
/// the file has for each module and item of the crate.
fn imported_words<'a>(text: &'a str, outside: &str) -> Vec<&'a str> {
    let statement = Regex::new(&format!(r"\buse\s+(?:::)?{outside}\b([^;]*);"))
        .expect("the name of a crate is a valid pattern");
    let word = Regex::new(r"\w+").expect("the pattern is valid");

    let mut words = Vec::new();
    for found in statement.captures_iter(text) {
        let (_, [rest]) = found.extract();
        words.extend(word.find_iter(rest).map(|found| found.as_str()));
    }
    words.retain(|word| !["as", "self"].contains(word));
    words
}

#[test]
fn no_file_lends_an_item_of_such_a_crate_to_other_files() {
    // A type alias that other files can see, and the first word of the type that it names.
    let alias = Regex::new(r"\bpub(?:\([^)]*\))?\s+type\s+\w+[^=]*=\s*(?:::)?(\w+)")
        .expect("the pattern is valid");

    let mut broken = Vec::new();
    for (outside, _) in HOMES {
        // A re-export or such an alias takes an item of the crate out of its home under a name
        // that the test above does not read.
        let exported = Regex::new(&format!(r"\bpub(?:\([^)]*\))?\s+use\s+(?:::)?{outside}\b"))
            .expect("the name of a crate is a valid pattern");
        for file in rust_files("src") {
            let short_names = imported_words(&file.text, outside);
            for (number, line) in file.code_lines() {
                let is_alias = alias.captures(line).is_some_and(|found| {
                    let (_, [first]) = found.extract();
                    first == outside || short_names.contains(&first)
                });
                if exported.is_match(line) || is_alias {
                    broken.push(format!(
                        "{}:{number} lends an item of `{outside}`: `{}`",
                        file.path,
                        line.trim()
                    ));
                }
            }
        }
    }

    assert!(
        broken.is_empty(),
        "the home of an outside crate lends no item of that crate, by `pub use` or by a `pub type`, or the code outside the home knows the crate under another name:\n{}\n\
         Lend a type of this crate that holds what the other code needs.",
        broken.join("\n")
    );
}
