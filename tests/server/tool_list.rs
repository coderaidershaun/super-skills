//! The answer of `tools/list`: the four tools with their annotations, its size, and a `search`
//! schema that declares every field a form takes and names the terms of the vocabulary.

use serde_json::{Value, json};

use crate::start_server;

const MAX_TOOL_LIST_BYTES: usize = 6_000;

async fn tool_list() -> Value {
    let server = start_server().await;
    let tools = server.list_tools().await.expect("tools/list");
    server.stop().await.expect("stop");
    tools
}

fn tool<'a>(tools: &'a Value, name: &str) -> &'a Value {
    let list = tools["tools"].as_array().expect("a list of tools");
    list.iter()
        .find(|tool| tool["name"] == name)
        .unwrap_or_else(|| panic!("no tool {name} in {tools}"))
}

fn keys(value: &Value) -> Vec<String> {
    value
        .as_object()
        .unwrap_or_else(|| panic!("not an object: {value}"))
        .keys()
        .cloned()
        .collect()
}

/// Every key of `value`, at any depth.
fn all_keys(value: &Value, found: &mut Vec<String>) {
    match value {
        Value::Object(map) => {
            for (key, inner) in map {
                found.push(key.clone());
                all_keys(inner, found);
            }
        }
        Value::Array(items) => items.iter().for_each(|item| all_keys(item, found)),
        _ => {}
    }
}

#[tokio::test]
async fn the_list_holds_exactly_the_four_tools_with_their_annotations() {
    let tools = tool_list().await;
    let names: Vec<&str> = tools["tools"]
        .as_array()
        .expect("a list of tools")
        .iter()
        .filter_map(|tool| tool["name"].as_str())
        .collect();
    assert_eq!(names, ["head", "search", "describe", "ingest"]);
    let reader = json!({ "readOnlyHint": true, "idempotentHint": true, "openWorldHint": false });
    for name in ["head", "search", "describe"] {
        assert_eq!(tool(&tools, name)["annotations"], reader, "{name}");
    }
    let writer = json!({
        "readOnlyHint": false,
        "destructiveHint": false,
        "idempotentHint": true,
        "openWorldHint": false,
    });
    assert_eq!(tool(&tools, "ingest")["annotations"], writer);
}

#[tokio::test]
async fn the_list_is_small_and_has_no_enum() {
    let tools = tool_list().await;
    let bytes = tools.to_string().len();
    assert!(bytes <= MAX_TOOL_LIST_BYTES, "tools/list is {bytes} bytes");
    let mut found = Vec::new();
    all_keys(&tools, &mut found);
    assert!(
        !found.iter().any(|key| key == "enum"),
        "a word that is no term must pass: {tools}"
    );
}

#[tokio::test]
async fn the_search_schema_declares_every_field_of_the_arguments_and_of_a_form() {
    let tools = tool_list().await;
    let schema = &tool(&tools, "search")["inputSchema"];
    let form = json!({ "id": "", "facts": {}, "activity": null, "touches": [], "must_have": [],
                       "artefacts": [], "needs": [], "evidence": [{ "term": "", "quote": "" }] });
    let request = json!({ "requests": [form], "limit": null, "cursor": null, "kinds": null,
                          "categories": null, "token_budget": null, "keep_hashes": false });

    assert_eq!(keys(&schema["properties"]), keys(&request));
    let form_schema = &schema["properties"]["requests"]["items"];
    assert_eq!(
        keys(&form_schema["properties"]),
        keys(&request["requests"][0])
    );
    let evidence_schema = &form_schema["properties"]["evidence"]["items"];
    assert_eq!(
        keys(&evidence_schema["properties"]),
        keys(&request["requests"][0]["evidence"][0])
    );
}

/// The vocabulary that `head` gives is the one the search reads, so each of its terms must
/// stand in the description of the field of a form or of the arguments that takes it.
#[tokio::test]
async fn the_search_schema_names_every_term_of_the_vocabulary() {
    let server = start_server().await;
    let tools = server.list_tools().await.expect("tools/list");
    let head = server
        .call("head", json!({ "include": ["vocabulary"] }))
        .await
        .expect("head");
    server.stop().await.expect("stop");
    let head: Value = serde_json::from_str(&head.text).expect("head answers JSON");
    let Value::Object(groups) = &head["terms"] else {
        panic!("head gives no vocabulary: {head}");
    };

    let schema = &tool(&tools, "search")["inputSchema"]["properties"];
    let form = &schema["requests"]["items"]["properties"];
    let mut checked = 0;
    for group in groups.values() {
        let Some(field) = group["request"].as_str() else {
            continue;
        };
        for term in group["terms"].as_array().expect("terms") {
            let name = term["term"].as_str().expect("a term name");
            if field == "facts" {
                let fact = &form["facts"]["properties"][name];
                assert!(fact.is_object(), "fact {name} is not declared");
                for value in term["allowed"].as_array().into_iter().flatten() {
                    if let Some(value) = value.as_str() {
                        assert!(described(fact).contains(value), "fact {name}: {value}");
                    }
                }
            } else {
                let property = if form[field].is_object() {
                    &form[field]
                } else {
                    &schema[field]
                };
                assert!(
                    described(property).contains(name),
                    "{field} does not name {name}: {property}"
                );
            }
            checked += 1;
        }
    }
    // Vocabulary version 3 holds 50 terms that a request takes.
    assert!(checked >= 50, "only {checked} terms were checked");
}

fn described(property: &Value) -> &str {
    property["description"].as_str().unwrap_or_default()
}
