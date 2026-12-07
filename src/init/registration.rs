//! Provides the merge of the server's entry into a harness's project file to support `init`
//! so that every other server, key and TOML comment in that file stays as it was.

use serde_json::{Map, Value, json};
use toml_edit::{Array, DocumentMut, Item, Table, TomlError};

const SERVER_NAME: &str = "super-skills";
const COMMAND: &str = "super-skills";

/// The form of the registration file that each harness reads.
#[derive(Debug, Clone, Copy)]
pub(super) enum Form {
    /// `.mcp.json` of Claude Code: `type`, `command`, `args` and an empty `env`, as `claude mcp add` writes it.
    ClaudeJson,
    /// `.agents/mcp_config.json` of Antigravity: `command` and `args`, the keys its MCP page documents.
    AgyJson,
    /// `.cursor/mcp.json` of Cursor: `type`, `command` and `args`; its MCP page marks `type` as required.
    CursorJson,
    /// `.codex/config.toml` of Codex: the table `[mcp_servers.super-skills]`, as `codex mcp add` writes it.
    CodexToml,
}

/// Why the text of a registration file cannot be merged.
#[derive(Debug, thiserror::Error)]
pub(super) enum ParseError {
    #[error("{0}")]
    Json(#[from] serde_json::Error),
    #[error("{}", .0.message().trim())]
    Toml(#[from] TomlError),
    #[error("the root is not an object")]
    JsonRootNotObject,
    #[error("`mcpServers` is not an object")]
    JsonServersNotObject,
    #[error("`mcp_servers` is not a table")]
    TomlServersNotTable,
}

/// Returns the new text of the file, or `None` when `existing` already holds exactly the wanted entry.
/// A missing file is `None` for `existing`. The `super-skills` entry is replaced whole.
pub(super) fn merge(
    form: Form,
    existing: Option<&str>,
    store: &str,
) -> Result<Option<String>, ParseError> {
    let args = ["mcp", "--store", store];
    match form {
        Form::ClaudeJson => merge_json(
            existing,
            json!({ "type": "stdio", "command": COMMAND, "args": args, "env": {} }),
        ),
        Form::AgyJson => merge_json(existing, json!({ "command": COMMAND, "args": args })),
        Form::CursorJson => merge_json(
            existing,
            json!({ "type": "stdio", "command": COMMAND, "args": args }),
        ),
        Form::CodexToml => merge_toml(existing, &args),
    }
}

fn merge_json(existing: Option<&str>, entry: Value) -> Result<Option<String>, ParseError> {
    // Antigravity itself leaves a 0-byte `mcp_config.json`, so a blank file counts as an empty object.
    let mut root = match existing {
        Some(text) if !text.trim().is_empty() => serde_json::from_str(text)?,
        _ => Value::Object(Map::new()),
    };
    let servers = root
        .as_object_mut()
        .ok_or(ParseError::JsonRootNotObject)?
        .entry("mcpServers")
        .or_insert_with(|| Value::Object(Map::new()))
        .as_object_mut()
        .ok_or(ParseError::JsonServersNotObject)?;
    if servers.get(SERVER_NAME) == Some(&entry) {
        return Ok(None);
    }
    servers.insert(SERVER_NAME.to_owned(), entry);
    let mut text = serde_json::to_string_pretty(&root)
        .expect("a JSON value whose keys are all strings always serializes");
    text.push('\n');
    Ok(Some(text))
}

fn merge_toml(existing: Option<&str>, args: &[&str]) -> Result<Option<String>, ParseError> {
    let mut document: DocumentMut = existing.unwrap_or_default().parse()?;
    let servers = document
        .entry("mcp_servers")
        .or_insert_with(|| {
            let mut table = Table::new();
            table.set_implicit(true);
            Item::Table(table)
        })
        .as_table_like_mut()
        .ok_or(ParseError::TomlServersNotTable)?;
    if servers
        .get(SERVER_NAME)
        .is_some_and(|item| is_wanted_toml_entry(item, args))
    {
        return Ok(None);
    }
    let mut entry = Table::new();
    entry.insert("command", toml_edit::value(COMMAND));
    entry.insert(
        "args",
        toml_edit::value(args.iter().copied().collect::<Array>()),
    );
    servers.insert(SERVER_NAME, Item::Table(entry));
    Ok(Some(document.to_string()))
}

fn is_wanted_toml_entry(item: &Item, args: &[&str]) -> bool {
    let Some(entry) = item.as_table_like() else {
        return false;
    };
    let command = entry.get("command").and_then(Item::as_str);
    let entry_args: Option<Vec<&str>> = entry
        .get("args")
        .and_then(Item::as_array)
        .and_then(|array| array.iter().map(|value| value.as_str()).collect());
    entry.len() == 2 && command == Some(COMMAND) && entry_args.as_deref() == Some(args)
}
