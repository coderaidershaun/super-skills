//! Provides a test of `head` over the embedded library to support browsing the library by category
//! so that each skill sits in its tree once, under the category its own header names.

use std::collections::BTreeMap;

use serde_json::json;

use crate::support::{
    SKILL_COUNT, answer, describe_all, files_below, library_folder, skill_names, start_server,
    temp_home,
};

#[tokio::test]
async fn head_answers_every_skill_and_the_tree_lists_each_under_its_category() {
    let home = temp_home();
    let server = start_server(home.path(), &[]).await;

    let head = answer(&server, "head", json!({ "include": ["names", "tree"] })).await;
    let names = skill_names(&server).await;
    let details = describe_all(&server, &names).await;

    assert_eq!(head["skills"], json!(SKILL_COUNT), "{head}");
    assert_eq!(head["library"], "super-skills");
    let mut on_disk: Vec<String> = files_below(&library_folder())
        .iter()
        .filter_map(|file| file.strip_suffix("/SKILL.md"))
        .map(str::to_owned)
        .collect();
    on_disk.sort();
    assert_eq!(
        names, on_disk,
        "the served names are the skill folders of library/"
    );
    let mut placed: BTreeMap<String, String> = BTreeMap::new();
    for (category, skills) in head["tree"].as_object().expect("`tree` is an object") {
        for entry in skills.as_array().expect("a list of skills") {
            let skill = entry["skill"].as_str().expect("a skill name").to_owned();
            assert_eq!(entry["layer"], details[&skill]["layer"], "{skill}");
            assert!(entry["card"].is_string(), "{entry}");
            let earlier = placed.insert(skill.clone(), category.clone());
            assert_eq!(earlier, None, "{skill} is in the tree twice");
        }
    }
    let expected: BTreeMap<String, String> = details
        .iter()
        .map(|(name, detail)| {
            let category = detail["category"].as_str().unwrap_or_else(|| {
                panic!("{name} has no category, so the tree cannot hold it: {detail}")
            });
            (name.clone(), category.to_owned())
        })
        .collect();
    assert_eq!(placed, expected);
    server.stop().await.expect("stop the server");
}
