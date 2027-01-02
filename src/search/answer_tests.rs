//! Provides tests of the answer of a search on hand-built indexes and on the fixture library, to support the order of trust
//! so that keyword results never reorder what rules and claims found and a page keeps to its token budget.

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use super::answer::search;
use super::index::{
    FileEntry, FileRole, Index, IndexVersion, Kind, OpenWhen, SkillEntry, SkillMetadata,
};
use super::keyword::KeywordTable;
use super::page::estimated_tokens;
use super::request::{FormTerms, RequestForm, SearchRequest};

/// The fixture library `skills-search`.
fn fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/skills-search")
}

fn request(arguments: Value) -> SearchRequest {
    serde_json::from_value(arguments).expect("valid search arguments")
}

/// The JSON of the answer that the search gives for `arguments`.
fn answer_of(index: &Index, arguments: Value) -> Value {
    let version = IndexVersion::of(index, None);
    let answer = search(index, &version, &request(arguments)).expect("the search passes");
    serde_json::to_value(answer).expect("JSON")
}

fn skills(result: &Value) -> Vec<String> {
    let items = result["items"].as_array().expect("items");
    items
        .iter()
        .map(|item| item["skill"].as_str().expect("skill").to_owned())
        .collect()
}

fn ten_item_form() -> Value {
    json!({ "id": "ALL",
            "facts": { "writes_code": true, "languages": ["rust", "ts"],
                       "repo_dependencies": ["proptest"], "latency_scale": "ns_us" },
            "activity": "build", "touches": ["threads"], "must_have": ["latency"],
            "artefacts": ["diagram", "plan"],
            "needs": ["write release notes for a new version",
                      "sketch a module design before code"] })
}

fn fixing_skill(name: &str, intents: &[&str]) -> SkillEntry {
    let mut metadata = SkillMetadata::new(Kind::Method, "testing");
    metadata.claims.activity = vec!["fix".to_owned()];
    metadata.intents = intents.iter().map(|intent| (*intent).to_owned()).collect();
    let mut entry = SkillEntry::new(name, "main");
    entry.card = format!("{name} finds and fixes faults.");
    entry.metadata = Some(metadata);
    entry
}

fn declared_items(answer: &Value) -> Vec<Value> {
    let items = answer["results"][0]["items"].as_array().expect("items");
    let declared = items.iter().filter(|item| item["tier"] != "C");
    declared
        .map(|item| json!([item["skill"], item["tier"], item["slot"], item["why"]]))
        .collect()
}

#[test]
fn keyword_results_never_reorder_tier_a_or_b_items() {
    let arguments = json!({ "requests": [{ "id": "K", "activity": "fix", "needs": ["zebra"] }] });
    let small = Index {
        skills: vec![
            fixing_skill("x-first", &["fix a failing test"]),
            fixing_skill(
                "y-second",
                &[
                    "fix the faults that a long test run finds in the code of a service",
                    "fix the faults of a parser, a queue, a cache or a pool of threads",
                    "fix the faults of a build that breaks on one machine and not on another",
                    "fix a fault named after the zebra crossing of two old roads",
                ],
            ),
        ],
    };
    let mut large = small.clone();
    for name in ["zebra-one", "zebra-two", "zebra-three"] {
        let mut entry = SkillEntry::new(name, "main");
        entry.card = "zebra".to_owned();
        entry.when_to_use = "zebra".to_owned();
        large.skills.push(entry);
    }
    let form: RequestForm = serde_json::from_value(arguments["requests"][0].clone()).expect("form");
    let terms = FormTerms::read(&form);
    let keyword_names = |index: &Index| -> Vec<String> {
        let found = KeywordTable::new(index).lookup_c(&terms).expect("lookup C");
        let skills = found.candidates.iter();
        skills
            .map(|candidate| index.skills[candidate.skill].name.clone())
            .collect()
    };

    let before = answer_of(&small, arguments.clone());
    let after = answer_of(&large, arguments);

    assert!(keyword_names(&small).contains(&"y-second".to_owned()));
    assert!(!keyword_names(&large).contains(&"y-second".to_owned()));
    let expected = [
        json!(["x-first", "B", "method", "declared: activity fix"]),
        json!(["y-second", "B", "method", "declared: activity fix"]),
    ];
    assert_eq!(declared_items(&before), expected);
    assert_eq!(declared_items(&after), expected);
}

fn artefact_skill(name: &str, artefact: &str) -> SkillEntry {
    let mut metadata = SkillMetadata::new(Kind::Tool, "diagrams");
    metadata.claims.artefact = vec![artefact.to_owned()];
    let mut entry = SkillEntry::new(name, "main");
    entry.card = format!("{name} draws one {artefact}.");
    entry.metadata = Some(metadata);
    entry
}

#[test]
fn a_skill_that_lookup_c_finds_never_pulls_a_declared_skill_forward() {
    let arguments = json!({ "requests": [{ "id": "R", "artefacts": ["diagram", "plan"],
                                          "needs": ["zebra"] }], "limit": 20 });
    let mut sketch = fixing_skill(
        "c-sketch",
        &[
            "fix the faults that a long test run finds in the code of a service",
            "fix the faults of a parser, a queue, a cache or a pool of threads",
            "fix the faults of a build that breaks on one machine and not on another",
            "fix a fault named after the zebra crossing of two old roads",
        ],
    );
    if let Some(metadata) = sketch.metadata.as_mut() {
        metadata.claims.activity.clear();
        metadata.requires = vec!["p-two".to_owned()];
    }
    let small = Index {
        skills: vec![
            sketch,
            artefact_skill("d-one", "diagram"),
            artefact_skill("d-two", "diagram"),
            artefact_skill("p-one", "plan"),
            artefact_skill("p-two", "plan"),
        ],
    };
    let mut large = small.clone();
    for name in ["zebra-one", "zebra-two", "zebra-three"] {
        let mut entry = SkillEntry::new(name, "other");
        entry.library_priority = 1;
        entry.card = "zebra".to_owned();
        entry.when_to_use = "zebra".to_owned();
        large.skills.push(entry);
    }
    let form: RequestForm = serde_json::from_value(arguments["requests"][0].clone()).expect("form");
    let terms = FormTerms::read(&form);
    let finds_sketch = |index: &Index| {
        let found = KeywordTable::new(index).lookup_c(&terms).expect("lookup C");
        let mut skills = found.candidates.iter();
        skills.any(|candidate| index.skills[candidate.skill].name == "c-sketch")
    };

    let before = answer_of(&small, arguments.clone());
    let after = answer_of(&large, arguments);

    assert!(finds_sketch(&small));
    assert!(!finds_sketch(&large));
    let names = |answer: &Value| -> Vec<Value> {
        declared_items(answer)
            .iter()
            .map(|item| item[0].clone())
            .collect()
    };
    assert_eq!(names(&before), ["d-one", "p-one", "d-two", "p-two"]);
    assert_eq!(names(&after), ["d-one", "p-one", "d-two", "p-two"]);
}

/// A budget that the full page of ten items is over, so the page must be shortened to fit.
const BUDGET_OF_TEN: usize = 1650;
/// The fields that the size limit may leave out. `files` and `open_when` are
/// never among them.
const OPTIONAL_FIELDS: [&str; 3] = ["placement", "sha256", "words"];

/// The files and open-when items of each item, by skill.
fn pointers(result: &Value) -> Vec<Value> {
    let items = result["items"].as_array().expect("items");
    let pointers = items.iter().map(|item| {
        let files = item["files"].as_array().into_iter().flatten();
        let paths: Vec<&Value> = files.map(|file| &file["path"]).collect();
        json!([item["skill"], paths, item["open_when"]])
    });
    pointers.collect()
}

#[test]
fn ten_items_fit_the_token_budget() {
    let index = Index::from_folders(&[fixture()]).expect("load the fixture");
    let full = answer_of(
        &index,
        json!({ "requests": [ten_item_form()], "limit": 10, "token_budget": 100_000 }),
    );

    let answer = answer_of(
        &index,
        json!({ "requests": [ten_item_form()], "limit": 10, "token_budget": BUDGET_OF_TEN }),
    );

    let result = &answer["results"][0];
    let by_tier = |tier: &str| -> Vec<String> {
        let items = result["items"].as_array().expect("items");
        let in_tier = items.iter().filter(|item| item["tier"] == tier);
        in_tier
            .map(|item| item["skill"].as_str().expect("skill").to_owned())
            .collect()
    };
    assert_eq!(
        by_tier("A"),
        [
            "fx-coding-rules",
            "fx-gap-ts",
            "fx-proptest",
            "fx-ts-errors"
        ]
    );
    assert_eq!(
        by_tier("B"),
        [
            "fx-latency",
            "fx-diagrams",
            "fx-validation-plan",
            "fx-test-first"
        ]
    );
    assert_eq!(by_tier("C"), ["fx-release-notes", "fx-design-sketch"]);
    assert_eq!(result["more"], 0);
    assert_eq!(result["cursor"], Value::Null);
    assert!(result.get("over_budget").is_none());
    let tokens = estimated_tokens(&result.to_string());
    assert!(tokens <= BUDGET_OF_TEN, "{tokens} tokens");
    let full_tokens = estimated_tokens(&full["results"][0].to_string());
    assert!(
        full_tokens > BUDGET_OF_TEN,
        "the full page fits: {full_tokens}"
    );
    assert_eq!(pointers(result), pointers(&full["results"][0]));
    let held = pointers(result);
    let with_files = held.iter().filter(|item| item[1] != json!([]));
    assert_eq!(
        with_files.count(),
        2,
        "fx-coding-rules and fx-latency have files"
    );
    for item in result["items"].as_array().expect("items") {
        for required in ["skill", "library", "slot", "tier", "why", "card"] {
            assert!(item[required].is_string(), "{required} missing in {item}");
        }
    }
}

fn building_skill(number: usize) -> SkillEntry {
    let name = format!("skill-{number:02}");
    let mut metadata = SkillMetadata::new(Kind::Method, "testing");
    metadata.claims.activity = vec!["build".to_owned()];
    metadata.not_when = Some("Work that writes no code at all.".to_owned());
    metadata.open_when = vec![OpenWhen {
        skill: Some("skill-01".to_owned()),
        file: None,
        when: "the first test of a change".to_owned(),
    }];
    let mut entry = SkillEntry::new(&name, "main");
    let words: Vec<String> = (1..=30).map(|word| format!("word{word}")).collect();
    entry.card = words.join(" ");
    entry.sha256 = format!("{:064x}", number);
    entry.words = 300;
    entry.files = vec![FileEntry {
        path: "topic.md".to_owned(),
        sha256: format!("{:064x}", number + 100),
        role: Some(FileRole::Topic),
        when: Some("a topic case".to_owned()),
        ..FileEntry::default()
    }];
    entry.metadata = Some(metadata);
    entry
}

#[test]
fn a_page_over_budget_carries_its_last_items_over() {
    let index = Index {
        skills: (1..=12).map(building_skill).collect(),
    };
    let form = json!({ "id": "B", "activity": "build" });

    let first = answer_of(
        &index,
        json!({ "requests": [form], "limit": 12, "token_budget": 1000 }),
    );

    let page = &first["results"][0];
    let held = skills(page);
    let moved = 12 - held.len();
    assert!(held.len() < 12, "the page kept all 12 items");
    assert_eq!(page["more"], moved);
    let cursor = page["cursor"].as_str().expect("a cursor");
    let offset: usize = cursor
        .split('.')
        .nth(1)
        .expect("offset")
        .parse()
        .expect("number");
    assert_eq!(offset, held.len());
    assert!(estimated_tokens(&page.to_string()) <= 1000);
    for item in page["items"].as_array().expect("items") {
        for optional in OPTIONAL_FIELDS {
            assert!(item[optional].is_null(), "{optional} left in {item}");
        }
        assert_eq!(item["open_when"][0]["skill"], "skill-01");
        assert_eq!(item["open_when"][1]["file"], "topic.md");
    }

    let next = answer_of(
        &index,
        json!({ "requests": [form], "limit": 12, "token_budget": 1000, "cursor": cursor }),
    );

    let first_moved = format!("skill-{:02}", held.len() + 1);
    assert_eq!(skills(&next["results"][0])[0], first_moved);
}
