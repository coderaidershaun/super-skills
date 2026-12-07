//! The life of a server process: the `initialize` answer, what the server offers, answers in the
//! order of the requests, and exit 0 when its stdin closes, before or after the handshake.

use std::io::Write;
use std::process::{Command, Stdio};

use serde_json::{Value, json};

use crate::{BINARY, door_arguments, start_server};

#[tokio::test]
async fn the_server_offers_tools_and_nothing_else() {
    let server = start_server().await;
    let capabilities = server.initialize_result()["capabilities"].clone();
    let Value::Object(capabilities) = capabilities else {
        panic!("capabilities must be an object: {capabilities}");
    };
    let offered: Vec<&str> = capabilities.keys().map(String::as_str).collect();
    assert_eq!(
        offered,
        ["tools"],
        "no prompts, no resources, no extension: {capabilities:?}"
    );
    server.stop().await.expect("stop");
}

#[tokio::test]
async fn the_server_names_itself_and_gives_short_instructions() {
    let server = start_server().await;
    let result = server.initialize_result();
    assert_eq!(
        result["serverInfo"]["name"],
        json!("super-skills"),
        "{result}"
    );
    assert_eq!(
        result["serverInfo"]["version"],
        json!(env!("CARGO_PKG_VERSION")),
        "{result}"
    );
    let instructions = result["instructions"]
        .as_str()
        .expect("the server gives instructions");
    let length = instructions.chars().count();
    assert!(
        (1..2_000).contains(&length),
        "{length} characters: {instructions}"
    );
    server.stop().await.expect("stop");
}

#[tokio::test]
async fn a_child_whose_stdin_closes_after_the_handshake_exits_0() {
    let server = start_server().await;
    let status = server.stop().await.expect("stop");
    assert_eq!(status.code(), Some(0), "{status}");
}

/// No MCP message is sent here, so the client has nothing to do: the child is started directly.
#[test]
fn a_child_whose_stdin_closes_before_any_message_exits_0() {
    let status = Command::new(BINARY)
        .args(door_arguments(&["mcp"]))
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .status()
        .expect("run super-skills mcp");
    assert_eq!(status.code(), Some(0), "{status}");
}

/// The client matches answers to requests by id, so the order on the wire is read from raw lines:
/// slow `search` calls and fast `head` calls, all written before the first answer is read.
#[test]
fn answers_leave_in_the_order_the_requests_came() {
    let mut lines = vec![
        json!({ "jsonrpc": "2.0", "id": 0, "method": "initialize", "params": {
            "protocolVersion": "2025-11-25", "capabilities": {},
            "clientInfo": { "name": "order-test", "version": "0" } } }),
        json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }),
    ];
    let search = json!({ "requests": [{ "id": "t", "facts": { "writes_code": true }, "needs": ["errors"] }] });
    for id in 1..=20 {
        let (name, arguments) = if id % 2 == 1 {
            ("search", search.clone())
        } else {
            ("head", json!({}))
        };
        lines.push(json!({ "jsonrpc": "2.0", "id": id, "method": "tools/call",
            "params": { "name": name, "arguments": arguments } }));
    }
    let input: String = lines.iter().map(|line| format!("{line}\n")).collect();

    let mut child = Command::new(BINARY)
        .args(door_arguments(&["mcp"]))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("start super-skills mcp");
    let mut stdin = child.stdin.take().expect("stdin was set to piped");
    stdin
        .write_all(input.as_bytes())
        .expect("write the requests");
    drop(stdin);
    let output = child.wait_with_output().expect("run super-skills mcp");

    assert_eq!(output.status.code(), Some(0), "{}", output.status);
    let stdout = String::from_utf8(output.stdout).expect("UTF-8");
    let ids: Vec<Value> = stdout
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).expect("a JSON line")["id"].clone())
        .collect();
    let expected: Vec<Value> = (0..=20).map(|id| json!(id)).collect();
    assert_eq!(ids, expected);
}
