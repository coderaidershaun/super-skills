//! `super-skills check` over the frozen library of rex 0.18.0 gives what rex gave, `ok` for every
//! skill, except where a skill names a skill that only rex's own folders held.

use std::fs;

use super::{check, repo_root, text_of};

const FROZEN_LIBRARY: &str = "tests/fixtures/rex-0.18.0/library";

/// The skills of the frozen library whose `open_when` names `orchestration-builder`. Rex knew
/// that skill from a folder of its own; this crate does not carry it, so rule M10 finds it
/// missing.
const NAME_A_SKILL_NOT_CARRIED: [&str; 3] = [
    "rex-agent-prompting",
    "rex-code-improve-codebase-architecture",
    "rex-codex-adversarial-review",
];

#[test]
fn check_of_the_frozen_library_gives_ok_but_for_a_skill_that_is_not_carried() {
    let mut names: Vec<String> = fs::read_dir(repo_root().join(FROZEN_LIBRARY))
        .expect("read the frozen library")
        .map(|entry| {
            let entry = entry.expect("read a library entry");
            entry.file_name().to_string_lossy().into_owned()
        })
        .collect();
    names.sort();
    let expected: String = names
        .iter()
        .map(|name| {
            if NAME_A_SKILL_NOT_CARRIED.contains(&name.as_str()) {
                format!(
                    "{FROZEN_LIBRARY}/{name}/SKILL.md: M10: open_when names \
                     `orchestration-builder`, which is no skill beside this one or in the \
                     embedded library\n"
                )
            } else {
                format!("ok {FROZEN_LIBRARY}/{name}\n")
            }
        })
        .collect();

    let output = check(&repo_root(), FROZEN_LIBRARY);

    assert_eq!(text_of(&output.stdout), expected);
    assert_eq!(
        text_of(&output.stderr),
        format!("error: 3 findings in 3 of {} skills\n", names.len())
    );
    assert_eq!(output.status.code(), Some(1));
}
