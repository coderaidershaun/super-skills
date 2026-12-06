//! Two libraries in priority order: a skill name in the first hides the whole skill in the second.

use std::fs;

use super::{Door, fixture, sha256_hex};

#[test]
fn the_first_library_hides_every_file_of_a_skill_with_the_same_name() {
    let door = Door::over(&[&fixture("lib-a"), &fixture("lib-b")]);
    let mut preimage = String::new();
    for (library, path) in [
        ("lib-a", "alpha/SKILL.md"),
        ("lib-a", "alpha/sub/note.md"),
        ("lib-a", "beta/SKILL.md"),
        ("lib-b", "gamma/SKILL.md"),
    ] {
        let bytes = fs::read(fixture(library).join(path)).unwrap();
        preimage += &format!("{path}\t{}\n", sha256_hex(&bytes));
    }
    preimage += "vocabulary\t2\n";

    assert_eq!(
        door.head()["version"],
        format!("sha256:{}", sha256_hex(preimage.as_bytes())),
        "only-in-b.md of the hidden alpha is not served"
    );
}

#[test]
fn head_counts_each_skill_name_once_and_names_the_first_library() {
    let door = Door::over(&[&fixture("lib-a"), &fixture("lib-b")]);
    let head = door.head();

    assert_eq!(head["skills"], 3);
    assert_eq!(head["library"], "lib-a");
}
