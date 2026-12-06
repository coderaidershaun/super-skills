//! The static index document of a library is byte-identical on every build over the same
//! folders.

use std::path::{Path, PathBuf};

use super_skills::engine::search::{Index, IndexFile};

fn index_bytes(libraries: &[PathBuf]) -> Vec<u8> {
    let index = Index::from_folders(libraries).expect("the fixture folders load");
    let document = IndexFile::of(&index, "skills-search", Some("2"));
    serde_json::to_vec_pretty(&document).expect("the document is JSON")
}

#[test]
fn index_file_is_byte_identical_on_two_runs() {
    let main = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/skills-search");
    let unrelated = main.join("unrelated");

    let first = index_bytes(&[main.clone(), unrelated.clone()]);
    let second = index_bytes(&[main, unrelated]);

    assert!(!first.is_empty());
    assert!(first == second, "the two runs differ");
}
