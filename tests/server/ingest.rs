//! The tool `ingest` through the `mcp` door: files copied into the store under a temp project
//! root, each with the answered sha256, and a call with bad arguments refused before any write.

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use super_skills_client::Server;
use tempfile::TempDir;

use crate::{BINARY, call_door, door_arguments, frozen_library, start_server};

/// The default store, under the `root` of each call.
pub(super) const STORE: &str = ".super-skills";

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
pub(super) async fn version_folder(server: &Server, root: &Path) -> PathBuf {
    let version = library_version(server).await;
    let digits = &version.strip_prefix("sha256:").expect("sha256: version")[..12];
    root.join(STORE).join(digits)
}

/// Every file below `folder`, as a path from it with `/` between its parts, sorted.
pub(super) fn files_below(folder: &Path) -> Vec<String> {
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
pub(super) async fn ingested(server: &Server, arguments: Value) -> Value {
    let answer = server
        .call("ingest", arguments.clone())
        .await
        .expect("ingest");
    assert!(!answer.is_error, "ingest {arguments}: {}", answer.text);
    serde_json::from_str(&answer.text).expect("the text is JSON")
}

/// Each `{skill, file, sha256}` of an answer holds the bytes of the library and is on disk
/// under `dir` with that sha256.
pub(super) fn assert_files_match(answer: &Value) {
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
pub(super) async fn refused(server: &Server, arguments: Value) -> Value {
    let answer = server
        .call("ingest", arguments.clone())
        .await
        .expect("a result, not an MCP error");
    assert!(answer.is_error, "ingest {arguments}: {}", answer.text);
    serde_json::from_str(&answer.text).expect("the text is JSON")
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

/// Every file of `rex-code-latency`, `rex-code-improve-codebase-architecture` and
/// `rex-mermaid-diagrams`, and the `SKILL.md` of `rex-code-tdd`: 50 files with long paths.
pub(super) fn fifty_files() -> Value {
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
