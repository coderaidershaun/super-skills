//! `head` hashes exactly the served files: a symbolic link inside a skill folder is not one.

use std::fs;
use std::os::unix::fs::symlink;

use super::{Door, copy_tree, fixture};

#[test]
fn a_symlink_inside_a_skill_folder_changes_no_version() {
    let temp = tempfile::tempdir().unwrap();
    let library = temp.path().join("lib");
    copy_tree(&fixture("lib-a"), &library);
    let before = Door::over(&[&library]).head()["version"].clone();
    symlink(
        library.join("alpha/SKILL.md"),
        library.join("alpha/link.md"),
    )
    .unwrap();
    symlink(library.join("alpha/sub"), library.join("alpha/sub-link")).unwrap();

    let door = Door::over(&[&library]);

    assert_eq!(door.head()["version"], before, "head hashes no link");
}

#[test]
fn a_skill_whose_skill_file_is_a_symlink_is_not_served() {
    let temp = tempfile::tempdir().unwrap();
    let library = temp.path().join("lib");
    copy_tree(&fixture("lib-a"), &library);
    fs::create_dir_all(library.join("linked")).unwrap();
    symlink(
        library.join("beta/SKILL.md"),
        library.join("linked/SKILL.md"),
    )
    .unwrap();

    let door = Door::over(&[&library]);

    assert_eq!(door.head()["skills"], 2);
}

#[test]
fn a_symlink_that_leaves_the_skill_folder_leaks_nothing() {
    let temp = tempfile::tempdir().unwrap();
    let library = temp.path().join("lib");
    copy_tree(&fixture("lib-a"), &library);
    let sentinel = temp.path().join("sentinel.txt");
    fs::write(&sentinel, "SENTINEL-SECRET").unwrap();
    symlink(&sentinel, library.join("alpha/link.md")).unwrap();
    symlink(temp.path(), library.join("alpha/dir-link")).unwrap();

    let door = Door::over(&[&library]);

    assert!(!door.head().to_string().contains("SENTINEL"));
}
