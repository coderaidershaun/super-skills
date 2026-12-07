//! Provides the steps that `init` prints and never runs to support each harness's own trust and permission rules
//! so that the person knows how to approve the server, or register it for every project instead.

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

/// How a person registers the server for the user, in every project.
pub(super) enum UserRegistration {
    /// The harness's own command, which the server's name and command line follow.
    Command(&'static str),
    /// A step in words, for a harness with no such command.
    Text(&'static str),
}

/// The lines to print, each without its newline, under one heading for all `harnesses`;
/// `project` is the absolute path of the project.
pub(super) fn lines(harnesses: &[&Harness], project: &Path) -> Vec<String> {
    let mut lines = vec!["Steps that init does not take:".to_owned()];
    for harness in harnesses {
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
        let user_step = match harness.user_registration {
            UserRegistration::Command(command) => format!(
                "{command} super-skills -- super-skills mcp --store {}",
                harness.store
            ),
            UserRegistration::Text(text) => text.to_owned(),
        };
        lines.push(format!(
            "  To register the server for your user instead, in every project: {user_step}"
        ));
    }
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
