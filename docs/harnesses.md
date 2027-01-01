# Set up super-skills for a harness

This page tells you how to set up `super-skills` in a project for Claude Code, Codex, Antigravity or Cursor. `super-skills init` does most of the work. Then you must take one step by hand in your harness: approve, trust or allow the server. This page gives that step for each harness.

`super-skills` is an MCP server that serves a library of skills. It has four tools: `head` describes the library, `search` finds skills for a task, `describe` gives the detail of a skill, and `ingest` copies chosen skill files into a folder of the project, the store. The callers of these tools are orchestrators, programs that plan a job and start other agents, their workers. An orchestrator passes each worker the paths of the files that `ingest` wrote. The store is on purpose a folder that the harness does not scan. So the harness never lists these files as skills of its own, and an agent reads one only when it is given the path.

## What `init` does

Run `super-skills init <claude|codex|agy|cursor>` in the root folder of the project. With no harness, `init` sets up all four in one run. It takes three actions for each harness:

1. It registers the server for this project only. It writes the harness's project file, which tells the harness to start `super-skills mcp --store <store>`: `.mcp.json` for Claude Code, `.codex/config.toml` for Codex, `.agents/mcp_config.json` for Antigravity, `.cursor/mcp.json` for Cursor. If the file already exists, `init` adds the `super-skills` entry and keeps every other server and key.
2. It makes the store folder: `.claude/super-skills/` for Claude Code, `.agents/super-skills/` for Codex and Antigravity, `.cursor/super-skills/` for Cursor. It puts a `.gitignore` that holds the one line `*` in it, so Git ignores everything in the store.
3. It prints the steps that only you can take, under the line `Steps that init does not take:`. It runs none of them.

A run with no harness writes every file of every harness, plans the store that Codex and Antigravity share once, and prints all the steps under one heading. It decides every write before the first one, so if one project file cannot be parsed, it writes nothing. The four registrations do not clash: each harness reads only its own project file, and the shared store is safe, because `ingest` only adds a file and refuses with `store_changed` to change one.

For each file it prints `wrote <path>`, or `unchanged <path>` when the file already holds the entry. `--dry-run` writes nothing and prints `would write <path>` for each file that a real run would write. A second run changes no byte.

If `init` cannot parse the project file, it changes nothing and exits with code 1. It prints one line that names the file, for example:

```
super-skills init: cannot parse .mcp.json, left as it is: `mcpServers` is not an object
```

`init` writes only inside the project. It never writes under your home folder, never writes an instruction file (`CLAUDE.md`, `AGENTS.md`, `GEMINI.md`), and never writes in a folder that a harness scans. So it never makes a user-scope registration. Each harness has its own command for that, given below.

The registration starts the command `super-skills` by name. So `super-skills` must be on the `PATH` of the harness, whichever harness it is. Check with `command -v super-skills` in the shell where you start the harness.

Each harness fact below names its source: a documentation page, the harness's source code, or a run of the installed CLI. The versions checked were Claude Code 2.1.337, codex-cli 0.171.0, agy 1.5.16 and the Cursor CLI 2026.04.08. Two sessions of the Codex section ran with codex-cli 0.180.0 on a second Mac, and that section says which. "Proven" means a run of that CLI showed the fact. "Not proven" marks a fact that a run could check and no run has checked yet.

## Claude Code

**What `init claude` writes.** It writes `.mcp.json` and makes `.claude/super-skills/` with its `.gitignore`. `.mcp.json` holds:

```json
{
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
```

Source: in an empty project, `claude mcp add -s project super-skills -- super-skills mcp --store .claude/super-skills` (Claude Code 2.1.337) wrote this same entry. The project scope is documented at https://code.claude.com/docs/en/mcp.

**What you must still do.** `init claude` prints:

```
Steps that init does not take:
  Claude Code asks you to approve the project server super-skills at the next interactive start of `claude` in this folder.
  To register the server for your user instead, in every project: claude mcp add --scope user super-skills -- super-skills mcp --store .claude/super-skills
```

Start `claude` in the project folder and approve the server. Until you do, `claude mcp list` shows the server as ``⏸ Pending approval (run `claude` to approve)`` and does not connect to it. Source: proven with Claude Code 2.1.337, by `claude mcp list` in a project just after `init claude`; also `claude mcp list --help`.

A headless `claude -p` run is different: it connects the servers in `.mcp.json` with no approval prompt. Source: https://code.claude.com/docs/en/headless.

Proven with Claude Code 2.1.337: in a new project after `init claude`, `claude -p "<prompt>" --mcp-config .mcp.json --strict-mcp-config --allowedTools "mcp__super-skills__head,mcp__super-skills__search"` used the file that `init` wrote, with no approval step, and called the server's tools.

**The store.** The store is `.claude/super-skills/`. Claude Code scans only fixed folders under `.claude/`: `skills/`, `commands/`, `agents/`, `rules/`, `output-styles/`, `workflows/` and `agent-memory/`. `super-skills/` is not one of them. So Claude Code lists no skill from the store, and it reads a file there only when a prompt or a tool result names its path. Source: https://code.claude.com/docs/en/claude-directory and https://code.claude.com/docs/en/skills. Not proven in a live session.

**Register for your user instead.** Run:

```
claude mcp add --scope user super-skills -- super-skills mcp --store .claude/super-skills
```

It writes `~/.claude.json`, and the server then loads in all your projects. Source: https://code.claude.com/docs/en/mcp (the scope table). Proven with Claude Code 2.1.337 and a temporary home folder; it printed `Added stdio MCP server super-skills with command: super-skills mcp --store .claude/super-skills to user config`.

**Size of a tool result.** A text result over 50,000 characters is saved to a file in the session's `tool-results` folder, and only the file's path reaches the model. A tool can raise this limit with `_meta["anthropic/maxResultSizeChars"]` in its `tools/list` entry. Apart from that, `MAX_MCP_OUTPUT_TOKENS` caps a result at 25,000 tokens by default, with a warning at 10,000. Source: https://code.claude.com/docs/en/mcp and https://code.claude.com/docs/en/env-vars. Not proven at runtime.

## Codex

**What `init codex` writes.** It writes `.codex/config.toml` and makes `.agents/super-skills/` with its `.gitignore`. The file holds:

```toml
[mcp_servers.super-skills]
command = "super-skills"
args = ["mcp", "--store", ".agents/super-skills"]
```

`init` keeps the comments and layout of a file that exists. Source: `codex mcp add super-skills -- super-skills mcp --store .agents/super-skills` (codex-cli 0.171.0) wrote these same three lines to the user file. The project file is documented at https://learn.chatgpt.com/docs/extend/mcp.

**What you must still do.** Codex reads `.codex/config.toml` only in a trusted project. `init codex` prints:

```
Steps that init does not take:
  Codex loads .codex/config.toml only in a trusted project. Trust this one: start `codex` here and accept the trust prompt, or add these lines to ~/.codex/config.toml:
    [projects."<project>"]
    trust_level = "trusted"
  To register the server for your user instead, in every project: codex mcp add super-skills -- super-skills mcp --store .agents/super-skills
```

In place of `<project>`, `init` prints the absolute path of the project. `codex exec --trust` also saves trust for the project (source: `codex exec --help`, codex-cli 0.171.0).

Source: https://learn.chatgpt.com/docs/config-file/config-advanced and https://learn.chatgpt.com/docs/extend/mcp ("trusted projects only"). Proven with codex-cli 0.171.0 and a temporary `CODEX_HOME`. With the trust lines, `codex mcp list` showed `super-skills` as `enabled`. Without them it printed `No MCP servers configured yet.`

Trust given on the command line does not count. Proven with codex-cli 0.171.0: after `init codex`, `codex -c 'projects."<project>".trust_level="trusted"' mcp list` did not list `super-skills`.

**A session that calls the tools.** Proven once, with codex-cli 0.171.0 on macOS: a `codex exec` session called `search` of `super-skills`, and the agent's last message named `code-essentials-kit`, a skill of the library. That session needed a workaround for a fault of Codex on the test machine, the Mac on which the runs of this page were made. You need the workaround only if your own Codex prints the error below on the stderr of `codex exec`, and its tools time out.

The fault: Codex's model catalog is the list of models and their settings. Each model in it has a key `tool_mode`. Every model that the test account offered has `code_mode_only`. In that mode Codex runs every tool call, its own shell command too, through a second program, `codex-code-mode-host`, installed beside `codex`. On the test machine macOS created that process but held it before its first instruction, and Codex logged `ERROR codex_core::tools::router: error=gRPC code-mode host timed out waiting for session opening response` about once a minute. So no tool ran, with or without the user's own Codex configuration. Codex still started `super-skills`, and the server answered `initialize` and `tools/list`, but Codex sent no `tools/call`. Why macOS held the program is not proven. One difference was seen in `com.apple.quarantine`, the flag that macOS puts on a downloaded file: `codex-code-mode-host` had the value `0381`, and `codex` had `03c1`. The model `gpt-5.5`, the one model of Codex's built-in catalog with no `tool_mode`, was refused: `The 'gpt-5.5' model is not supported when using Codex with a ChatGPT account.`

The workaround: a model catalog file in which the model has no `tool_mode`, so that Codex calls tools directly. Codex loads such a file with the key `model_catalog_json`. The first command below copies one model from `~/.codex/models_cache.json`, the copy of the account's model list that Codex keeps, and removes its `tool_mode`. The run used `gpt-5.6-terra` because the account offered it; put the model that you use in its place (not proven with another model). `<temp>` is a temporary folder, and the session ran in `<temp>/project`, a new folder after `super-skills init codex`:

```
jq '{models: [.models[] | select(.slug=="gpt-5.6-terra") | del(.tool_mode)]}' ~/.codex/models_cache.json > <temp>/catalog-direct.json
codex exec --ephemeral --ignore-user-config --skip-git-repo-check -s read-only \
  -m gpt-5.6-terra -c 'model_catalog_json="<temp>/catalog-direct.json"' \
  -c 'mcp_servers.super-skills.command="<temp>/project/mcp-trace.py"' \
  -c 'mcp_servers.super-skills.args=["<temp>/trace.log","mcp","--store",".agents/super-skills"]' \
  --json -o <temp>/last.txt \
  "Search the super-skills MCP server for a Rust build task and print the names of the skills found." < /dev/null
```

`mcp-trace.py` is a test script, used only for this proof: it starts the installed `super-skills mcp --store .agents/super-skills` and logs each message to the file that its first argument names. For your own use, register `super-skills` itself, as `init` does; a session with that registration and the workaround is not proven. The run did not trust the project, because trust is saved in `~/.codex/config.toml` and the run changed no file there. So Codex did not read `.codex/config.toml`, and the two `-c` lines of `mcp_servers` registered the server instead: Codex reads a `-c` server in any project, and only a `-c` trust does not count. The run exited 0 after 8 seconds. The log shows that Codex started the server in the session's folder, sent `initialize` (protocol `2025-06-18`, client `codex-mcp-client` 0.171.0), `notifications/initialized`, `tools/list` and one `tools/call` of `search`, and that the server answered each. Source of `tool_mode` and `model_catalog_json`: the Codex source at tag `rust-v0.171.0`, files `codex-rs/core/src/tools/mod.rs` and `codex-rs/config/src/config_toml.rs`.

**A session with Codex's own `tool_mode`.** Proven with codex-cli 0.180.0 on a second Mac, where `codex-code-mode-host` starts: two `codex exec` sessions with no catalog file each called `search` once, and the last message of each named `code-essentials-kit`, `test-bdd-kit` and `test-tdd`. Codex chose the model `gpt-6.3-astra`, whose `tool_mode` in `~/.codex/models_cache.json` is `code_mode_only`, and `codex-code-mode-host` ran during the first session. Each session ran in a new folder after `super-skills init codex`, with the prompt of the command above and its flags `--ephemeral --skip-git-repo-check -s read-only --json`, and exited 0 in under 20 seconds. The first had `--ignore-user-config` and the two `-c` lines of `mcp_servers`, and no trust, as above. The second had neither: the trust lines that `init codex` prints were in `~/.codex/config.toml`, so Codex read the `.codex/config.toml` of `init codex`, found `super-skills` on the `PATH` and started it in the project folder, and the other settings of that user file applied. In both, the server was a binary built from this repo behind a logging script like `mcp-trace.py`; in the second, that script was the `super-skills` of the `PATH`. The log of each shows `server/discover` (protocol `2026-07-28`, client `codex-mcp-client` 0.180.0), `tools/list` and one `tools/call` of `search`, and that the server answered each. It shows no `initialize`.

Not proven: a call of `describe` or `ingest` from Codex; whether codex-cli 0.180.0 ends the fault on the first test machine.

**The store.** The store is `.agents/super-skills/`. Inside `.agents/`, Codex reads only `skills/` and the plugin lists `plugins/marketplace.json` and `plugins/api_marketplace.json`. It also scans `.codex/skills/`. `super-skills/` is none of these, so Codex lists no skill from the store. Source: https://learn.chatgpt.com/docs/build-skills, and the Codex source at tag `rust-v0.171.0`, file `codex-rs/ext/skills/src/host_roots.rs`. Not proven in a live session.

**Register for your user instead.** Run:

```
codex mcp add super-skills -- super-skills mcp --store .agents/super-skills
```

It writes `~/.codex/config.toml`, which Codex reads in every project, trusted or not. Source: `codex mcp add --help` (codex-cli 0.171.0) and https://learn.chatgpt.com/docs/config-file/config-advanced. Proven with codex-cli 0.171.0 and a temporary home folder.

**Size of a tool result.** Codex does not move a large result to a file. It cuts the result to about 48,000 bytes (10,000 tokens, times 1.2, at 4 bytes a token). It drops the middle and starts the result with `Warning: truncated output (original token count: N)`. You can raise the limit for one tool with `output_token_limit` in `[mcp_servers.super-skills.tools.<tool>]`, or for all tools with the top-level `tool_output_token_limit`. Source: the Codex source at tag `rust-v0.171.0`, files `codex-rs/core/src/tools/context.rs` and `codex-rs/utils/output-truncation/src/lib.rs`. Not proven at runtime.

## Antigravity

**What `init agy` writes.** It writes `.agents/mcp_config.json` and makes `.agents/super-skills/` with its `.gitignore`. The file holds:

```json
{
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
```

Source: https://antigravity.google/docs/mcp, section "Global and workspace server configs", which says the workspace file `<workspace>/.agents/mcp_config.json` "applies only to that workspace". https://antigravity.google/docs/cli/gcli-migration says the same.

Proven with agy 1.5.16: in a new project after `init agy`, a headless `agy -p` session loaded this file and called the tool `search`, in a workspace that was not trusted, with the user-level file empty and no flag naming the server. `agy mcp list` (agy 1.5.16) reads only the user-level file, so after `init agy` it prints `No MCP servers configured.`

Antigravity accepts comments and trailing commas in `mcp_config.json` (https://antigravity.google/docs/changelog, version 1.1.24). `init agy` does not: it refuses such a file and leaves it as it is, for example:

```
super-skills init: cannot parse .agents/mcp_config.json, left as it is: trailing comma at line 1 column 19
```

Remove the comments and trailing commas, then run `init agy` again.

**What you must still do.** Antigravity asks before each MCP tool call. `init agy` prints:

```
Steps that init does not take:
  Antigravity asks before each call of an MCP tool, and a headless `agy -p` run denies it. Allow the server: add "mcp(super-skills/*)" to permissions.allow in ~/.gemini/antigravity-cli/settings.json, or pass --settings '{"permissions":{"allow":["mcp(super-skills/*)"]}}' to one session.
  To register the server for your user instead, in every project: agy mcp add super-skills -- super-skills mcp --store .agents/super-skills
```

Source: https://antigravity.google/docs/permissions and https://antigravity.google/docs/mcp for the rule; `agy --help` (agy 1.5.16) for `--settings`; https://antigravity.google/docs/cli/headless for the headless denial.

**The store.** The store is `.agents/super-skills/`. Antigravity reads only fixed names one level under `.agents/`: `skills`, `rules`, `agents`, `plugins`, `workflows`, `hooks.json`, `mcp_config.json`, `AGENTS.md`, `GEMINI.md`, and the lists `skills.json`, `rules.json`, `agents.json`, `plugins.json`, `workflows.json`. `super-skills` is none of these, so Antigravity lists no skill from the store. Source: https://antigravity.google/docs/customization-discovery. Not proven in a live session.

**Register for your user instead.** Run:

```
agy mcp add super-skills -- super-skills mcp --store .agents/super-skills
```

It writes `~/.gemini/config/mcp_config.json`, which the Antigravity App, CLI and IDE all read. Source: https://antigravity.google/docs/mcp. Proven with agy 1.5.16 and a temporary home folder: `agy mcp list` then listed the server.

**Size of a tool result.** A result over 10,240 bytes is written to a file, and the agent must read that file in an extra step. The SDK option for this limit is `mcp_max_output_bytes`. Source: https://antigravity.google/docs/sdk/mcp ("Control large MCP output spillover") and https://antigravity.google/docs/changelog, version 1.4.7. Not proven at runtime.

This is the smallest limit of the three harnesses. `head`, `describe` and `ingest` answer at most 10,000 bytes, so they stay under it. A `search` can be larger. It takes one request for each task, and each request may take up to 2.5 bytes for each token of the call's `token_budget`, which is 25,000 bytes at the default. To stay under this limit, lower `limit` or `token_budget`. Source: rule D4 of `docs/design.md`, the design contract beside this page.

## Cursor

**A note on sources.** The pages under cursor.com/docs now redirect to docs.grok.com, which describes the product as Grok Build and calls the CLI "the legacy Cursor CLI (`cursor-agent`)". The facts of the editor below come from the live pages. The facts of the CLI come from copies of the old cursor.com/docs/cli pages in the Wayback Machine, taken on 2026-10-28 and 2026-11-12, and from runs of the installed CLI.

**What `init cursor` writes.** It writes `.cursor/mcp.json` and makes `.cursor/super-skills/` with its `.gitignore`. The file holds:

```json
{
  "mcpServers": {
    "super-skills": {
      "type": "stdio",
      "command": "super-skills",
      "args": [
        "mcp",
        "--store",
        ".cursor/super-skills"
      ]
    }
  }
}
```

Source: https://docs.grok.com/build/agents-window/mcp: "Create .cursor/mcp.json in your project for project-specific tools." That page marks `type` as required and `args` and `env` as optional, though its own examples leave `type` out; `init` writes it. The page does not say whether the file may hold comments or trailing commas, so `init` writes and reads strict JSON.

**What you must still do.** `init cursor` prints:

```
Steps that init does not take:
  Cursor loads a project server only once it is approved: run `cursor-agent mcp enable super-skills` here, or approve it in Cursor. A headless `cursor-agent -p` run rejects each MCP call that is not allowed: add "Mcp(super-skills:*)" to permissions.allow in .cursor/cli.json or ~/.cursor/cli-config.json.
  To register the server for your user instead, in every project: copy the super-skills entry of .cursor/mcp.json into ~/.cursor/mcp.json
```

Proven with the Cursor CLI 2026.04.08 and a temporary home folder: in a project after `init cursor`, `cursor-agent mcp list` printed `super-skills: not loaded (needs approval)`, and `cursor-agent mcp list-tools super-skills` failed with `MCP server "super-skills" has not been approved`. After `cursor-agent mcp enable super-skills`, which printed `Enabled and approved MCP server: super-skills` and wrote the approval under `~/.cursor/projects/`, `list-tools` listed `describe`, `head`, `ingest` and `search`. These commands ran with no signed-in account.

In the editor, Cursor asks before it uses an MCP tool, by default (source: https://docs.grok.com/build/agents-window/mcp). A headless `-p` run follows the same rules, but "anything that would need approval is rejected", MCP tools included (source: the archived cursor.com/docs/cli/headless page). The CLI reads permissions from `~/.cursor/cli-config.json` or the project file `.cursor/cli.json`, and an MCP rule has the form `Mcp(server:tool)`, with `*` as a wildcard (source: the archived cursor.com/docs/cli/reference/permissions page). `--approve-mcps` approves every MCP server for one run, and `--force` allows every action that is not denied (source: `cursor-agent --help`, 2026.04.08).

Not proven: a headless `cursor-agent -p` session that calls the tools, because the test machine had no signed-in Cursor account. Forum posts, not the docs, report that `Mcp(...)` rules did not match in some versions (forum.cursor.com, threads 169566 and 155275); if a session still rejects the calls, `--force` is the fallback.

**The store.** The store is `.cursor/super-skills/`. Cursor reads rules from `.cursor/rules` and skills from `.cursor/skills`, `.agents/skills`, `.claude/skills` and `.codex/skills`, at any depth, and `AGENTS.md` (sources: https://docs.grok.com/build/agents-window/rules and https://docs.grok.com/build/agents-window/skills). `super-skills/` is none of these, so Cursor lists no skill from the store. Not proven in a live session.

**Register for your user instead.** The Cursor CLI has no `mcp add` command (source: `cursor-agent mcp --help`, 2026.04.08). Copy the `super-skills` entry of `.cursor/mcp.json` into `~/.cursor/mcp.json`, which Cursor reads in every project (source: https://docs.grok.com/build/agents-window/mcp).

**Size of a tool result.** The docs name no limit on the size of a result or the number of tools. Not proven at runtime.

## Notes

**Antigravity's strict mode cannot read the store.** In strict mode the agent respects `.gitignore` and cannot open ignored files. Source: https://antigravity.google/docs/settings, section "Strict mode". The store's `.gitignore` holds `*`, so every file in the store is ignored. An agent in strict mode therefore cannot read the skill files that `ingest` wrote. Run an agent that must read them without strict mode. That settings page does not name the key that turns strict mode on or off. Not proven in a live session.

**Cursor ignores the store in its file tools.** Cursor "automatically ignores files in `.gitignore`" (source: https://docs.grok.com/build/agents-window/reference/ignore-file). The store's `.gitignore` holds `*`, so the agent's own file tools may not open a skill file that `ingest` wrote. The same page says that the terminal and MCP tools are not blocked, so an agent can still read the file through the shell. Not proven in a live session.

**Codex gives the server a filtered environment.** Codex starts a server with only some variables of its own environment: `HOME`, `LOGNAME`, `PATH`, `SHELL`, `USER`, `__CF_USER_TEXT_ENCODING`, `LANG`, `LC_ALL`, `TERM`, `TMPDIR` and `TZ`, plus the variables that the server's entry names in its optional keys `env_vars` and `env`. Source: the Codex source at tag `rust-v0.171.0`, file `codex-rs/rmcp-client/src/utils.rs`. Not proven at runtime. The registration names `super-skills` with no folder, so `super-skills` must be on the `PATH` that Codex itself runs with.

**An Antigravity worker in its own working copy cannot see the parent's store.** Antigravity starts a worker in one of three workspaces: the parent's own folder (`inherit`), a new Git worktree (`branch`), or a new working copy that shares the repository storage (`share`). Source: https://antigravity.google/docs/subagents and https://antigravity.google/docs/dynamic-workflows. A new worktree or working copy holds only files that Git tracks. The store is ignored, so a `branch` or `share` worker does not see it. This follows from how Git works and is not proven in a live session. So the orchestrator calls `ingest` with that worker's own folder as `root`, the argument that names the project folder. `ingest` writes the files to the store under `root`, where the worker can read them. Source: rules D3 and D8 of `docs/design.md`. The Antigravity pages do not say how an orchestrator learns the folder of a worker; not proven.
