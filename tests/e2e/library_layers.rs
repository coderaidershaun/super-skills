//! Provides tests over every skill of `library/` for its layer and its name, to support a reader who sees only a name
//! so that `-kit` marks exactly the molecules, the prefix names the category, and no skill is an organism.

use std::collections::BTreeMap;

use serde_json::Value;

use crate::support::{describe_all, skill_names, start_server, temp_home};

/// The most skills that one skill links to (rule M15).
const MAX_LINKS: usize = 3;

/// The suffix of the name of each molecule, and of no atom.
const MOLECULE_SUFFIX: &str = "-kit";

/// The prefix of a skill name for each category: one prefix, one category.
const PREFIXES: [(&str, &str); 10] = [
    ("coding-standards", "code-"),
    ("testing", "test-"),
    ("design", "design-"),
    ("code-health", "audit-"),
    ("performance", "perf-"),
    ("review", "review-"),
    ("diagrams", "diagram-"),
    ("agent-instructions", "agent-"),
    ("version-control", "git-"),
    ("writing", "write-"),
];

/// The `describe` detail of every skill of the embedded library, by name.
async fn library_details() -> BTreeMap<String, Value> {
    let home = temp_home();
    let server = start_server(home.path(), &[]).await;
    let names = skill_names(&server).await;
    let details = describe_all(&server, &names).await;
    server.stop().await.expect("stop the server");
    details
}

fn links(detail: &Value) -> Vec<&str> {
    detail["links"]
        .as_array()
        .expect("`links` is a list")
        .iter()
        .map(|link| link.as_str().expect("a skill name"))
        .collect()
}

#[tokio::test]
async fn every_library_skill_is_an_atom_or_a_molecule_of_at_most_3_atoms() {
    let details = library_details().await;

    let mut problems = Vec::new();
    for (name, detail) in &details {
        let layer = detail["layer"].as_str().expect("a layer");
        let linked = links(detail);
        if !["atom", "molecule"].contains(&layer) {
            problems.push(format!("{name} is a {layer}, linking to {linked:?}"));
        }
        if linked.len() > MAX_LINKS {
            problems.push(format!(
                "{name} links to {} skills: {linked:?}",
                linked.len()
            ));
        }
    }
    assert!(problems.is_empty(), "{problems:#?}");
}

#[tokio::test]
async fn a_library_skill_name_ends_in_kit_exactly_when_the_skill_is_a_molecule() {
    let details = library_details().await;

    let mut problems = Vec::new();
    for (name, detail) in &details {
        let is_molecule = detail["layer"] == "molecule";
        if name.ends_with(MOLECULE_SUFFIX) != is_molecule {
            problems.push(format!("{name} is a {}", detail["layer"]));
        }
    }
    assert!(
        problems.is_empty(),
        "a molecule's name ends in {MOLECULE_SUFFIX}, and no atom's does: {problems:#?}"
    );
}

#[test]
fn every_category_of_the_vocabulary_has_one_prefix_and_no_prefix_is_shared() {
    let terms: Value =
        serde_json::from_str(include_str!("../../vocab/terms.json")).expect("terms.json is JSON");
    let mut categories: Vec<&str> = terms["categories"]["terms"]
        .as_array()
        .expect("a list of categories")
        .iter()
        .map(|term| term["term"].as_str().expect("a term"))
        .collect();
    categories.sort_unstable();
    let mut named: Vec<&str> = PREFIXES.iter().map(|(category, _)| *category).collect();
    named.sort_unstable();
    let mut prefixes: Vec<&str> = PREFIXES.iter().map(|(_, prefix)| *prefix).collect();
    prefixes.sort_unstable();
    prefixes.dedup();

    assert_eq!(named, categories);
    assert_eq!(prefixes.len(), PREFIXES.len());
}

#[tokio::test]
async fn a_library_skill_name_starts_with_the_prefix_of_its_category() {
    let details = library_details().await;
    let prefixes: BTreeMap<&str, &str> = PREFIXES.into_iter().collect();

    let mut problems = Vec::new();
    for (name, detail) in &details {
        let category = detail["category"].as_str().unwrap_or("none");
        match prefixes.get(category) {
            Some(prefix) if name.starts_with(prefix) => {}
            Some(prefix) => problems.push(format!("{name} is in {category}: {prefix}")),
            None => problems.push(format!("{name} is in {category}, which has no prefix")),
        }
    }
    assert!(problems.is_empty(), "{problems:#?}");
}
