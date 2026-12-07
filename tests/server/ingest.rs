//! The tool `ingest` through the `mcp` door: files copied into the store under a temp project
//! root, each with the answered sha256, and every refusal leaving the store as it was.

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use super_skills_client::Server;
use tempfile::TempDir;

use crate::{BINARY, call_door, door_arguments, frozen_library, start_server};

/// The default store, under the `root` of each call.
const STORE: &str = ".super-skills";

fn sha256_of(path: &Path) -> String {
    let bytes = fs::read(path).unwrap_or_else(|error| panic!("read {}: {error}", path.display()));
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// The library version that `head` reports over the frozen library.
async fn library_version(server: &Server) -> String {
    let head = server.call("head", json!({})).await.expect("head");
    let head: Value = serde_json::from_str(&head.text).expect("the text is JSON");
    head["version"].as_str().expect("a version").to_owned()
}

/// The folder of the store that holds the skill folders of the frozen library.
async fn version_folder(server: &Server, root: &Path) -> PathBuf {
    let version = library_version(server).await;
    let digits = &version.strip_prefix("sha256:").expect("sha256: version")[..12];
    root.join(STORE).join(digits)
}

/// Every file below `folder`, as a path from it with `/` between its parts, sorted.
fn files_below(folder: &Path) -> Vec<String> {
    let mut files = Vec::new();
    let mut folders = vec![folder.to_path_buf()];
    while let Some(next) = folders.pop() {
        for entry in fs::read_dir(&next).expect("read a folder") {
            let path = entry.expect("an entry").path();
            if path.is_dir() {
                folders.push(path);
            } else {
                let relative = path.strip_prefix(folder).expect("below the folder");
                files.push(relative.to_string_lossy().replace('\\', "/"));
            }
        }
    }
    files.sort();
    files
}

/// `super-skills mcp` over the frozen library, writing to `store` under the root of each call.
async fn start_server_with_store(store: &Path) -> Server {
    let mut arguments = door_arguments(&["mcp"]);
    arguments.extend(["--store".into(), store.as_os_str().to_owned()]);
    Server::start(BINARY, arguments).await.expect("start")
}

/// A successful answer as JSON, or a panic with the refusal.
async fn ingested(server: &Server, arguments: Value) -> Value {
    let answer = server
        .call("ingest", arguments.clone())
        .await
        .expect("ingest");
    assert!(!answer.is_error, "ingest {arguments}: {}", answer.text);
    serde_json::from_str(&answer.text).expect("the text is JSON")
}

/// Each `{skill, file, sha256}` of an answer holds the bytes of the library and is on disk
/// under `dir` with that sha256.
fn assert_files_match(answer: &Value) {
    let dir = PathBuf::from(answer["dir"].as_str().expect("a dir"));
    for file in answer["files"].as_array().expect("`files` is a list") {
        let skill = file["skill"].as_str().expect("a skill");
        let path = file["file"].as_str().expect("a file");
        let sha256 = file["sha256"].as_str().expect("a sha256");
        assert_eq!(sha256_of(&dir.join(skill).join(path)), sha256, "{file}");
        let source = frozen_library().join(skill).join(path);
        assert_eq!(sha256_of(&source), sha256, "{file}");
    }
}

#[tokio::test]
async fn one_whole_skill_lands_under_the_version_folder_with_a_gitignore() {
    let project = TempDir::new().expect("a temp project");
    let root = project.path();
    let server = start_server().await;
    let answer = ingested(
        &server,
        json!({ "root": root, "items": [{ "skill": "rex-code-tdd" }] }),
    )
    .await;
    let folder = version_folder(&server, root).await;
    server.stop().await.expect("stop");

    assert_eq!(
        answer["version"].as_str().map(str::len),
        Some(71),
        "{answer}"
    );
    assert_eq!(answer["dir"], json!(folder), "{answer}");
    assert_eq!(
        files_below(&folder.join("rex-code-tdd")),
        files_below(&frozen_library().join("rex-code-tdd"))
    );
    assert_eq!(
        answer["files"].as_array().map(Vec::len),
        Some(6),
        "{answer}"
    );
    assert_files_match(&answer);
    let gitignore = fs::read_to_string(root.join(STORE).join(".gitignore")).expect("a .gitignore");
    assert_eq!(gitignore, "*\n");
}

/// A refusal as JSON, or a panic with the answer.
async fn refused(server: &Server, arguments: Value) -> Value {
    let answer = server
        .call("ingest", arguments.clone())
        .await
        .expect("a result, not an MCP error");
    assert!(answer.is_error, "ingest {arguments}: {}", answer.text);
    serde_json::from_str(&answer.text).expect("the text is JSON")
}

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
async fn one_file_lands_alone() {
    let project = TempDir::new().expect("a temp project");
    let root = project.path();
    let server = start_server().await;
    let answer = ingested(
        &server,
        json!({ "root": root, "items": [{ "skill": "rex-code-tdd", "file": "mocking.md" }] }),
    )
    .await;
    let folder = version_folder(&server, root).await;
    server.stop().await.expect("stop");

    assert_eq!(files_below(&folder), ["rex-code-tdd/mocking.md"]);
    assert_eq!(
        answer["files"].as_array().map(Vec::len),
        Some(1),
        "{answer}"
    );
    assert_files_match(&answer);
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
async fn a_version_that_is_not_the_library_s_is_refused_with_changed() {
    let project = TempDir::new().expect("a temp project");
    let root = project.path();
    let server = start_server().await;
    let other = format!("sha256:{}", "0".repeat(64));
    let refusal = refused(
        &server,
        json!({ "root": root, "items": [{ "skill": "rex-code-tdd" }], "version": other }),
    )
    .await;
    let version = library_version(&server).await;
    let same = json!({ "root": root, "items": [{ "skill": "rex-code-tdd" }], "version": version });
    ingested(&server, same).await;
    server.stop().await.expect("stop");

    assert_eq!(refusal["code"], "changed", "{refusal}");
}

#[tokio::test]
async fn bad_arguments_are_refused_and_write_nothing() {
    let project = TempDir::new().expect("a temp project");
    let root = project.path();
    let every_skill: Vec<Value> = fs::read_dir(frozen_library())
        .expect("read the library")
        .map(|entry| json!({ "skill": entry.expect("an entry").file_name().to_string_lossy() }))
        .collect();
    let tdd = json!([{ "skill": "rex-code-tdd" }]);
    let calls = [
        json!({ "root": root, "items": every_skill }),
        json!({ "root": "relative/project", "items": tdd }),
        json!({ "root": root.join("no-such-folder"), "items": tdd }),
        json!({ "root": root, "items": [{ "skill": "rex-code-tdd", "file": "../x" }] }),
        json!({ "root": root, "items": [{ "skill": "../x" }] }),
        json!({ "root": root, "items": [{ "skill": "rex-code-tdd", "path": "tests.md" }] }),
        json!({ "root": root, "items": [] }),
    ];
    let server = start_server().await;
    let mut refusals = Vec::new();
    for arguments in calls {
        refusals.push(refused(&server, arguments).await);
    }
    server.stop().await.expect("stop");

    for refusal in &refusals {
        assert_eq!(refusal["code"], "bad_arguments", "{refusal}");
    }
    assert!(
        refusals[0]["message"]
            .as_str()
            .is_some_and(|message| message.contains("split")),
        "{}",
        refusals[0]
    );
    assert_eq!(files_below(root), Vec::<String>::new());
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

/// Every file of `rex-code-latency`, `rex-code-improve-codebase-architecture` and
/// `rex-mermaid-diagrams`, and the `SKILL.md` of `rex-code-tdd`: 50 files with long paths.
fn fifty_files() -> Value {
    json!([
        { "skill": "rex-code-latency" },
        { "skill": "rex-code-improve-codebase-architecture" },
        { "skill": "rex-mermaid-diagrams" },
        { "skill": "rex-code-tdd", "file": "SKILL.md" },
    ])
}

#[tokio::test]
async fn fifty_files_keep_to_the_size_limit() {
    let project = TempDir::new().expect("a temp project");
    let request = json!({ "root": project.path(), "items": fifty_files() });
    let server = start_server().await;
    let answer = server
        .call("ingest", request.clone())
        .await
        .expect("ingest");
    server.stop().await.expect("stop");

    assert!(!answer.is_error, "{}", answer.text);
    let bytes = answer.text.len();
    assert!(bytes <= 10_000, "ingest {request} answers {bytes} bytes");
    let answer: Value = serde_json::from_str(&answer.text).expect("the text is JSON");
    assert_eq!(
        answer["files"].as_array().map(Vec::len),
        Some(50),
        "{answer}"
    );
    assert_files_match(&answer);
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

#[tokio::test]
async fn both_doors_give_the_same_bytes() {
    let project = TempDir::new().expect("a temp project");
    let arguments = json!({ "root": project.path(), "items": [{ "skill": "rex-code-tdd" }] });
    let server = start_server().await;
    let answer = server
        .call("ingest", arguments.clone())
        .await
        .expect("ingest");
    server.stop().await.expect("stop");

    assert_eq!(
        (answer.is_error, answer.text),
        call_door("ingest", &arguments)
    );
}

#[tokio::test]
async fn the_store_option_names_the_store_folder() {
    let project = TempDir::new().expect("a temp project");
    let root = project.path();
    let server = start_server_with_store(Path::new(".agents/super-skills")).await;
    let answer = ingested(
        &server,
        json!({ "root": root, "items": [{ "skill": "rex-code-tdd", "file": "tests.md" }] }),
    )
    .await;
    server.stop().await.expect("stop");

    let dir = answer["dir"].as_str().expect("a dir");
    let store = root.join(".agents/super-skills");
    assert!(dir.starts_with(&*store.to_string_lossy()), "{answer}");
    assert_eq!(
        fs::read_to_string(store.join(".gitignore")).expect("a .gitignore"),
        "*\n"
    );
    assert!(!root.join(STORE).exists());
    assert_files_match(&answer);
}

#[tokio::test]
async fn a_store_option_that_leaves_the_root_is_refused_and_writes_nothing() {
    let project = TempDir::new().expect("a temp project");
    let outside = TempDir::new().expect("a temp folder outside the project");
    let root = project.path().join("app");
    fs::create_dir(&root).expect("make the project root");
    let stores = [
        outside.path().join("store"),
        PathBuf::from("../escaped"),
        PathBuf::from("."),
        PathBuf::from("a/../../b"),
    ];
    for store in stores {
        let server = start_server_with_store(&store).await;
        let refusal = refused(
            &server,
            json!({ "root": root, "items": [{ "skill": "rex-code-tdd", "file": "tests.md" }] }),
        )
        .await;
        server.stop().await.expect("stop");

        assert_eq!(
            refusal["code"], "bad_arguments",
            "--store {store:?}: {refusal}"
        );
    }
    assert_eq!(files_below(project.path()), Vec::<String>::new());
    assert_eq!(files_below(outside.path()), Vec::<String>::new());
}

/// A library of one skill with a 100-character name and 49 files of 100-character names: 50
/// files whose `{skill, file, sha256}` entries pass 10,000 bytes together.
fn long_named_library(folder: &Path) -> PathBuf {
    let library = folder.join("long");
    let skill = library.join("s".repeat(100));
    fs::create_dir_all(&skill).expect("make the skill folder");
    fs::write(
        skill.join("SKILL.md"),
        "---\nname: long\ndescription: A skill with long file names.\n---\n\n# Long\n",
    )
    .expect("write SKILL.md");
    for number in 0..49 {
        let name = format!("{number:02}{}.md", "f".repeat(95));
        fs::write(skill.join(name), format!("file {number}\n")).expect("write a file");
    }
    library
}

#[tokio::test]
async fn an_answer_over_the_size_limit_is_refused_before_any_write() {
    let project = TempDir::new().expect("a temp project");
    let libraries = TempDir::new().expect("a temp library folder");
    let library = long_named_library(libraries.path());
    let server = Server::start(
        BINARY,
        [
            "mcp".as_ref(),
            "--only".as_ref(),
            "--library".as_ref(),
            library.as_os_str(),
        ],
    )
    .await
    .expect("start");
    let skill = "s".repeat(100);
    let request = json!({ "root": project.path(), "items": [{ "skill": skill }] });
    let refusal = refused(&server, request).await;
    let half = json!({ "root": project.path(), "items": [
        { "skill": skill, "file": "SKILL.md" },
        { "skill": skill, "file": format!("00{}.md", "f".repeat(95)) },
    ] });
    let answer = server.call("ingest", half).await.expect("ingest");
    server.stop().await.expect("stop");

    assert_eq!(refusal["code"], "bad_arguments", "{refusal}");
    assert!(
        refusal["message"]
            .as_str()
            .is_some_and(|message| message.contains("split")),
        "{refusal}"
    );
    assert!(!answer.is_error, "{}", answer.text);
    let written = files_below(project.path());
    assert_eq!(written.len(), 3, "only the second call writes: {written:?}");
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
