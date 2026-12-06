//! The steps that `init` prints and never runs: the trust or permission step of each harness,
//! and the harness's own command for a user-scope registration.

use std::path::Path;

use toml_edit::{DocumentMut, Item, Table};

use crate::Harness;

/// The lines to print, each without its newline; `project` is the absolute path of the project.
pub(super) fn lines(harness: Harness, project: &Path, store: &str) -> Vec<String> {
    let mut lines = vec!["Steps that init does not take:".to_owned()];
    match harness {
        Harness::Claude => lines.push(
            "  Claude Code asks you to approve the project server super-skills at the next \
             interactive start of `claude` in this folder."
                .to_owned(),
        ),
        Harness::Codex => {
            lines.push(
                "  Codex loads .codex/config.toml only in a trusted project. Trust this one: \
                 start `codex` here and accept the trust prompt, or add these lines to \
                 ~/.codex/config.toml:"
                    .to_owned(),
            );
            lines.extend(
                codex_trust_table(project)
                    .lines()
                    .map(|line| format!("    {line}")),
            );
        }
        Harness::Agy => lines.push(
            "  Antigravity asks before each call of an MCP tool, and a headless `agy -p` run \
             denies it. Allow the server: add \"mcp(super-skills/*)\" to permissions.allow in \
             ~/.gemini/antigravity-cli/settings.json, or pass \
             --settings '{\"permissions\":{\"allow\":[\"mcp(super-skills/*)\"]}}' to one session."
                .to_owned(),
        ),
    }
    let add = match harness {
        Harness::Claude => "claude mcp add --scope user",
        Harness::Codex => "codex mcp add",
        Harness::Agy => "agy mcp add",
    };
    lines.push(format!(
        "  To register the server for your user instead, in every project: \
         {add} super-skills -- super-skills mcp --store {store}"
    ));
    lines
}

/// The `[projects."<path>"]` table that trusts the project, quoted by the TOML writer itself.
fn codex_trust_table(project: &Path) -> String {
    let mut project_table = Table::new();
    project_table.insert("trust_level", toml_edit::value("trusted"));
    let mut projects = Table::new();
    projects.set_implicit(true);
    projects.insert(&project.to_string_lossy(), Item::Table(project_table));
    let mut document = DocumentMut::new();
    document.insert("projects", Item::Table(projects));
    document.to_string()
}
