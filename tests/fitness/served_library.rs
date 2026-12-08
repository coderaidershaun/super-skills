//! One file of `src/serve/` reads the served libraries, and every tool and door gets the version, the entries and the bytes of a call from it.
//! A tool that opens or loads the library by itself compiles and passes every other test, yet it can name another version than the other tools for the same state of the library, so this test reads the source.

use regex::Regex;

use crate::source::rust_files;

/// The names that open the served libraries, list or load their files, or give their version.
/// `IndexVersion` stands whole, so that no import can give its `of` another name.
const READS: [&str; 4] = [
    "Libraries",
    "IndexVersion",
    "library_version",
    "served_files",
];

/// The call that loads the index, under whatever name its type has in the file.
const LOAD: &str = "::load(";

/// The words that read a file or a folder of the disk with no help of the library: the module
/// `fs` of the standard library, and `read_dir`, which a path has as a method too.
const DISK: [&str; 2] = ["fs", "read_dir"];

/// The one file of `src/serve/` whose code may hold those names.
const ONLY_READER: &str = "src/serve/served.rs";

/// The other files of `src/serve/` that read the disk, neither of them a library: the store of
/// `ingest`, and the skill folders of the project that `add` writes.
const WRITERS: [&str; 2] = ["src/serve/store.rs", "src/serve/skill_folder.rs"];

#[test]
fn in_the_server_only_one_file_reads_the_served_libraries() {
    let read = Regex::new(&format!(r"\b(?:{})\b", READS.join("|")))
        .expect("the names make a valid pattern");
    let disk = Regex::new(&format!(r"\b(?:{})\b", DISK.join("|")))
        .expect("the words make a valid pattern");

    let mut broken = Vec::new();
    for file in rust_files("src/serve") {
        if file.path == ONLY_READER {
            continue;
        }
        for (number, line) in file.code_lines() {
            for found in read.find_iter(line) {
                broken.push(format!("{}:{number} names `{}`", file.path, found.as_str()));
            }
            if line.contains(LOAD) {
                broken.push(format!("{}:{number} calls `{LOAD}`", file.path));
            }
            if !WRITERS.contains(&file.path.as_str())
                && let Some(found) = disk.find(line)
            {
                broken.push(format!(
                    "{}:{number} reads the disk with `{}`",
                    file.path,
                    found.as_str()
                ));
            }
        }
    }

    assert!(
        broken.is_empty(),
        "in src/serve/, only the code of {ONLY_READER} names {READS:?} or calls `{LOAD}`, and beside it only {WRITERS:?} name {DISK:?}, so that every tool reads one version of the library:\n{}\n\
         Take what the tool needs from `Served` or from its `Scan`, and give {ONLY_READER} a new method if neither holds it.",
        broken.join("\n")
    );
}
