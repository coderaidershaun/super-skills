//! The steps that `init` prints and never runs: the trust or permission step of each harness,
//! and the harness's own command for a user-scope registration.

use std::path::Path;

use toml_edit::{DocumentMut, Item, Table};

use super::Harness;

/// The trust or permission step of a harness, which lets it start or call the server.
pub(super) enum TrustStep {
    /// One line of text.
    Text(&'static str),
    /// One line of text, then the table that trusts the project in the user's Codex configuration.
    TextAndCodexProjectTable(&'static str),
}

/// The lines to print, each without its newline; `project` is the absolute path of the project.
pub(super) fn lines(harness: &Harness, project: &Path) -> Vec<String> {
    let mut lines = vec!["Steps that init does not take:".to_owned()];
    match harness.trust_step {
        TrustStep::Text(text) => lines.push(format!("  {text}")),
        TrustStep::TextAndCodexProjectTable(text) => {
            lines.push(format!("  {text}"));
            lines.extend(
                codex_trust_table(project)
                    .lines()
                    .map(|line| format!("    {line}")),
            );
        }
    }
    lines.push(format!(
        "  To register the server for your user instead, in every project: \
         {} super-skills -- super-skills mcp --store {}",
        harness.user_registration, harness.store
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
