//! Tool calls through the `mcp` door: the same bytes as the `call` door, a refusal as one
//! `{code, message}` text block marked as an error, and answers that keep to their size limits.

use serde_json::{Value, json};
use super_skills_client::ClientError;

use crate::{call_door, start_server};

const MAX_HEAD_BYTES: usize = 10_000;
/// 2.5 bytes for each of the 2,000 tokens of the default `token_budget`.
const MAX_DEFAULT_FORM_BYTES: usize = 5_000;

/// One form that finds more skills of the frozen library than the default budget lets one page
/// hold, so the size limit, not `limit`, ends its first page.
fn rust_build_form() -> Value {
    json!({
        "id": "t1",
        "facts": { "writes_code": true, "languages": ["rust"] },
        "activity": "build",
        "touches": ["outside-input", "retry", "file-layout", "dependencies", "long-running", "architecture"],
        "artefacts": ["integration-test", "fitness-test", "contract-test", "plan"],
        "needs": ["handle errors from a network call"],
    })
}

#[tokio::test]
async fn both_doors_give_the_same_bytes_for_the_same_arguments() {
    let calls = [
        ("head", json!({})),
        (
            "head",
            json!({ "include": ["vocabulary", "names", "skipped", "tree"] }),
        ),
        ("head", json!({ "include": "names" })),
        ("search", json!({ "requests": [rust_build_form()] })),
        (
            "search",
            json!({ "requests": [rust_build_form()], "limit": 2, "keep_hashes": true }),
        ),
        (
            "search",
            json!({ "requests": [{ "id": "x", "colour": "red" }] }),
        ),
    ];
    let server = start_server().await;
    for (tool, arguments) in calls {
        let answer = server
            .call(tool, arguments.clone())
            .await
            .expect("one text block");
        let door = call_door(tool, &arguments);
        assert_eq!((answer.is_error, answer.text), door, "{tool} {arguments}");
    }
    server.stop().await.expect("stop");
}

/// The client refuses any result that is not exactly one text block with no
/// `structuredContent`, so an answer at all proves that form.
#[tokio::test]
async fn a_refusal_is_one_text_block_of_code_and_message_marked_as_an_error() {
    let server = start_server().await;
    let arguments = json!({ "requests": [rust_build_form()], "cursor": "eyJvIjoxMH0" });
    let answer = server
        .call("search", arguments)
        .await
        .expect("one text block");
    server.stop().await.expect("stop");

    assert!(answer.is_error, "{}", answer.text);
    let refusal: Value = serde_json::from_str(&answer.text).expect("the text is JSON");
    let fields: Vec<&str> = refusal
        .as_object()
        .expect("an object")
        .keys()
        .map(String::as_str)
        .collect();
    assert_eq!(fields, ["code", "message"], "{refusal}");
    assert_eq!(refusal["code"], "bad_cursor", "{refusal}");
}

#[tokio::test]
async fn a_bad_argument_stays_a_result() {
    let server = start_server().await;
    let answer = server
        .call("head", json!({ "include": 7 }))
        .await
        .expect("a result, not an MCP error");
    server.stop().await.expect("stop");

    assert!(answer.is_error, "{}", answer.text);
    let refusal: Value = serde_json::from_str(&answer.text).expect("the text is JSON");
    assert_eq!(refusal["code"], "bad_arguments", "{refusal}");
}

#[tokio::test]
async fn a_tool_that_is_not_listed_is_an_mcp_error() {
    let server = start_server().await;
    let outcome = server.call("get", json!({})).await;
    server.stop().await.expect("stop");

    assert!(
        matches!(outcome, Err(ClientError::Request(_))),
        "{outcome:?}"
    );
}

#[tokio::test]
async fn head_with_every_part_keeps_to_its_size_limit() {
    let request = json!({ "include": ["vocabulary", "names", "skipped", "tree"] });
    let server = start_server().await;
    let answer = server.call("head", request.clone()).await.expect("head");
    server.stop().await.expect("stop");

    assert!(!answer.is_error, "{}", answer.text);
    let bytes = answer.text.len();
    assert!(
        bytes <= MAX_HEAD_BYTES,
        "head {request} answers {bytes} bytes"
    );
}

#[tokio::test]
async fn one_search_form_at_the_default_budget_keeps_to_its_size_limit() {
    let request = json!({ "requests": [rust_build_form()] });
    let server = start_server().await;
    let answer = server
        .call("search", request.clone())
        .await
        .expect("search");
    server.stop().await.expect("stop");

    assert!(!answer.is_error, "{}", answer.text);
    let mut page: Value = serde_json::from_str(&answer.text).expect("the text is JSON");
    let result = &page["results"][0];
    let items = result["items"].as_array().map_or(0, Vec::len);
    let is_cut_by_budget = items < 10 && result["more"].as_u64() > Some(0);
    assert!(is_cut_by_budget, "the budget must end the page: {page}");
    assert!(result.get("over_budget").is_none(), "{page}");
    remove_urls(&mut page);
    let bytes = page.to_string().len();
    assert!(
        bytes <= MAX_DEFAULT_FORM_BYTES,
        "search {request} answers {bytes} bytes once each url is taken out"
    );
}

/// The `url` of each item is added after the size limit, so it does not count.
fn remove_urls(value: &mut Value) {
    match value {
        Value::Object(map) => {
            map.remove("url");
            map.values_mut().for_each(remove_urls);
        }
        Value::Array(items) => items.iter_mut().for_each(remove_urls),
        _ => {}
    }
}
