//! Pages of the tool `search`: `limit`, `more`, and a cursor that gives
//! exactly the rest, or a typed refusal when it cannot.

use std::fs::OpenOptions;
use std::io::Write;
use std::path::PathBuf;

use serde::Deserialize;
use serde_json::{Value, json};

use super::answer::{main_library, refusal, result, run_search, rust_loop, skills};
use crate::call::{Door, copy_tree};

fn first_page_cursor(result: &Value) -> String {
    result["cursor"].as_str().expect("a cursor").to_owned()
}

#[derive(Deserialize)]
struct Search {
    index_version: String,
    results: [Page; 1],
}

#[derive(Deserialize)]
struct Page {
    items: [Item; 1],
    cursor: Option<String>,
    dropped: Vec<Item>,
}

#[derive(Deserialize)]
struct Item {
    skill: String,
}

fn first_item(libraries: &[PathBuf], arguments: &str) -> Search {
    let output = run_search(libraries, arguments);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stdout)
    );
    serde_json::from_slice(&output.stdout).expect("one item")
}

#[test]
fn an_exact_name_still_matches_when_the_whole_library_uses_its_words() {
    let library = main_library().with_file_name("skills-check-intents");
    let first = first_item(
        &[library],
        r#"{"requests":[{"id":"t","needs":["tide-almanac"]}],"limit":1}"#,
    );
    assert_eq!(first.results[0].items[0].skill, "tide-almanac");
}

#[test]
fn a_hidden_copy_cannot_reorder_results_across_a_page_boundary() {
    let extra = tempfile::tempdir().expect("second library");
    let libraries = [main_library(), extra.path().to_owned()];
    let request = r#"{"requests":[{"id":"t","needs":["time a call"]}],"limit":1}"#;
    let first = first_item(&libraries, request);
    let cursor = first.results[0].cursor.as_ref().expect("second page");
    let next = format!(
        r#"{{"requests":[{{"id":"t","needs":["time a call"]}}],"limit":1,"cursor":"{cursor}"}}"#
    );
    let second = first_item(&libraries, &next);
    let name = "fx-failure-policy";
    assert_eq!(first.results[0].items[0].skill, name);
    assert_eq!(second.results[0].items[0].skill, "fx-test-doubles");

    copy_tree(&libraries[0].join(name), &libraries[1].join(name));
    let fresh = first_item(&libraries, request);
    let continued = first_item(&libraries, &next);
    assert_eq!(fresh.index_version, first.index_version);
    assert_eq!(fresh.results[0].dropped[0].skill, name);
    assert_eq!(fresh.results[0].items[0].skill, name);
    assert_eq!(
        continued.results[0].items[0].skill,
        second.results[0].items[0].skill
    );
}

#[test]
fn a_cursor_from_before_the_ranking_change_is_refused_on_the_same_library() {
    // Captured from v0.6.0 call search --only --library tests/fixtures/skills-search
    // on 2027-01-02 with this request, before adding its cursor.
    let cursor = "c1.1.b548a6578d89205c.b1ca1792c9a9a95f";
    let arguments =
        format!(r#"{{"requests":[{{"id":"t","needs":["test"]}}],"limit":1,"cursor":"{cursor}"}}"#);
    assert_bad_cursor(&[main_library()], &arguments);
}

#[test]
fn reversing_library_priority_cannot_repeat_an_item_on_the_next_page() {
    let temp = tempfile::tempdir().expect("two libraries");
    let first = temp.path().join("first");
    let second = temp.path().join("second");
    for (library, name) in [(&first, "fx-debugging"), (&second, "fx-test-first")] {
        copy_tree(&main_library().join(name), &library.join(name));
    }
    let mut libraries = [first, second];
    let request = r#"{"requests":[{"id":"t","activity":"fix"}],"limit":1}"#;
    let before = first_item(&libraries, request);
    libraries.reverse();
    let after = first_item(&libraries, request);
    assert_eq!(before.index_version, after.index_version);
    assert_ne!(
        before.results[0].items[0].skill,
        after.results[0].items[0].skill
    );
    let cursor = before.results[0].cursor.as_ref().expect("second page");
    let next =
        format!(r#"{{"requests":[{{"id":"t","activity":"fix"}}],"limit":1,"cursor":"{cursor}"}}"#);
    assert_bad_cursor(&libraries, &next);
}

fn assert_bad_cursor(libraries: &[PathBuf], arguments: &str) {
    #[derive(Deserialize)]
    struct Refusal {
        code: String,
    }
    let output = run_search(libraries, arguments);
    assert_eq!(output.status.code(), Some(1));
    let refusal: Refusal = serde_json::from_slice(&output.stdout).expect("refusal");
    assert_eq!(refusal.code, "bad_cursor");
}

#[test]
fn cursor_returns_exactly_the_items_the_limit_held_back() {
    let libraries = [main_library()];

    let first = result(
        &libraries,
        &json!({ "requests": [rust_loop()], "limit": 2, "token_budget": 10_000 }),
    );
    let cursor = first_page_cursor(&first);
    let second = result(
        &libraries,
        &json!({ "requests": [rust_loop()], "limit": 2, "token_budget": 10_000, "cursor": cursor }),
    );
    let whole = result(
        &libraries,
        &json!({ "requests": [rust_loop()], "limit": 10, "token_budget": 10_000 }),
    );

    assert_eq!(skills(&first), ["fx-coding-rules", "fx-latency"]);
    assert_eq!(first["more"], 1);
    let parts: Vec<&str> = cursor.split('.').collect();
    assert_eq!(parts[..2], ["c1", "2"]);
    assert_eq!(parts[2].len(), 16);
    assert_eq!(parts[3].len(), 16);
    assert_eq!(skills(&second), ["fx-test-first"]);
    assert_eq!(second["more"], 0);
    assert_eq!(second["cursor"], Value::Null);
    let mut both_pages = skills(&first);
    both_pages.extend(skills(&second));
    assert_eq!(both_pages, skills(&whole));
}

#[test]
fn cursor_from_before_a_change_is_stale() {
    let copy = tempfile::tempdir().expect("temp folder");
    let library = copy.path().join("skills-search");
    copy_tree(&main_library(), &library);
    let first = result(
        std::slice::from_ref(&library),
        &json!({ "requests": [rust_loop()], "limit": 2, "token_budget": 10_000 }),
    );
    let next = json!({ "requests": [rust_loop()], "limit": 2, "token_budget": 10_000, "cursor": first_page_cursor(&first) });
    let mut skill_file = OpenOptions::new()
        .append(true)
        .open(library.join("fx-test-first/SKILL.md"))
        .expect("open SKILL.md");
    writeln!(skill_file, "One more line.").expect("append a line");

    let output = run_search(std::slice::from_ref(&library), &next.to_string());

    assert_eq!(
        refusal(&output),
        json!({ "code": "stale_cursor",
                "message": "the library changed since the cursor was made; search again without it" })
    );
}

#[test]
fn a_huge_limit_after_a_cursor_gives_the_rest() {
    let libraries = [main_library()];
    let first = result(
        &libraries,
        &json!({ "requests": [rust_loop()], "limit": 2, "token_budget": 10_000 }),
    );
    let rest = json!({ "requests": [rust_loop()], "limit": u64::MAX, "token_budget": 10_000,
                       "cursor": first_page_cursor(&first) });

    let second = result(&libraries, &rest);
    let server = Door::over(&[&main_library()]);
    let (is_error, tool) = server.call("search", &rest);
    let head = server.head();

    assert_eq!(skills(&second), ["fx-test-first"]);
    assert!(!is_error, "{tool}");
    assert_eq!(skills(&tool["results"][0]), ["fx-test-first"]);
    assert!(head["version"].is_string(), "the door still answers");
}

#[test]
fn cursor_accepts_the_same_facts_in_another_order() {
    let libraries = [main_library()];
    let reordered = json!({ "id": "T1",
            "facts": { "latency_scale": "ns_us", "languages": ["rust"], "writes_code": true },
            "activity": "build", "touches": ["threads"], "must_have": ["latency"] });
    let first = result(
        &libraries,
        &json!({ "requests": [rust_loop()], "limit": 2, "token_budget": 10_000 }),
    );

    let second = result(
        &libraries,
        &json!({ "requests": [reordered], "limit": 2, "token_budget": 10_000, "cursor": first_page_cursor(&first) }),
    );

    assert_eq!(skills(&second), ["fx-test-first"]);
}
