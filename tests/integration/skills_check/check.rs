//! `super-skills check`: a skill that passes, the header keys a skill may hold, the rule each bad
//! skill breaks, the code spans that name a skill file, a folder of skills, and a bad path.

use std::fs;
use std::path::PathBuf;
use std::process::Output;

use super::{check, copy_folder, repo_root, text_of, write};

/// Skills that pass (`clean`, `second`), one with a header key that is not allowed, and one
/// whose text names a file of `clean` that is not there.
const FIXTURE: &str = "tests/fixtures/skills-check";

/// A temporary folder that holds a copy of the fixture as `skills/`, so a test can add skills
/// beside those of the fixture. Commands run from the temporary folder.
struct CheckFixture {
    _temp: tempfile::TempDir,
    root: PathBuf,
}

impl CheckFixture {
    fn new() -> CheckFixture {
        let temp = tempfile::tempdir().expect("temp dir");
        let root = temp.path().to_path_buf();
        copy_folder(&repo_root().join(FIXTURE), &root.join("skills"));
        CheckFixture { _temp: temp, root }
    }

    fn add(&self, file_in_skills_folder: &str, text: &str) {
        write(&self.root.join("skills").join(file_in_skills_folder), text);
    }

    fn check(&self, path: &str) -> Output {
        check(&self.root, path)
    }
}

/// One run of the check from the repo root, over a path of the committed fixture.
fn check_fixture(path: &str) -> Output {
    check(&repo_root(), &format!("{FIXTURE}{path}"))
}

#[test]
fn check_prints_ok_for_a_skill_that_passes() {
    for path in ["/clean", "/clean/SKILL.md"] {
        let output = check_fixture(path);

        assert_eq!(text_of(&output.stderr), "", "{path}");
        assert_eq!(text_of(&output.stdout), format!("ok {FIXTURE}{path}\n"));
        assert_eq!(output.status.code(), Some(0), "{path}");
    }
}

#[test]
fn check_takes_a_folder_of_skills_as_each_skill_in_it() {
    let output = check_fixture("");

    assert_eq!(
        text_of(&output.stdout),
        format!(
            "ok {FIXTURE}/clean\n\
             {FIXTURE}/missing-span-file/SKILL.md: B4: clean/gone.md is not a file of the skill `clean`\n\
             ok {FIXTURE}/second\n\
             {FIXTURE}/unknown-header-key/SKILL.md: H8: {UNKNOWN_KEY_MESSAGE}\n"
        )
    );
    assert_eq!(
        text_of(&output.stderr),
        "error: 2 findings in 2 of 4 skills\n"
    );
    assert_eq!(output.status.code(), Some(1));
}

const UNKNOWN_KEY_MESSAGE: &str = "`user-invocable` is not a header key; a header holds only \
    name, description, when_to_use, metadata, license, compatibility and allowed-tools";

// A key of one harness is not a key of the format, so another harness drops it with no word.
#[test]
fn check_gives_one_h8_finding_for_a_header_key_that_is_not_allowed() {
    let output = check_fixture("/unknown-header-key");

    assert_eq!(
        text_of(&output.stdout),
        format!("{FIXTURE}/unknown-header-key/SKILL.md: H8: {UNKNOWN_KEY_MESSAGE}\n")
    );
    assert_eq!(
        text_of(&output.stderr),
        "error: 1 findings in 1 of 1 skills\n"
    );
    assert_eq!(output.status.code(), Some(1));
}

#[test]
fn check_gives_one_b4_finding_for_a_span_that_names_a_missing_file() {
    let output = check_fixture("/missing-span-file");

    assert_eq!(
        text_of(&output.stdout),
        format!(
            "{FIXTURE}/missing-span-file/SKILL.md: B4: clean/gone.md is not a file of the skill \
             `clean`\n"
        )
    );
    assert_eq!(
        text_of(&output.stderr),
        "error: 1 findings in 1 of 1 skills\n"
    );
    assert_eq!(output.status.code(), Some(1));
}

const DESCRIPTION: &str = "A skill for a test.";
const WHEN_TO_USE: &str = "Use when a test needs it.";

fn header(name: &str, description: &str, when_to_use: &str) -> String {
    format!("---\nname: {name}\ndescription: {description}\nwhen_to_use: {when_to_use}\n---\n")
}

/// One skill that breaks `rule` and no other. The last file is the one the
/// finding is in.
struct BadSkill {
    folder: &'static str,
    rule: &'static str,
    files: Vec<(&'static str, String)>,
}

fn bad_skills() -> Vec<BadSkill> {
    let one = |folder, rule, text: String| BadSkill {
        folder,
        rule,
        files: vec![("SKILL.md", text + "Body.\n")],
    };
    let good = |name| header(name, DESCRIPTION, WHEN_TO_USE);
    let misspelt_key = format!("---\nwhen-to-use: {WHEN_TO_USE}\n");
    vec![
        one("bad-h1", "H1", "# No header\n\n".to_owned()),
        one("bad-h2", "H2", "---\nname: [bad-h2\n---\n".to_owned()),
        one("bad-h3", "H3", good("other-name")),
        one("bad-h4", "H4", header("bad-h4", WHEN_TO_USE, WHEN_TO_USE)),
        one(
            "bad-h5",
            "H5",
            header("bad-h5", DESCRIPTION, "Load it for a test."),
        ),
        one(
            "bad-h6",
            "H6",
            header("bad-h6", "Checks #[cfg(test)] blocks.", WHEN_TO_USE),
        ),
        one(
            "bad-h8",
            "H8",
            good("bad-h8").replacen("---\n", &misspelt_key, 1),
        ),
        one(
            "bad-h9",
            "H9",
            header("bad-h9", &[DESCRIPTION; 11].join(" "), WHEN_TO_USE),
        ),
        BadSkill {
            folder: "bad-b1",
            rule: "B1",
            files: vec![("SKILL.md", good("bad-b1"))],
        },
        one("bad-b2", "B2", good("bad-b2") + &"line\n".repeat(500)),
        BadSkill {
            folder: "bad-b3",
            rule: "B3",
            files: vec![
                ("SKILL.md", good("bad-b3") + "Read [it](reference.md).\n"),
                ("reference.md", "See [gone](gone.md).\n".to_owned()),
            ],
        },
        // A reader is given one skill's folder, so a link into another skill names a file that
        // the reader may not have.
        one(
            "bad-b3-other-skill",
            "B3",
            good("bad-b3-other-skill") + "Read [clean](../clean/reference.md).\n",
        ),
        BadSkill {
            folder: "bad-b4-file",
            rule: "B4",
            files: vec![
                ("os/notes.md", "Notes one folder down.\n".to_owned()),
                ("SKILL.md", good("bad-b4-file") + PATHS_TO_SKILL_FILES),
            ],
        },
        one("bad-b5", "B5", good("bad-b5") + &"word ".repeat(1500)),
    ]
}

/// Names of skill files that are right: one folder down in this skill, in another skill of the
/// folder, and a template. A span whose first folder is no known skill is not checked. The one
/// wrong name is a file that `clean` does not have.
const PATHS_TO_SKILL_FILES: &str = "Read `bad-b4-file/os/notes.md`, `clean/reference.md`, \
    `<skill>/<file>.md` and `tests/integration/README.md`.\nThen read `clean/gone.md`.\n";

#[test]
fn check_names_the_rule_each_bad_skill_breaks() {
    let fixture = CheckFixture::new();
    let skills = bad_skills();
    for bad in &skills {
        for (file, text) in &bad.files {
            fixture.add(&format!("{}/{file}", bad.folder), text);
        }
    }

    for BadSkill {
        folder,
        rule,
        files,
    } in &skills
    {
        let finding_file = files.last().expect("a skill has files").0;
        let output = fixture.check(&format!("skills/{folder}"));

        let stdout = text_of(&output.stdout);
        let prefix = format!("skills/{folder}/{finding_file}: {rule}: ");
        assert!(
            stdout.lines().count() == 1 && stdout.starts_with(&prefix),
            "{folder} must give exactly one {rule} finding, got:\n{stdout}"
        );
        assert_eq!(
            text_of(&output.stderr),
            "error: 1 findings in 1 of 1 skills\n",
            "{folder}"
        );
        assert_eq!(output.status.code(), Some(1), "{folder}");
    }

    let output = fixture.check("skills");

    assert_eq!(text_of(&output.stdout).lines().count(), 18);
    assert_eq!(
        text_of(&output.stderr),
        "error: 16 findings in 16 of 18 skills\n"
    );
    assert_eq!(output.status.code(), Some(1));

    for (folder, finding) in [
        (
            "bad-b4-file",
            "SKILL.md: B4: clean/gone.md is not a file of the skill `clean`",
        ),
        (
            "bad-b3-other-skill",
            "SKILL.md: B3: link `../clean/reference.md` does not point to a file of this skill; \
             name a file of another skill as `<skill>/<file>.md`",
        ),
    ] {
        let output = fixture.check(&format!("skills/{folder}"));
        assert_eq!(
            text_of(&output.stdout),
            format!("skills/{folder}/{finding}\n"),
            "{folder}"
        );
    }
}

// Rule B4 checks a span only when its first folder is a skill that the check knows, so a span
// that names a skill of a library the check does not see, or a path with a folder in front of
// the skill, is no finding.
#[test]
fn check_names_no_finding_for_a_span_whose_first_folder_is_no_known_skill() {
    let fixture = CheckFixture::new();
    let text = header("other-spans", DESCRIPTION, WHEN_TO_USE)
        + "Read `rex-no-such-skill/SKILL.md`, `no-such-skill/rules.md`, \
           `plugin/library/clean/SKILL.md` and `.agents/skills/clean/gone.md`.\n";
    fixture.add("other-spans/SKILL.md", &text);

    let output = fixture.check("skills/other-spans");

    assert_eq!(text_of(&output.stdout), "ok skills/other-spans\n");
    assert_eq!(text_of(&output.stderr), "");
    assert_eq!(output.status.code(), Some(0));
}

#[test]
fn check_rejects_a_bad_path_before_checking() {
    let fixture = CheckFixture::new();
    write(&fixture.root.join("README.md"), "Not a skill.\n");
    fs::create_dir_all(fixture.root.join("no-skill-file/empty")).expect("make folder");

    for (path, code) in [("no-such-skill", 1), ("no-skill-file", 1), ("README.md", 2)] {
        let output = fixture.check(path);

        assert_eq!(output.status.code(), Some(code), "{path}");
        assert!(output.stdout.is_empty(), "{path}: nothing is checked");
        let stderr = text_of(&output.stderr);
        assert!(
            stderr.lines().count() == 1 && stderr.starts_with("error: ") && stderr.contains(path),
            "{path}: one error line that names the path, got: {stderr}"
        );
    }
}
