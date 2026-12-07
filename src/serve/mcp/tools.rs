//! What the server shows a harness before any call: its instructions, and the four tools with
//! their descriptions, input schemas and annotations.

use std::borrow::Cow;

use rmcp::model::{Tool, ToolAnnotations, object};
use serde_json::{Map, Value, json};

use crate::serve::ingest::MAX_FILES;
use crate::vocabulary::embedded_term_groups;

pub(super) const INSTRUCTIONS: &str = "super-skills serves a library of skills: plain \
Markdown files of rules and methods for coding work. To give a task its skills: 1. Call `search` \
with one request form for each task; one call may hold the forms of many tasks. 2. Call \
`describe` with the names of the candidates you want to weigh. 3. Call `ingest` with `root`, the \
absolute path of the project, and the chosen skills: it copies their files to disk and answers \
`dir`. Then read the files under `dir`, or hand those paths to the agent that does the task. \
`head` gives the library version and, on request, the vocabulary of a form. A refused call \
answers `{\"code\", \"message\"}` and is marked as an error.";

/// The four tools, in the order a caller uses them after `head`.
pub(super) fn list() -> Vec<Tool> {
    let terms = Terms::embedded();
    vec![head(), search(&terms), describe(), ingest()]
}

fn reader() -> ToolAnnotations {
    ToolAnnotations::new()
        .read_only(true)
        .idempotent(true)
        .open_world(false)
}

fn tool(name: &'static str, description: impl Into<Cow<'static, str>>, schema: Value) -> Tool {
    Tool::new(name, description, object(schema))
}

fn head() -> Tool {
    let schema = json!({
        "type": "object",
        "properties": {
            "include": strings("Parts to add to the answer: vocabulary (every term a search form may use), names (each served skill), skipped (folders that hold no skill), tree (each category with its skills)."),
        },
    });
    tool(
        "head",
        "The library's name, version, skill count, vocabulary version and engine. `include` adds parts on request.",
        schema,
    )
    .with_annotations(reader())
}

fn search(terms: &Terms) -> Tool {
    let facts: Map<String, Value> = terms
        .facts
        .iter()
        .map(|fact| (fact.name.clone(), fact.schema()))
        .collect();
    let form = json!({
        "type": "object",
        "properties": {
            "id": { "type": "string", "description": "Your name for the task; its result carries it." },
            "facts": { "type": "object", "description": "Facts of the task.", "properties": facts },
            "activity": { "type": "string", "description": terms.describe("activity", "What the task does, one of:") },
            "touches": strings(&terms.describe("touches", "What the task touches, any of:")),
            "must_have": strings(&terms.describe("must_have", "Qualities the task must keep, any of:")),
            "artefacts": strings(&terms.describe("artefacts", "What the task makes, any of:")),
            "needs": strings("At most 3 short needs in the task's own words, found by keyword."),
            "evidence": {
                "type": "array",
                "description": "Quotes from the task that justify a term of the form.",
                "items": {
                    "type": "object",
                    "properties": { "term": { "type": "string" }, "quote": { "type": "string" } },
                    "required": ["term", "quote"],
                },
            },
        },
        "required": ["id"],
    });
    let schema = json!({
        "type": "object",
        "properties": {
            "requests": { "type": "array", "description": "One form for each task.", "items": form },
            "limit": { "type": "integer", "description": "Items in each result; default 10." },
            "cursor": { "type": "string", "description": "The cursor of an earlier result, to continue it; `requests` then holds only that form, as sent." },
            "kinds": strings(&terms.describe("kinds", "Keep only these kinds:")),
            "categories": strings(&terms.describe("categories", "Keep only these categories:")),
            "token_budget": { "type": "integer", "description": "Most tokens one result may cost; default 200 for each item of `limit`." },
            "keep_hashes": { "type": "boolean", "description": "Keep the sha256 of every item and file, whatever the size." },
        },
        "required": ["requests"],
    });
    tool(
        "search",
        "Find the skills for one or more tasks: one ranked result of skill cards for each form. Tiers A and B match what a skill claims; a tier C item is a keyword match to confirm with its question. A word that is no term still passes and is found by keyword. Next: `describe` the candidates, then `ingest` the chosen ones.",
        schema,
    )
    .with_annotations(reader())
}

fn describe() -> Tool {
    let schema = json!({
        "type": "object",
        "properties": {
            "skills": strings("The names of 1 or more skills, as `search` answers them."),
        },
        "required": ["skills"],
    });
    tool(
        "describe",
        "The detail of each named skill, in the order asked, and none of its text: what it is for, its claims, scope and relations, and each file with its path, role, language, when to read it, words and sha256.",
        schema,
    )
    .with_annotations(reader())
}

fn ingest() -> Tool {
    let item = json!({
        "type": "object",
        "properties": {
            "skill": { "type": "string" },
            "file": { "type": "string", "description": "A path of the skill, as `describe` lists it; left out, every file of the skill." },
        },
        "required": ["skill"],
    });
    let schema = json!({
        "type": "object",
        "properties": {
            "root": { "type": "string", "description": "The absolute path of the project or worktree; the store is under it." },
            "items": { "type": "array", "description": "The skills and files to copy.", "items": item },
            "version": { "type": "string", "description": "The library version you searched; another version refuses with `changed`." },
        },
        "required": ["root", "items"],
    });
    let annotations = ToolAnnotations::new()
        .read_only(false)
        .destructive(false)
        .idempotent(true)
        .open_world(false);
    tool(
        "ingest",
        format!("Copy the files of the chosen skills into the store under `root`, and answer `version`, `dir` and the sha256 of each file. At most {MAX_FILES} files in one call. A path of the store always holds the same bytes. Read the files under `dir`."),
        schema,
    )
    .with_annotations(annotations)
}

/// A list of strings. The terms go in its description and never in an `enum`: a word that is no
/// term must still reach the search.
fn strings(description: &str) -> Value {
    json!({ "type": "array", "items": { "type": "string" }, "description": description })
}

/// The terms of the embedded vocabulary, each list under the field of a form that takes it.
struct Terms {
    by_field: Map<String, Value>,
    facts: Vec<FactTerm>,
}

/// One fact of a form: its name, the type of its value and, for a closed fact, its values.
struct FactTerm {
    name: String,
    kind: String,
    about: String,
    allowed: Vec<String>,
}

impl Terms {
    fn embedded() -> Terms {
        let mut by_field = Map::new();
        let mut facts = Vec::new();
        for group in embedded_term_groups().into_values() {
            let Some(field) = group["request"].as_str() else {
                continue;
            };
            let terms = group["terms"].as_array().cloned().unwrap_or_default();
            if field == "facts" {
                facts = terms.iter().map(FactTerm::of).collect();
            }
            by_field.insert(field.to_owned(), Value::Array(terms));
        }
        Terms { by_field, facts }
    }

    /// `lead` and then every term of the form field `field`.
    fn describe(&self, field: &str, lead: &str) -> String {
        let terms = self.by_field.get(field).and_then(Value::as_array);
        let names: Vec<&str> = terms
            .into_iter()
            .flatten()
            .filter_map(|term| term["term"].as_str())
            .collect();
        format!("{lead} {}.", names.join(", "))
    }
}

impl FactTerm {
    fn of(term: &Value) -> FactTerm {
        let text = |key: &str| term[key].as_str().unwrap_or_default().to_owned();
        let allowed = term["allowed"].as_array().into_iter().flatten();
        FactTerm {
            name: text("term"),
            kind: text("type"),
            about: text("about"),
            allowed: allowed
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect(),
        }
    }

    fn schema(&self) -> Value {
        let description = if self.allowed.is_empty() {
            self.about.clone()
        } else {
            format!("{} Values: {}.", self.about, self.allowed.join(", "))
        };
        match self.kind.as_str() {
            "list" => strings(&description),
            "boolean" => json!({ "type": "boolean", "description": description }),
            _ => json!({ "type": "string", "description": description }),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;
    use crate::search::SearchRequest;
    use crate::serve::{ServeOptions, Served, ToolError, tool};

    fn sorted_keys(value: &Value) -> Vec<&str> {
        let object = value.as_object().expect("an object");
        let mut keys: Vec<&str> = object.keys().map(String::as_str).collect();
        keys.sort_unstable();
        keys
    }

    /// The struct that reads the arguments is the one source of their keys: a field added to it
    /// fails here until the schema declares it.
    #[test]
    fn the_search_schema_declares_every_field_of_the_request_of_a_form_and_of_evidence() {
        let form = json!({ "id": "", "facts": {}, "activity": null, "touches": [], "must_have": [],
                           "artefacts": [], "needs": [], "evidence": [{ "term": "", "quote": "" }] });
        let request = json!({ "requests": [form], "limit": null, "cursor": null, "kinds": null,
                              "categories": null, "token_budget": null, "keep_hashes": false });
        let read: SearchRequest =
            serde_json::from_value(request.clone()).expect("every key is a field");
        let written = serde_json::to_value(read).expect("a request is JSON");
        assert_eq!(
            written, request,
            "a field of the request is missing from this test"
        );

        let schema = Value::Object((*search(&Terms::embedded()).input_schema).clone());

        let arguments = &schema["properties"];
        let form_schema = &arguments["requests"]["items"]["properties"];
        let evidence_schema = &form_schema["evidence"]["items"]["properties"];
        assert_eq!(sorted_keys(arguments), sorted_keys(&written));
        assert_eq!(
            sorted_keys(form_schema),
            sorted_keys(&written["requests"][0])
        );
        assert_eq!(
            sorted_keys(evidence_schema),
            sorted_keys(&written["requests"][0]["evidence"][0])
        );
    }

    /// The description of the property at `path` of the input schema of `search`.
    fn search_property(path: &[&str]) -> String {
        let search = list()
            .into_iter()
            .find(|tool| tool.name == "search")
            .expect("the server lists `search`");
        let mut property = &Value::Object((*search.input_schema).clone());
        for name in path {
            property = &property["properties"][name];
            if property["type"] == "array" && property["items"]["type"] == "object" {
                property = &property["items"];
            }
        }
        property["description"]
            .as_str()
            .expect("the property has a description")
            .to_owned()
    }

    /// The whole number that comes right after `before` in `text`.
    fn number_after(text: &str, before: &str) -> usize {
        let (_, rest) = text
            .split_once(before)
            .unwrap_or_else(|| panic!("{text:?} holds no {before:?}"));
        let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
        digits
            .parse()
            .unwrap_or_else(|_| panic!("{text:?} holds no number after {before:?}"))
    }

    fn run_search(served: &Served, arguments: &Value) -> Result<Value, ToolError> {
        tool(served, "search", arguments)
    }

    /// The text of `tools/list` is frozen, and the defaults it names live in the search, which the
    /// server cannot read; so the search must answer as the text says.
    #[test]
    fn the_search_schema_names_the_limit_budget_and_needs_that_the_search_holds() {
        let limit = number_after(&search_property(&["limit"]), "default ");
        let tokens_per_item = number_after(&search_property(&["token_budget"]), "default ");
        let needs = number_after(&search_property(&["requests", "needs"]), "At most ");
        let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/skills-search");
        let options = ServeOptions {
            libraries: vec![fixture],
            only_given_libraries: true,
            store: None,
        };
        let served = Served::open(&options).expect("the fixture opens");

        let form = json!({
            "id": "t",
            "needs": ["test", "code", "design"],
            "touches": ["errors", "diagrams", "release", "latency", "validation", "debugging"],
        });
        let with = |key: &str, value: usize| json!({ "requests": [form], key: value });
        let default = run_search(&served, &json!({ "requests": [form] }));
        assert_ne!(
            default,
            run_search(&served, &with("limit", limit + 1)),
            "the form must find more than {limit} skills, or the limit is not shown"
        );
        assert_ne!(
            default,
            run_search(&served, &with("token_budget", 2 * tokens_per_item * limit)),
            "the default budget must cut the page of the form, or the budget is not shown"
        );
        assert_eq!(default, run_search(&served, &with("limit", limit)));
        for items in 1..=limit {
            let budget = tokens_per_item * items;
            let with_budget = json!({ "requests": [form], "limit": items, "token_budget": budget });
            assert_eq!(
                run_search(&served, &with("limit", items)),
                run_search(&served, &with_budget),
                "a page of {items} items has a default budget of {budget} tokens"
            );
        }

        let with_needs =
            |count: usize| json!({ "requests": [{ "id": "n", "needs": vec!["word"; count] }] });
        assert!(run_search(&served, &with_needs(needs)).is_ok());
        let refusal = run_search(&served, &with_needs(needs + 1)).expect_err("one need too many");
        assert_eq!(refusal.code, "bad_arguments");
    }
}
