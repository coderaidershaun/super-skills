//! What the init tests expect: the registration file and store of each harness, its first write
//! byte for byte, and the steps that a run prints.

pub const CLAUDE_FILE: &str = ".mcp.json";
pub const CODEX_FILE: &str = ".codex/config.toml";
pub const AGY_FILE: &str = ".agents/mcp_config.json";

pub const CLAUDE_REGISTRATION: &str = r#"{
  "mcpServers": {
    "super-skills": {
      "type": "stdio",
      "command": "super-skills",
      "args": [
        "mcp",
        "--store",
        ".claude/super-skills"
      ],
      "env": {}
    }
  }
}
"#;

pub const CODEX_REGISTRATION: &str = r#"[mcp_servers.super-skills]
command = "super-skills"
args = ["mcp", "--store", ".agents/super-skills"]
"#;

pub const AGY_REGISTRATION: &str = r#"{
  "mcpServers": {
    "super-skills": {
      "command": "super-skills",
      "args": [
        "mcp",
        "--store",
        ".agents/super-skills"
      ]
    }
  }
}
"#;

/// One harness as the tests see it: its name on the command line, its files and its expected first write.
pub struct Case {
    pub harness: &'static str,
    pub registration_file: &'static str,
    pub registration: &'static str,
    pub store: &'static str,
}

pub const CASES: [Case; 3] = [
    Case {
        harness: "claude",
        registration_file: CLAUDE_FILE,
        registration: CLAUDE_REGISTRATION,
        store: ".claude/super-skills",
    },
    Case {
        harness: "codex",
        registration_file: CODEX_FILE,
        registration: CODEX_REGISTRATION,
        store: ".agents/super-skills",
    },
    Case {
        harness: "agy",
        registration_file: AGY_FILE,
        registration: AGY_REGISTRATION,
        store: ".agents/super-skills",
    },
];

impl Case {
    pub fn gitignore(&self) -> String {
        format!("{}/.gitignore", self.store)
    }
}

pub fn expected_steps(harness: &str, project_path: &str) -> Vec<String> {
    let mut lines = vec!["Steps that init does not take:".to_owned()];
    match harness {
        "claude" => lines.extend([
            "  Claude Code asks you to approve the project server super-skills at the next interactive start of `claude` in this folder.".to_owned(),
            "  To register the server for your user instead, in every project: claude mcp add --scope user super-skills -- super-skills mcp --store .claude/super-skills".to_owned(),
        ]),
        "codex" => lines.extend([
            "  Codex loads .codex/config.toml only in a trusted project. Trust this one: start `codex` here and accept the trust prompt, or add these lines to ~/.codex/config.toml:".to_owned(),
            format!("    [projects.\"{project_path}\"]"),
            "    trust_level = \"trusted\"".to_owned(),
            "  To register the server for your user instead, in every project: codex mcp add super-skills -- super-skills mcp --store .agents/super-skills".to_owned(),
        ]),
        "agy" => lines.extend([
            "  Antigravity asks before each call of an MCP tool, and a headless `agy -p` run denies it. Allow the server: add \"mcp(super-skills/*)\" to permissions.allow in ~/.gemini/antigravity-cli/settings.json, or pass --settings '{\"permissions\":{\"allow\":[\"mcp(super-skills/*)\"]}}' to one session.".to_owned(),
            "  To register the server for your user instead, in every project: agy mcp add super-skills -- super-skills mcp --store .agents/super-skills".to_owned(),
        ]),
        other => panic!("no steps for {other}"),
    }
    lines
}
