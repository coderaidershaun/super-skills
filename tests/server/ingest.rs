//! Provides tests of the tool `ingest` through the `mcp` door, to support an orchestrator that hands files to workers
//! so that files land in the store under a temp project root and a call with bad arguments is refused before any write.

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::json;
use super_skills_client::Server;
use tempfile::TempDir;

use crate::{
    BINARY, STORE, assert_files_match, door_arguments, files_below, fixture_library, ingested,
    library_version, many_files_library, refused, start_server, start_server_over, version_folder,
};

/// `super-skills mcp` over the fixture library, writing to `store` under the root of each call.
async fn start_server_with_store(store: &Path) -> Server {
    let mut arguments = door_arguments(&["mcp"]);
    arguments.extend(["--store".into(), store.as_os_str().to_owned()]);
    Server::start(BINARY, arguments).await.expect("start")
}

#[tokio::test]
async fn one_whole_skill_lands_under_the_version_folder_with_a_gitignore() {
    let project = TempDir::new().expect("a temp project");
    let root = project.path();
    let server = start_server().await;
    let answer = ingested(
        &server,
        json!({ "root": root, "items": [{ "skill": "srv-tdd" }] }),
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
        files_below(&folder.join("srv-tdd")),
        files_below(&fixture_library().join("srv-tdd"))
    );
    assert_eq!(
        answer["files"].as_array().map(Vec::len),
        Some(6),
        "{answer}"
    );
    assert!(
        !answer.to_string().contains("sha256\":"),
        "a hash only when asked: {answer}"
    );
    assert_files_match(&answer, &fixture_library());
    let gitignore = fs::read_to_string(root.join(STORE).join(".gitignore")).expect("a .gitignore");
    assert_eq!(gitignore, "*\n");
}

#[tokio::test]
async fn keep_hashes_adds_the_sha256_of_each_file() {
    let project = TempDir::new().expect("a temp project");
    let server = start_server().await;
    let hashed = ingested(
        &server,
        json!({ "root": project.path(), "items": [{ "skill": "srv-tdd" }], "keep_hashes": true }),
    )
    .await;
    server.stop().await.expect("stop");

    for file in hashed["files"].as_array().expect("files") {
        assert!(file["sha256"].is_string(), "{file}");
    }
    assert_files_match(&hashed, &fixture_library());
}

#[tokio::test]
async fn a_version_that_is_not_the_library_s_is_refused_with_changed() {
    let project = TempDir::new().expect("a temp project");
    let root = project.path();
    let server = start_server().await;
    let other = format!("sha256:{}", "0".repeat(64));
    let refusal = refused(
        &server,
        json!({ "root": root, "items": [{ "skill": "srv-tdd" }], "version": other }),
    )
    .await;
    let version = library_version(&server).await;
    let same = json!({ "root": root, "items": [{ "skill": "srv-tdd" }], "version": version });
    ingested(&server, same).await;
    server.stop().await.expect("stop");

    assert_eq!(refusal["code"], "changed", "{refusal}");
}

#[tokio::test]
async fn bad_arguments_are_refused_and_write_nothing() {
    let project = TempDir::new().expect("a temp project");
    let root = project.path();
    let tdd = json!([{ "skill": "srv-tdd" }]);
    let calls = [
        json!({ "root": root, "items": [{ "skill": "srv-tdd", "file": "no-such-file.md" }] }),
        json!({ "root": "relative/project", "items": tdd }),
        json!({ "root": root.join("no-such-folder"), "items": tdd }),
        json!({ "root": root, "items": [{ "skill": "srv-tdd", "file": "../x" }] }),
        json!({ "root": root, "items": [{ "skill": "../x" }] }),
        json!({ "root": root, "items": [{ "skill": "srv-tdd", "path": "tests.md" }] }),
        json!({ "root": root, "items": [] }),
    ];
    let server = start_server().await;
    let mut refusals = Vec::new();
    for arguments in calls {
        refusals.push(refused(&server, arguments).await);
    }
    server.stop().await.expect("stop");

    assert_eq!(refusals[0]["code"], "not_found", "{}", refusals[0]);
    for refusal in &refusals[1..] {
        assert_eq!(refusal["code"], "bad_arguments", "{refusal}");
    }
    assert_eq!(files_below(root), Vec::<String>::new());
}

#[tokio::test]
async fn more_files_than_one_answer_holds_are_refused_with_how_many_fit() {
    let project = TempDir::new().expect("a temp project");
    let libraries = TempDir::new().expect("a temp library folder");
    let library = many_files_library(libraries.path(), 100);
    let server = start_server_over(&library).await;
    let refusal = refused(
        &server,
        json!({ "root": project.path(), "items": [{ "skill": "many" }] }),
    )
    .await;
    server.stop().await.expect("stop");

    assert_eq!(refusal["code"], "bad_arguments", "{refusal}");
    let message = refusal["message"].as_str().expect("a message");
    assert!(
        message.contains("split the items into calls of at most"),
        "{message}"
    );
    assert!(message.contains("`languages`"), "{message}");
    assert_eq!(files_below(project.path()), Vec::<String>::new());
}

#[tokio::test]
async fn languages_copies_the_files_of_those_languages_and_every_file_of_none() {
    let project = TempDir::new().expect("a temp project");
    let root = project.path();
    let server = start_server().await;
    let answer = ingested(
        &server,
        json!({ "root": root, "items": [{ "skill": "srv-errors", "languages": ["go", "ts"] }] }),
    )
    .await;
    let refusal = refused(
        &server,
        json!({ "root": root, "items": [
            { "skill": "srv-errors", "file": "go.md", "languages": ["go"] }
        ] }),
    )
    .await;
    server.stop().await.expect("stop");

    let files: Vec<&str> = answer["files"]
        .as_array()
        .expect("files")
        .iter()
        .map(|file| file["file"].as_str().expect("a file"))
        .collect();
    assert_eq!(files, ["SKILL.md", "go.md", "ts.md"], "{answer}");
    assert_files_match(&answer, &fixture_library());
    assert_eq!(refusal["code"], "bad_arguments", "{refusal}");
}

#[tokio::test]
async fn the_store_option_names_the_store_folder() {
    let project = TempDir::new().expect("a temp project");
    let root = project.path();
    let server = start_server_with_store(Path::new(".agents/super-skills")).await;
    let answer = ingested(
        &server,
        json!({ "root": root, "items": [{ "skill": "srv-tdd", "file": "tests.md" }] }),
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
    assert_eq!(
        files_below(Path::new(dir)),
        ["srv-tdd/tests.md"],
        "one file lands alone"
    );
    assert_files_match(&answer, &fixture_library());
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
            json!({ "root": root, "items": [{ "skill": "srv-tdd", "file": "tests.md" }] }),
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
