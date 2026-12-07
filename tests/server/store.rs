//! The store of `ingest` on disk: a second call changes no file, two servers at once leave each
//! file with its sha256, and a store that holds something else or is unwritable refuses the call.

use std::fs;
use std::path::Path;

use serde_json::{Value, json};
use tempfile::TempDir;

use super::ingest::{
    STORE, assert_files_match, fifty_files, files_below, ingested, refused, version_folder,
};
use crate::{BINARY, door_arguments, frozen_library, start_server};

/// Each file below `folder` with its bytes and the time it was last changed.
fn snapshot(folder: &Path) -> Vec<(String, Vec<u8>, std::time::SystemTime)> {
    files_below(folder)
        .into_iter()
        .map(|file| {
            let path = folder.join(&file);
            let modified = fs::metadata(&path)
                .and_then(|metadata| metadata.modified())
                .expect("a modified time");
            let bytes = fs::read(&path).expect("read a file");
            (file, bytes, modified)
        })
        .collect()
}

#[tokio::test]
async fn a_second_call_changes_no_file() {
    let project = TempDir::new().expect("a temp project");
    let root = project.path();
    let arguments = json!({ "root": root, "items": [{ "skill": "rex-code-tdd" }] });
    let server = start_server().await;
    let first = ingested(&server, arguments.clone()).await;
    let before = snapshot(&root.join(STORE));
    let second = ingested(&server, arguments).await;
    server.stop().await.expect("stop");

    assert_eq!(first, second);
    assert_eq!(snapshot(&root.join(STORE)), before);
}

#[tokio::test]
async fn a_file_changed_in_the_store_refuses_the_whole_call_and_nothing_is_written() {
    let project = TempDir::new().expect("a temp project");
    let root = project.path();
    let server = start_server().await;
    let one = json!({ "root": root, "items": [{ "skill": "rex-code-tdd", "file": "SKILL.md" }] });
    ingested(&server, one).await;
    let folder = version_folder(&server, root).await;
    fs::write(folder.join("rex-code-tdd/SKILL.md"), "edited by hand\n").expect("edit");
    let whole = json!({ "root": root, "items": [{ "skill": "rex-code-tdd" }] });
    let refusal = refused(&server, whole).await;
    server.stop().await.expect("stop");

    assert_eq!(refusal["code"], "store_changed", "{refusal}");
    assert_eq!(files_below(&folder), ["rex-code-tdd/SKILL.md"]);
}

#[tokio::test]
async fn a_link_in_the_store_that_points_out_of_it_is_not_followed() {
    let project = TempDir::new().expect("a temp project");
    let outside = TempDir::new().expect("a temp folder outside the store");
    let root = project.path();
    let server = start_server().await;
    let folder = version_folder(&server, root).await;
    fs::create_dir_all(&folder).expect("make the version folder");
    std::os::unix::fs::symlink(outside.path(), folder.join("rex-code-tdd")).expect("a link");
    let skill_link = refused(
        &server,
        json!({ "root": root, "items": [
            { "skill": "rex-code-smells", "file": "SKILL.md" },
            { "skill": "rex-code-tdd" },
        ] }),
    )
    .await;
    assert!(
        !folder.join("rex-code-smells").exists(),
        "a refused call writes nothing"
    );
    let library_file = frozen_library().join("rex-code-latency/SKILL.md");
    fs::create_dir_all(folder.join("rex-code-latency")).expect("make a skill folder");
    std::os::unix::fs::symlink(&library_file, folder.join("rex-code-latency/SKILL.md"))
        .expect("a link");
    let file_link = refused(
        &server,
        json!({ "root": root, "items": [{ "skill": "rex-code-latency", "file": "SKILL.md" }] }),
    )
    .await;
    server.stop().await.expect("stop");

    assert_eq!(skill_link["code"], "store_changed", "{skill_link}");
    assert_eq!(file_link["code"], "store_changed", "{file_link}");
    assert_eq!(files_below(outside.path()), Vec::<String>::new());
}

#[tokio::test]
async fn two_servers_at_once_over_one_root_leave_every_file_with_its_sha256() {
    let (first, second) = tokio::join!(start_server(), start_server());
    for _ in 0..5 {
        let project = TempDir::new().expect("a temp project");
        let arguments = json!({ "root": project.path(), "items": fifty_files() });
        let (one, two) = tokio::join!(
            first.call("ingest", arguments.clone()),
            second.call("ingest", arguments.clone()),
        );
        for answer in [one.expect("ingest"), two.expect("ingest")] {
            assert!(!answer.is_error, "{}", answer.text);
            let answer: Value = serde_json::from_str(&answer.text).expect("the text is JSON");
            assert_files_match(&answer);
        }
    }
    first.stop().await.expect("stop");
    second.stop().await.expect("stop");
}

/// The `call` door reads its arguments before it acts, so the test learns the process id and
/// plants a temp file of that id first. The `mcp` door gives no process id to its client.
#[tokio::test]
async fn a_temp_file_that_this_call_did_not_make_is_left_alone() {
    let project = TempDir::new().expect("a temp project");
    let root = project.path();
    let server = start_server().await;
    let skill_folder = version_folder(&server, root).await.join("rex-code-tdd");
    server.stop().await.expect("stop");
    fs::create_dir_all(&skill_folder).expect("make the skill folder");

    let mut child = std::process::Command::new(BINARY)
        .args(door_arguments(&["call", "ingest"]))
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .spawn()
        .expect("start super-skills call");
    let planted = skill_folder.join(format!(".tests.md.{}.tmp", child.id()));
    fs::write(&planted, "not this call's\n").expect("plant a temp file");
    let arguments =
        json!({ "root": root, "items": [{ "skill": "rex-code-tdd", "file": "tests.md" }] });
    let mut stdin = child.stdin.take().expect("stdin was set to piped");
    std::io::Write::write_all(&mut stdin, arguments.to_string().as_bytes()).expect("write");
    drop(stdin);
    let output = child.wait_with_output().expect("run super-skills call");

    let refusal: Value = serde_json::from_slice(&output.stdout).expect("one JSON line");
    assert_eq!(refusal["code"], "store_changed", "{refusal}");
    assert_eq!(
        fs::read_to_string(&planted).expect("the planted file stays"),
        "not this call's\n"
    );
}

/// A store folder that the server may not write to, such as one a person made read-only.
#[tokio::test]
async fn a_store_that_cannot_be_written_is_refused_with_unwritable() {
    use std::os::unix::fs::PermissionsExt;

    let project = TempDir::new().expect("a temp project");
    let root = project.path();
    let store = root.join(STORE);
    fs::create_dir(&store).expect("make the store folder");
    fs::set_permissions(&store, fs::Permissions::from_mode(0o555)).expect("make it read-only");
    let server = start_server().await;
    let refusal = refused(
        &server,
        json!({ "root": root, "items": [{ "skill": "rex-code-tdd", "file": "tests.md" }] }),
    )
    .await;
    server.stop().await.expect("stop");
    fs::set_permissions(&store, fs::Permissions::from_mode(0o755)).expect("make it writable");

    assert_eq!(refusal["code"], "unwritable", "{refusal}");
    assert_eq!(files_below(root), Vec::<String>::new());
}
