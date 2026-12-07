//! The flow of an orchestrator over the embedded library: `search`, `describe` of the names found,
//! `ingest` of the chosen files into a temp project, then each file read from `dir`.

use std::collections::HashSet;
use std::fs;
use std::path::PathBuf;

use serde_json::{Value, json};

use crate::support::{answer, library_folder, sha256_hex, start_server, temp_home};

#[tokio::test]
async fn search_describe_ingest_then_read_gives_each_file_with_its_answered_sha256() {
    let home = temp_home();
    let project = tempfile::tempdir().expect("make a temp project");
    let server = start_server(home.path(), &[]).await;

    let form = json!({
        "id": "task-1",
        "facts": { "writes_code": true, "languages": ["rust"] },
        "activity": "build",
        "artefacts": ["integration-test"],
        "needs": ["retry a network call that times out"]
    });
    let found = answer(&server, "search", json!({ "requests": [form] })).await;
    let version = found["index_version"].clone();
    let items = found["results"][0]["items"]
        .as_array()
        .expect("items")
        .clone();
    assert!(!items.is_empty(), "the search found nothing: {found}");
    let names: Vec<Value> = items.iter().map(|item| item["skill"].clone()).collect();

    let described = answer(&server, "describe", json!({ "skills": names })).await;
    assert_eq!(described["version"], version);
    assert_eq!(described["more"], json!([]), "{described}");
    let details = described["skills"].as_array().expect("skills");
    let mut chosen = Vec::new();
    for (item, detail) in items.iter().zip(details) {
        assert_eq!(
            item["skill"], detail["skill"],
            "describe answers in the order asked"
        );
        assert_eq!(item["url"], detail["url"]);
        if let Some(sha256) = item.get("sha256") {
            assert_eq!(
                sha256, &detail["sha256"],
                "search and describe agree on SKILL.md"
            );
        }
        chosen.push(json!({ "skill": item["skill"], "file": "SKILL.md" }));
        for file in item["files"].as_array().into_iter().flatten() {
            chosen.push(json!({ "skill": item["skill"], "file": file["path"] }));
        }
        // The worker may open each `open_when` target, so it gets those files too.
        for open in item["open_when"].as_array().into_iter().flatten() {
            let skill = open.get("skill").unwrap_or(&item["skill"]);
            let file = open.get("file").cloned().unwrap_or(json!("SKILL.md"));
            chosen.push(json!({ "skill": skill, "file": file }));
        }
    }
    let mut seen = HashSet::new();
    chosen.retain(|item| seen.insert(item.to_string()));

    let root = project.path().to_str().expect("a UTF-8 temp path");
    let ingested = answer(
        &server,
        "ingest",
        json!({ "root": root, "version": version, "items": chosen }),
    )
    .await;

    assert_eq!(ingested["version"], version);
    let dir = PathBuf::from(ingested["dir"].as_str().expect("a dir"));
    assert!(
        dir.starts_with(project.path().join(".super-skills")),
        "{}",
        dir.display()
    );
    let files = ingested["files"].as_array().expect("files");
    assert_eq!(
        files.len(),
        chosen.len(),
        "one answered file for each chosen item"
    );
    for (file, asked) in files.iter().zip(&chosen) {
        assert_eq!(
            (&file["skill"], &file["file"]),
            (&asked["skill"], &asked["file"])
        );
        let relative = format!(
            "{}/{}",
            file["skill"].as_str().unwrap(),
            file["file"].as_str().unwrap()
        );
        let bytes = fs::read(dir.join(&relative))
            .unwrap_or_else(|error| panic!("read {relative} from dir: {error}"));
        assert_eq!(sha256_hex(&bytes), file["sha256"], "{relative}");
        let library_bytes = fs::read(library_folder().join(&relative)).expect("the library file");
        assert!(
            bytes == library_bytes,
            "{relative} is a byte copy of the library file"
        );
    }
    assert!(
        fs::read_dir(home.path())
            .expect("read the temp home")
            .next()
            .is_none(),
        "the server wrote under its home folder"
    );
    server.stop().await.expect("stop the server");
}
