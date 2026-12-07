//! The answer of a search is stable: the same arguments give the same bytes, and a skill that a
//! keyword match pulls in never reorders the skills that rules and claims found.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde_json::{Value, json};

fn main_library() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/skills-search")
}

/// The bytes that `super-skills call search` writes over `libraries` alone for `arguments`.
fn cli_bytes(libraries: &[PathBuf], arguments: &Value) -> Vec<u8> {
    let mut command = Command::new(env!("CARGO_BIN_EXE_super-skills"));
    command.args(["call", "search", "--only"]);
    for library in libraries {
        command.arg("--library").arg(library);
    }
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("start super-skills call search");
    let mut stdin = child.stdin.take().expect("stdin");
    stdin
        .write_all(arguments.to_string().as_bytes())
        .expect("write the arguments");
    drop(stdin);
    let output = child
        .wait_with_output()
        .expect("run super-skills call search");
    assert!(output.status.success());
    output.stdout
}

/// The JSON of the answer that `super-skills call search` gives over `libraries` alone.
fn answer_of(libraries: &[PathBuf], arguments: &Value) -> Value {
    serde_json::from_slice(&cli_bytes(libraries, arguments)).expect("the answer is JSON")
}

fn rust_loop() -> Value {
    json!({ "id": "T1",
            "facts": { "writes_code": true, "languages": ["rust"], "latency_scale": "ns_us" },
            "activity": "build", "touches": ["threads"], "must_have": ["latency"] })
}

fn go_service() -> Value {
    json!({ "id": "T2",
            "facts": { "writes_code": true, "languages": ["go"], "latency_scale": "ms" },
            "must_have": ["latency"] })
}

#[test]
fn same_arguments_give_a_byte_identical_answer() {
    let arguments = json!({ "requests": [rust_loop(), go_service()] });

    let main = main_library();
    let libraries = [main.clone(), main.join("unrelated")];
    let runs: Vec<Vec<u8>> = (0..3).map(|_| cli_bytes(&libraries, &arguments)).collect();

    assert!(!runs[0].is_empty());
    assert!(runs[0] == runs[1] && runs[1] == runs[2], "the runs differ");
}

fn declared_items(answer: &Value) -> Vec<Value> {
    let items = answer["results"][0]["items"].as_array().expect("items");
    let declared = items.iter().filter(|item| item["tier"] != "C");
    declared
        .map(|item| json!([item["skill"], item["tier"], item["slot"], item["why"]]))
        .collect()
}

/// Write one skill whose header holds `name`, `description` and the
/// `metadata` lines given, each indented by two spaces under `metadata:`.
fn write_skill(library: &Path, name: &str, description: &str, metadata: &[&str]) {
    let folder = library.join(name);
    std::fs::create_dir_all(&folder).expect("make the skill folder");
    let mut header = format!("---\nname: {name}\ndescription: {description}\n");
    header.push_str(&format!("when_to_use: {description}\n"));
    if !metadata.is_empty() {
        header.push_str("metadata:\n");
        for line in metadata {
            header.push_str(&format!("  {line}\n"));
        }
    }
    header.push_str("---\n# Body\n\nText.\n");
    std::fs::write(folder.join("SKILL.md"), header).expect("write SKILL.md");
}

fn claiming(kind: &str, claims: &str, requires: &str) -> Vec<String> {
    let mut lines = vec![format!("kind: {kind}"), "category: design".to_owned()];
    lines.push(format!("claims: {claims}"));
    if !requires.is_empty() {
        lines.push(format!("requires: [{requires}]"));
    }
    lines
}

fn write_claiming(library: &Path, name: &str, kind: &str, claims: &str, requires: &str) {
    let lines = claiming(kind, claims, requires);
    let lines: Vec<&str> = lines.iter().map(String::as_str).collect();
    write_skill(library, name, &format!("The {name} skill."), &lines);
}

#[test]
fn a_skill_required_by_a_declared_and_a_keyword_skill_keeps_the_declared_order() {
    let temp = tempfile::tempdir().expect("temp folder");
    let library = temp.path().join("lib5");
    let sketch = claiming("method", "{}", "fx-r");
    let mut sketch: Vec<&str> = sketch.iter().map(String::as_str).collect();
    sketch.push("intents: [sketch a module design before code, name the pattern of a design]");
    let description = "Design sketch before code, with boxes, arrows and one named pattern.";
    write_skill(&library, "fx-design-sketch", description, &sketch);
    write_claiming(
        &library,
        "fx-diagrams",
        "tool",
        "{ artefact: [diagram] }",
        "",
    );
    write_claiming(
        &library,
        "fx-e-diagrams",
        "tool",
        "{ artefact: [diagram] }",
        "fx-r",
    );
    write_claiming(&library, "fx-a-plan", "rule", "{ artefact: [plan] }", "");
    write_claiming(&library, "fx-b-plan", "rule", "{ artefact: [plan] }", "");
    write_claiming(&library, "fx-r", "rule", "{}", "");
    let unrelated = temp.path().join("zzlib");
    for name in [
        "sketch-module-design",
        "module-design-code",
        "design-sketch-before",
    ] {
        write_skill(&unrelated, name, "Sketch a module design before code.", &[]);
    }
    let form = json!({ "id": "P", "artefacts": ["diagram", "plan"],
                       "needs": ["sketch a module design before code"] });
    let arguments = json!({ "requests": [form], "limit": 20 });

    let alone = answer_of(std::slice::from_ref(&library), &arguments)["results"][0].clone();
    let with_unrelated = answer_of(&[library, unrelated], &arguments)["results"][0].clone();

    let first_keyword_item = |result: &Value| {
        let items = result["items"].as_array().expect("items").iter();
        let mut keyword_items = items.filter(|item| item["tier"] == "C");
        keyword_items.next().map(|item| item["skill"].clone())
    };
    assert_eq!(first_keyword_item(&alone), Some(json!("fx-design-sketch")));
    assert_eq!(
        first_keyword_item(&with_unrelated),
        Some(json!("design-sketch-before"))
    );
    let declared = |result: &Value| -> Vec<Value> {
        let wrapped = json!({ "results": [result] });
        let items = declared_items(&wrapped);
        items.iter().map(|item| item[0].clone()).collect()
    };
    let expected = [
        "fx-diagrams",
        "fx-a-plan",
        "fx-e-diagrams",
        "fx-r",
        "fx-b-plan",
    ];
    assert_eq!(declared(&alone), expected);
    assert_eq!(declared(&with_unrelated), expected);
}
