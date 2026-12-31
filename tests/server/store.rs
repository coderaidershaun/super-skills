//! Provides tests of the store of `ingest` on disk, to support callers that share one project root so that a second call
//! changes no file, two servers at once copy 50 files under the size limit, and a changed or unwritable store refuses.

use std::fs;
use std::path::Path;

use serde_json::{Value, json};
use tempfile::TempDir;

use crate::{
    BINARY, STORE, assert_files_match, door_arguments, files_below, fixture_library, ingested,
    many_files_library, refused, start_server, start_server_over, version_folder,
};

const MAX_INGEST_BYTES: usize = 10_000;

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
    let arguments = json!({ "root": root, "items": [{ "skill": "srv-tdd" }] });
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
    let one = json!({ "root": root, "items": [{ "skill": "srv-tdd", "file": "SKILL.md" }] });
    ingested(&server, one).await;
    let folder = version_folder(&server, root).await;
    fs::write(folder.join("srv-tdd/SKILL.md"), "edited by hand\n").expect("edit");
    let whole = json!({ "root": root, "items": [{ "skill": "srv-tdd" }] });
    let refusal = refused(&server, whole).await;
    server.stop().await.expect("stop");

    assert_eq!(refusal["code"], "store_changed", "{refusal}");
    assert_eq!(files_below(&folder), ["srv-tdd/SKILL.md"]);
}

#[tokio::test]
async fn a_link_in_the_store_that_points_out_of_it_is_not_followed() {
    let project = TempDir::new().expect("a temp project");
    let outside = TempDir::new().expect("a temp folder outside the store");
    let root = project.path();
    let server = start_server().await;
    let folder = version_folder(&server, root).await;
    fs::create_dir_all(&folder).expect("make the version folder");
    std::os::unix::fs::symlink(outside.path(), folder.join("srv-tdd")).expect("a link");
    let skill_link = refused(
        &server,
        json!({ "root": root, "items": [
            { "skill": "srv-layout", "file": "SKILL.md" },
            { "skill": "srv-tdd" },
        ] }),
    )
    .await;
    assert!(
        !folder.join("srv-layout").exists(),
        "a refused call writes nothing"
    );
    let library_file = fixture_library().join("srv-latency/SKILL.md");
    fs::create_dir_all(folder.join("srv-latency")).expect("make a skill folder");
    std::os::unix::fs::symlink(&library_file, folder.join("srv-latency/SKILL.md")).expect("a link");
    let file_link = refused(
        &server,
        json!({ "root": root, "items": [{ "skill": "srv-latency", "file": "SKILL.md" }] }),
    )
    .await;
    server.stop().await.expect("stop");

    assert_eq!(skill_link["code"], "store_changed", "{skill_link}");
    assert_eq!(file_link["code"], "store_changed", "{file_link}");
    assert_eq!(files_below(outside.path()), Vec::<String>::new());
}

#[tokio::test]
async fn two_servers_at_once_copy_fifty_files_within_the_size_limit() {
    let libraries = TempDir::new().expect("a temp library folder");
    let library = many_files_library(libraries.path(), 50);
    let (first, second) = tokio::join!(start_server_over(&library), start_server_over(&library));
    for _ in 0..5 {
        let project = TempDir::new().expect("a temp project");
        let arguments = json!({ "root": project.path(), "items": [{ "skill": "many" }] });
        let (one, two) = tokio::join!(
            first.call("ingest", arguments.clone()),
            second.call("ingest", arguments.clone()),
        );
        for answer in [one.expect("ingest"), two.expect("ingest")] {
            assert!(!answer.is_error, "{}", answer.text);
            let bytes = answer.text.len();
            assert!(bytes <= MAX_INGEST_BYTES, "ingest answers {bytes} bytes");
            let answer: Value = serde_json::from_str(&answer.text).expect("the text is JSON");
            let files = answer["files"].as_array().map(Vec::len);
            assert_eq!(files, Some(50), "{answer}");
            assert_files_match(&answer, &library);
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
    let skill_folder = version_folder(&server, root).await.join("srv-tdd");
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
    let arguments = json!({ "root": root, "items": [{ "skill": "srv-tdd", "file": "tests.md" }] });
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
    if fs::write(store.join("probe"), "").is_ok() {
        eprintln!("this user can write into a folder of mode 555, so the test asserts nothing");
        return;
    }
    let server = start_server().await;
    let refusal = refused(
        &server,
        json!({ "root": root, "items": [{ "skill": "srv-tdd", "file": "tests.md" }] }),
    )
    .await;
    server.stop().await.expect("stop");
    fs::set_permissions(&store, fs::Permissions::from_mode(0o755)).expect("make it writable");

    assert_eq!(refusal["code"], "unwritable", "{refusal}");
    assert_eq!(files_below(root), Vec::<String>::new());
}
