//! Recorded answers: the full answer to each of more than 30 calls over the embedded library is
//! committed under `tests/e2e/recorded/`, and every run must give the same bytes (D12).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde_json::{Value, json};
use super_skills_client::Server;
use tokio::task::JoinSet;

use crate::support::{call_door, start_server, temp_home};

/// Set to record every answer again. The answers are long JSON lines that no person types, and a
/// meant change of the library or the engine changes many of them at once; recording them from
/// the same table that the comparison reads keeps the two from drifting apart.
const RECORD_VARIABLE: &str = "SUPER_SKILLS_RECORD";

const RECORD_COMMAND: &str = "SUPER_SKILLS_RECORD=1 cargo test --test e2e --locked recorded";

/// The fewest calls that the table must hold.
const MIN_RECORDED: usize = 30;

const ACTIVITIES: [&str; 8] = [
    "build", "fix", "refactor", "design", "review", "audit", "test", "document",
];

const LANGUAGES: [&str; 5] = ["rust", "ts", "python", "go", "csharp"];

/// One call whose answer is recorded in `tests/e2e/recorded/<name>.json`.
struct Recorded {
    name: String,
    tool: &'static str,
    arguments: Value,
}

impl Recorded {
    fn new(name: impl Into<String>, tool: &'static str, arguments: Value) -> Self {
        Recorded {
            name: name.into(),
            tool,
            arguments,
        }
    }
}

fn search(name: impl Into<String>, arguments: Value) -> Recorded {
    Recorded::new(name, "search", arguments)
}

/// Each category with a form whose terms find the skills of that category.
fn category_forms() -> Vec<Recorded> {
    let forms = [
        (
            "coding-standards",
            json!({ "facts": { "writes_code": true, "languages": ["ts"] }, "touches": ["dependencies", "file-layout", "retry"] }),
        ),
        (
            "testing",
            json!({ "facts": { "writes_code": true }, "activity": "build", "artefacts": ["unit-test", "contract-test", "fitness-test", "integration-test"] }),
        ),
        (
            "design",
            json!({ "facts": { "writes_code": true }, "activity": "design", "touches": ["trade-offs", "unproven-approach"] }),
        ),
        (
            "code-health",
            json!({ "facts": { "writes_code": true }, "activity": "audit", "touches": ["architecture"] }),
        ),
        (
            "performance",
            json!({ "facts": { "writes_code": true, "languages": ["rust"], "latency_scale": "ns_us" }, "must_have": ["latency"] }),
        ),
        (
            "review",
            json!({ "facts": { "role": "plan-reviewer" }, "activity": "review" }),
        ),
        (
            "version-control",
            json!({ "facts": { "role": "git-commit" } }),
        ),
        ("diagrams", json!({ "artefacts": ["diagram"] })),
        (
            "agent-instructions",
            json!({ "activity": "document", "touches": ["sub-agent"], "artefacts": ["brief", "instructions"] }),
        ),
    ];
    forms
        .into_iter()
        .map(|(category, mut form)| {
            form["id"] = json!(category);
            search(
                format!("search-category-{category}"),
                json!({ "requests": [form], "categories": [category] }),
            )
        })
        .collect()
}

/// Every call of the table except the pages after the first of the paged form, whose cursors
/// come from the answers.
fn fixed_calls() -> Vec<Recorded> {
    let mut calls = vec![
        Recorded::new("head", "head", json!({})),
        Recorded::new(
            "head-include-all",
            "head",
            json!({ "include": ["vocabulary", "names", "skipped", "tree"] }),
        ),
        Recorded::new(
            "describe-code-essentials-gap-ts",
            "describe",
            json!({ "skills": ["code-essentials-kit", "code-safety-ts"] }),
        ),
        Recorded::new(
            "describe-code-latency",
            "describe",
            json!({ "skills": ["perf-latency", "diagram-mermaid"] }),
        ),
    ];
    for activity in ACTIVITIES {
        calls.push(search(
            format!("search-activity-{activity}"),
            json!({ "requests": [{ "id": activity, "facts": { "writes_code": true }, "activity": activity }] }),
        ));
    }
    calls.extend(category_forms());
    for language in LANGUAGES {
        calls.push(search(
            format!("search-language-{language}"),
            json!({ "requests": [{ "id": language, "facts": { "writes_code": true, "languages": [language] }, "activity": "build", "artefacts": ["unit-test"] }] }),
        ));
    }
    calls.extend([
        search(
            "search-needs-diagram",
            json!({ "requests": [{ "id": "diagram", "needs": ["draw a sequence diagram of the login flow"] }] }),
        ),
        search(
            "search-needs-latency",
            json!({ "requests": [{ "id": "latency", "facts": { "writes_code": true, "languages": ["rust"] }, "needs": ["remove allocations from the hot path", "pin threads to cores"] }] }),
        ),
        search(
            "search-needs-answer-for-person",
            json!({ "requests": [{ "id": "person", "needs": ["explain an answer of a model to a person"] }] }),
        ),
        search(
            "search-needs-summary-for-person",
            json!({ "requests": [{ "id": "summary", "facts": { "writes_code": false }, "activity": "document", "needs": ["a summary of the job in plain sentences for the user"] }] }),
        ),
        search(
            "search-needs-three",
            json!({ "requests": [{ "id": "three", "needs": ["write a brief for a sub-agent", "review a pull request", "grill me on this plan"] }] }),
        ),
        search(
            "search-alias-and-unknown-word",
            json!({ "requests": [{ "id": "alias", "facts": { "writes_code": true }, "activity": "bug fix", "touches": ["flaky-ci"] }] }),
        ),
        search(
            "search-kinds-method",
            json!({ "requests": [{ "id": "method", "facts": { "writes_code": true }, "activity": "design", "artefacts": ["plan", "diagram", "brief"] }], "kinds": ["method"] }),
        ),
        search(
            "search-small-budget",
            json!({ "requests": [{ "id": "small", "facts": { "writes_code": true, "languages": ["rust"] }, "activity": "build", "artefacts": ["unit-test", "integration-test"] }], "token_budget": 300 }),
        ),
        search(
            "search-two-forms-keep-hashes",
            json!({ "requests": [
                { "id": "one", "facts": { "writes_code": true, "languages": ["rust"] }, "activity": "fix" },
                { "id": "two", "touches": ["sub-agent"], "needs": ["explain the task to a worker"] }
            ], "limit": 3, "keep_hashes": true }),
        ),
    ]);
    calls
}

/// The arguments of one page of the paged form: `cursor` is `None` for the first page.
fn paged_arguments(cursor: Option<&str>) -> Value {
    let mut arguments = json!({
        "requests": [{
            "id": "pages",
            "facts": { "writes_code": true, "languages": ["rust"] },
            "activity": "design",
            "touches": ["trade-offs", "unproven-approach", "architecture", "file-layout"]
        }],
        "limit": 3,
        "token_budget": 3000
    });
    if let Some(cursor) = cursor {
        arguments["cursor"] = json!(cursor);
    }
    arguments
}

fn recorded_folder() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/e2e/recorded")
}

/// What one run of the table found.
#[derive(Default)]
struct Run {
    names: BTreeSet<String>,
    differing: Vec<String>,
}

impl Run {
    /// Calls `call` twice on `first`, once on `second` and once through the `call` door, checks
    /// that all four give the same bytes, and compares them with the recorded file, or writes it.
    /// Answers the text.
    async fn check(
        &mut self,
        first: &Server,
        second: &Server,
        home: &Path,
        call: &Recorded,
    ) -> String {
        let Recorded {
            name,
            tool,
            arguments,
        } = call;
        let text = text_of(first, tool, arguments).await;
        let again = text_of(first, tool, arguments).await;
        assert_eq!(
            text, again,
            "{name}: a second call in the same process gave other bytes"
        );
        let new_process = text_of(second, tool, arguments).await;
        assert_eq!(text, new_process, "{name}: a new process gave other bytes");
        let door = call_door(home, tool, arguments);
        assert_eq!(door.status.code(), Some(0), "{name}: the call door refused");
        let line = format!("{text}\n");
        assert_eq!(
            String::from_utf8_lossy(&door.stdout),
            line,
            "{name}: the call door gave other bytes"
        );
        let machine_paths = [env!("CARGO_MANIFEST_DIR"), &home.to_string_lossy()];
        for path in machine_paths {
            assert!(
                !text.contains(path),
                "{name}: the answer holds the path {path}"
            );
        }
        if *tool == "search" {
            assert_keyword_items_last_and_confirmed(name, &text);
        }

        assert!(
            self.names.insert(name.clone()),
            "{name} is in the table twice"
        );
        let file = recorded_folder().join(format!("{name}.json"));
        if std::env::var_os(RECORD_VARIABLE).is_some() {
            fs::write(&file, &line)
                .unwrap_or_else(|error| panic!("write {}: {error}", file.display()));
        } else if fs::read(&file).ok().as_deref() != Some(line.as_bytes()) {
            self.differing.push(name.clone());
        }
        text
    }
}

/// D12: no tier C item, which a keyword score found, stands before a tier A or B item, and each
/// one carries a `confirm` question.
fn assert_keyword_items_last_and_confirmed(name: &str, text: &str) {
    let answer: Value = serde_json::from_str(text).expect("the text is JSON");
    for result in answer["results"].as_array().expect("`results` is a list") {
        let items = result["items"].as_array().expect("`items` is a list");
        let tiers: Vec<&str> = items
            .iter()
            .map(|item| item["tier"].as_str().expect("a tier"))
            .collect();
        assert!(tiers.is_sorted(), "{name}: tiers out of order: {tiers:?}");
        for item in items.iter().filter(|item| item["tier"] == "C") {
            assert!(
                item.get("confirm").is_some(),
                "{name}: {item} has no confirm"
            );
        }
    }
}

/// The text of one answer that is no refusal.
async fn text_of(server: &Server, tool: &str, arguments: &Value) -> String {
    let answer = server
        .call(tool, arguments.clone())
        .await
        .unwrap_or_else(|error| panic!("{tool} {arguments}: {error}"));
    assert!(!answer.is_error, "{tool} {arguments}: {}", answer.text);
    answer.text
}

/// The names of the files of the recorded folder, less `.json`.
fn recorded_names() -> BTreeSet<String> {
    fs::read_dir(recorded_folder())
        .expect("read tests/e2e/recorded")
        .map(|entry| {
            entry
                .expect("a folder entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .filter_map(|file| file.strip_suffix(".json").map(str::to_owned))
        .collect()
}

#[tokio::test]
async fn each_recorded_answer_is_given_again_byte_for_byte_by_every_process_and_door() {
    let home = temp_home();
    let first = start_server(home.path(), &[]).await;
    let second = start_server(home.path(), &[]).await;
    let mut run = Run::default();

    for call in fixed_calls() {
        run.check(&first, &second, home.path(), &call).await;
    }
    let mut cursor: Option<String> = None;
    for page in 1.. {
        let call = search(
            format!("search-pages-{page}"),
            paged_arguments(cursor.as_deref()),
        );
        let text = run.check(&first, &second, home.path(), &call).await;
        let answer: Value = serde_json::from_str(&text).expect("the text is JSON");
        let result = &answer["results"][0];
        cursor = result["cursor"].as_str().map(str::to_owned);
        if cursor.is_none() {
            assert_eq!(result["more"], 0, "the last page has nothing after it");
            assert!(
                page >= 3,
                "the paged form must fill at least 3 pages, it filled {page}"
            );
            break;
        }
    }

    assert!(
        run.names.len() >= MIN_RECORDED,
        "only {} recorded calls",
        run.names.len()
    );
    let orphans: Vec<String> = recorded_names().difference(&run.names).cloned().collect();
    assert!(
        orphans.is_empty(),
        "tests/e2e/recorded holds answers of no call of the table, delete them: {orphans:?}"
    );
    assert!(
        run.differing.is_empty(),
        "the answers given now differ from the recorded answers in tests/e2e/recorded of {}: the library or the engine changed; if the change is meant, record again with `{RECORD_COMMAND}`",
        run.differing.join(", ")
    );
    first.stop().await.expect("stop the first server");
    second.stop().await.expect("stop the second server");
}

// An orchestrator searches for many tasks at once, so calls that one server answers at the same
// time must give the same bytes as calls answered one by one.
#[tokio::test]
async fn calls_sent_at_once_to_one_server_give_the_bytes_of_calls_sent_one_by_one() {
    let home = temp_home();
    let server = Arc::new(start_server(home.path(), &[]).await);
    let mut one_by_one = BTreeMap::new();
    for call in fixed_calls() {
        let text = text_of(&server, call.tool, &call.arguments).await;
        one_by_one.insert(call.name, text);
    }

    let mut tasks = JoinSet::new();
    for _ in 0..3 {
        for call in fixed_calls() {
            let server = Arc::clone(&server);
            tasks.spawn(async move {
                let text = text_of(&server, call.tool, &call.arguments).await;
                (call.name, text)
            });
        }
    }

    let mut differing = BTreeSet::new();
    while let Some(joined) = tasks.join_next().await {
        let (name, text) = joined.expect("a call task ends");
        if one_by_one[&name] != text {
            differing.insert(name);
        }
    }
    assert!(
        differing.is_empty(),
        "calls answered at the same time differ from calls answered one by one: {differing:?}"
    );
    let server = Arc::into_inner(server).expect("every task has ended");
    server.stop().await.expect("stop the server");
}
