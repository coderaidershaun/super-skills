//! Provides the flow of an orchestrator over the embedded library, `search`, `describe` of the names found, `ingest` of the
//! chosen files, then each file read at its answered `path`, to support orchestrators so that the paths they hand on hold the library's bytes.

use std::collections::HashSet;
use std::fs;
use std::path::PathBuf;

use serde_json::{Value, json};

use crate::support::{answer, library_folder, start_server, temp_home};

#[tokio::test]
async fn search_describe_ingest_then_read_gives_each_file_at_its_answered_path() {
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
    let found = answer(
        &server,
        "search",
        json!({ "requests": [form], "keep_hashes": true }),
    )
    .await;
    let version = found["index_version"].clone();
    let items = found["results"][0]["items"]
        .as_array()
        .expect("items")
        .clone();
    assert!(!items.is_empty(), "the search found nothing: {found}");
    let names: Vec<Value> = items.iter().map(|item| item["skill"].clone()).collect();

    // An agent asks again for the skills that one answer could not hold, as `more` names them.
    let mut details = Vec::new();
    let mut asked = names.clone();
    while !asked.is_empty() {
        let described = answer(
            &server,
            "describe",
            json!({ "skills": asked, "keep_hashes": true }),
        )
        .await;
        assert_eq!(described["version"], version);
        details.extend(described["skills"].as_array().expect("skills").clone());
        asked = described["more"].as_array().expect("more").clone();
    }
    let details = &details;
    let mut chosen = Vec::new();
    for (item, detail) in items.iter().zip(details) {
        assert_eq!(
            item["skill"], detail["skill"],
            "describe answers in the order asked"
        );
        for field in ["path", "layer", "links"] {
            assert_eq!(item[field], detail[field], "{field}");
        }
        assert_eq!(
            item["sha256"], detail["sha256"],
            "search and describe agree on SKILL.md"
        );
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
        let path = PathBuf::from(file["path"].as_str().expect("a path"));
        assert_eq!(path, dir.join(&relative), "{relative}");
        let bytes =
            fs::read(&path).unwrap_or_else(|error| panic!("read {relative} at its path: {error}"));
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
