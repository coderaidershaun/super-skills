//! The differential proof of rule D1: each answer of `super-skills call` over the frozen fixture
//! equals, as a JSON value, the answer that rex 0.18.0 gave to the same request.

use std::collections::HashMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde::Deserialize;
use serde_json::{Value, json};

/// The fewest recorded answers that make the proof, as rule D1 sets it.
const LEAST_COMPARED: usize = 60;

/// The meanings of the vocabulary reworded on purpose: group, term, and its meaning now.
const REWORDED_MEANINGS: &[(&str, &str, &str)] = &[(
    "facts",
    "languages",
    "The languages of the task's code, each by its short name, such as rust or ts.",
)];

/// The `supplied_by` labels reworded on purpose: the label of rex 0.18.0 and the label now. The
/// labels named the orchestrator that supplied a fact, and are not terms.
const REWORDED_LABELS: &[(&str, &str)] = &[("mod", "program"), ("decision-agent", "agent")];

/// The default `token_budget` of rex 0.18.0 for each item of `limit`, and its default `limit`. The
/// default is 1000 now, so a `search` request that names no budget is sent with the budget rex
/// gave it, and the answers stay comparable.
const REX_TOKENS_PER_ITEM: u64 = 200;
const REX_DEFAULT_LIMIT: u64 = 10;

/// The values that the refusal of an unknown `include` value lists now, and in rex 0.18.0,
/// which had no `tree`.
const INCLUDE_VALUES_NOW: &str = r#""names", "skipped" and "tree""#;
const INCLUDE_VALUES_REX: &str = r#""names" and "skipped""#;

/// Each item of the proof that the requests must cover.
const PROOF_ITEMS: &[&str] = &[
    "lookup A",
    "lookup B",
    "lookup C",
    "activity build",
    "activity fix",
    "activity refactor",
    "activity design",
    "activity review",
    "activity audit",
    "activity test",
    "activity document",
    "language rust",
    "language ts",
    "language python",
    "language uncovered",
    "several forms",
    "limit",
    "cursor to last page",
    "kinds",
    "categories",
    "over_budget",
    "keep_hashes",
    "bad_arguments",
    "bad_cursor",
    "stale_cursor",
    "head include none",
    "head include vocabulary",
    "head include names",
    "head include skipped",
    "head include unknown",
];

/// One line of `requests.jsonl`.
#[derive(Deserialize)]
struct Request {
    id: String,
    covers: Vec<String>,
    tool: String,
    arguments: Value,
    /// The id of an earlier request whose recorded first result gives the cursor.
    cursor_from: Option<String>,
}

/// One line of `answers.jsonl`: what rex 0.18.0 answered.
#[derive(Deserialize)]
struct Recorded {
    id: String,
    is_error: bool,
    answer: Value,
}

fn fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/rex-0.18.0")
}

fn read_lines<T: for<'de> Deserialize<'de>>(name: &str) -> Vec<T> {
    let path = fixture().join(name);
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("read {}: {error}", path.display()));
    text.lines()
        .map(|line| {
            serde_json::from_str(line)
                .unwrap_or_else(|error| panic!("{}: {error}: {line}", path.display()))
        })
        .collect()
}

/// The requests and what rex answered to each, checked to be in the same order.
fn recorded() -> Vec<(Request, Recorded)> {
    let requests: Vec<Request> = read_lines("requests.jsonl");
    let answers: Vec<Recorded> = read_lines("answers.jsonl");
    assert_eq!(requests.len(), answers.len(), "one answer for each request");
    for (request, answer) in requests.iter().zip(&answers) {
        assert_eq!(
            request.id, answer.id,
            "answers are in the order of the requests"
        );
    }
    requests.into_iter().zip(answers).collect()
}

/// The arguments as sent to rex, with the cursor of an earlier recorded answer when one is named,
/// and with the default budget of rex written out when a `search` names none.
fn arguments_of(request: &Request, answers: &HashMap<&str, &Recorded>) -> Value {
    let mut arguments = request.arguments.clone();
    if request.tool == "search" && arguments.is_object() && arguments.get("token_budget").is_none()
    {
        let limit = arguments.get("limit").and_then(Value::as_u64);
        let limit = limit.unwrap_or(REX_DEFAULT_LIMIT);
        arguments["token_budget"] = json!(REX_TOKENS_PER_ITEM.saturating_mul(limit));
    }
    if let Some(earlier) = &request.cursor_from {
        let cursor = &answers[earlier.as_str()].answer["results"][0]["cursor"];
        assert!(
            cursor.is_string(),
            "{earlier} gives a cursor to {}",
            request.id
        );
        arguments["cursor"] = cursor.clone();
    }
    arguments
}

/// Runs `super-skills call <tool>` over the frozen library alone: whether it refused, and its line.
fn call(tool: &str, arguments: &Value) -> (bool, Value) {
    let library = fixture().join("library");
    let mut child = Command::new(env!("CARGO_BIN_EXE_super-skills"))
        .arg("call")
        .arg(tool)
        .arg("--only")
        .arg("--library")
        .arg(&library)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("start super-skills");
    child
        .stdin
        .take()
        .expect("stdin is piped")
        .write_all(arguments.to_string().as_bytes())
        .expect("write the arguments");
    let output = child.wait_with_output().expect("super-skills ends");
    let is_error = match output.status.code() {
        Some(0) => false,
        Some(1) => true,
        other => panic!(
            "call {tool} exited {other:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        ),
    };
    let line = serde_json::from_slice(&output.stdout).expect("one JSON line on stdout");
    (is_error, line)
}

/// Removes the fields that this crate adds or changes by design, `protocol`, `engine` and the `url`
/// of each item, after checking their form.
fn set_aside_named_fields(tool: &str, answer: &mut Value) {
    if tool == "head" {
        let protocol = answer
            .as_object_mut()
            .and_then(|head| head.remove("protocol"));
        assert_eq!(protocol, Some(json!("skills/2")), "{answer}");
        let engine = answer
            .as_object_mut()
            .and_then(|head| head.remove("engine"));
        let engine = engine.as_ref().and_then(Value::as_str).unwrap_or("");
        assert!(engine.starts_with("super-skills/"), "engine {engine}");
        return;
    }
    let results = answer["results"].as_array_mut().expect("results is a list");
    for result in results {
        let items = result["items"].as_array_mut().expect("items is a list");
        for item in items {
            let url = item.as_object_mut().and_then(|item| item.remove("url"));
            let url = url.as_ref().and_then(Value::as_str).unwrap_or("");
            assert!(url.starts_with("skill://library/"), "url {url}");
        }
    }
}

/// The answer of rex with each allowed difference applied, each one a line of the fixture's
/// DELTAS.md, so that what is left must be equal.
fn expected_now(tool: &str, is_error: bool, mut answer: Value) -> Value {
    if tool != "head" {
        return answer;
    }
    if is_error {
        if let Some(message) = answer["message"].as_str() {
            let message = message.replace(INCLUDE_VALUES_REX, INCLUDE_VALUES_NOW);
            answer["message"] = json!(message);
        }
        return answer;
    }
    answer.as_object_mut().map(|head| head.remove("protocol"));
    if answer.get("terms").is_some() {
        for (group, term, meaning) in REWORDED_MEANINGS {
            let terms = answer["terms"][group]["terms"]
                .as_array_mut()
                .expect("a group holds terms");
            let entry = terms
                .iter_mut()
                .find(|entry| entry["term"] == *term)
                .unwrap_or_else(|| panic!("rex has the term {term}"));
            entry["about"] = json!(meaning);
        }
        for fact in answer["terms"]["facts"]["terms"]
            .as_array_mut()
            .expect("the facts hold terms")
        {
            let Some(label) = fact["supplied_by"].as_str() else {
                continue;
            };
            let (_, now) = REWORDED_LABELS
                .iter()
                .find(|(old, _)| *old == label)
                .unwrap_or_else(|| panic!("rex has no other label than {label}"));
            fact["supplied_by"] = json!(now);
        }
    }
    answer
}

/// Fitness, because the engine was moved from rex 0.18.0, not written again: a search that matched
/// skills to a task in another way would fail no loud check, and only this comparison sees it. The
/// answers were recorded once by the fixture's record script, so the test needs no rex.
#[test]
fn each_answer_equals_the_answer_of_rex_0_18_0() {
    let recorded = recorded();
    let answers: HashMap<&str, &Recorded> = recorded
        .iter()
        .map(|(_, answer)| (answer.id.as_str(), answer))
        .collect();
    let mut differences = Vec::new();
    for (request, rex) in &recorded {
        let (is_error, mut actual) = call(&request.tool, &arguments_of(request, &answers));
        if !is_error {
            set_aside_named_fields(&request.tool, &mut actual);
        }
        let expected = expected_now(&request.tool, rex.is_error, rex.answer.clone());
        if (is_error, &actual) != (rex.is_error, &expected) {
            differences.push(format!(
                "{}\n  rex:  {expected}\n  now:  {actual}",
                request.id
            ));
        }
    }

    println!(
        "compared {} answers with rex 0.18.0, {} differ",
        recorded.len(),
        differences.len()
    );
    assert!(differences.is_empty(), "{}", differences.join("\n"));
    assert!(
        recorded.len() >= LEAST_COMPARED,
        "{} answers",
        recorded.len()
    );
}

#[test]
fn the_requests_cover_each_item_of_the_proof() {
    let recorded = recorded();
    let mut unshown = Vec::new();
    for (request, rex) in &recorded {
        for item in &request.covers {
            if !PROOF_ITEMS.contains(&item.as_str()) || !holds(item, request, rex) {
                unshown.push(format!("{} does not show {item}", request.id));
            }
        }
    }
    assert!(unshown.is_empty(), "{}", unshown.join("\n"));
    for item in PROOF_ITEMS {
        let covering = recorded
            .iter()
            .filter(|(request, _)| request.covers.iter().any(|covered| covered == item))
            .count();
        assert!(covering > 0, "no request covers {item}");
    }
    let last_page = recorded.iter().any(|(request, rex)| {
        request.cursor_from.is_some() && rex.answer["results"][0]["cursor"].is_null()
    });
    assert!(last_page, "a followed cursor reaches the last page");
}

/// Whether the request, or what rex answered to it, shows the item of the proof that it claims.
fn holds(item: &str, request: &Request, rex: &Recorded) -> bool {
    let arguments = &request.arguments;
    let answer = &rex.answer;
    let forms = arguments["requests"]
        .as_array()
        .map_or(&[][..], Vec::as_slice);
    let results = answer["results"].as_array().map_or(&[][..], Vec::as_slice);
    let items = || {
        results
            .iter()
            .flat_map(|result| result["items"].as_array().into_iter().flatten())
    };
    let include = || arguments["include"].as_array().into_iter().flatten();
    match item {
        "lookup A" | "lookup B" | "lookup C" => {
            let tier = &item["lookup ".len()..];
            items().any(|found| found["tier"] == tier)
        }
        "language uncovered" => results.iter().any(|result| {
            let gaps = result["gaps"].as_array().into_iter().flatten();
            gaps.into_iter().any(|gap| {
                gap["need"]
                    .as_str()
                    .is_some_and(|need| need.starts_with("languages:"))
            })
        }),
        "several forms" => forms.len() > 1,
        "limit" | "kinds" | "categories" => arguments.get(item).is_some(),
        "keep_hashes" => arguments["keep_hashes"] == true,
        "cursor to last page" => {
            request.cursor_from.is_some()
                || results.iter().any(|result| result["cursor"].is_string())
        }
        "over_budget" => results.iter().any(|result| result["over_budget"] == true),
        "bad_arguments" | "bad_cursor" | "stale_cursor" => rex.is_error && answer["code"] == item,
        "head include none" => {
            request.tool == "head" && !rex.is_error && include().next().is_none()
        }
        "head include unknown" => request.tool == "head" && rex.is_error,
        _ => {
            if let Some(name) = item.strip_prefix("head include ") {
                request.tool == "head" && include().any(|value| value == name)
            } else if let Some(term) = item.strip_prefix("activity ") {
                forms.iter().any(|form| form["activity"] == term)
            } else if let Some(language) = item.strip_prefix("language ") {
                forms.iter().any(|form| names_language(form, language))
            } else {
                false
            }
        }
    }
}

/// Whether a form names `language`, by its short name or, for `ts`, by its full name.
fn names_language(form: &Value, language: &str) -> bool {
    let named = form["facts"]["languages"].as_array().into_iter().flatten();
    named.filter_map(Value::as_str).any(|name| {
        let name = name.to_lowercase();
        name == language || (language == "ts" && name == "typescript")
    })
}
