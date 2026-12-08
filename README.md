# super-skills

`super-skills` serves a library of 32 skills for coding agents over MCP, and finds the skills for a task with a deterministic search. You install one binary with `cargo`, run `super-skills init` in a project, and an agent in Claude Code or Antigravity can then search the library, choose skills, and copy their files into the project. `init` also sets up Codex and Cursor. On the test machine, a Codex session called the tools only with a workaround for a fault of Codex itself (see [Codex](#codex)).

A skill is a folder of plain Markdown files: a `SKILL.md`, and often files on one topic or for one programming language. The library is embedded in the binary, so the install needs no other file.

## Who calls it

The caller is an orchestrator: a program or an agent that plans a job, searches the library once for each task, chooses skills, and gives each worker agent the paths of the files it needs. super-rex, the agent orchestrator that this library comes from, is one such program; you do not need it to use `super-skills`.

A skill reaches an agent only that way. The server offers MCP tools and nothing else, and it copies files into a folder that no harness scans. So no harness lists these skills as its own, and an agent reads a skill file only when an orchestrator gives it the path.

## Install

```console
cargo install super-skills --locked
```

The build compiles SQLite from its C source, because the keyword search runs on FTS5, the full-text search of SQLite. So it needs a C compiler (`cc`, `gcc` or `clang`) and Rust 1.89 or later. From a clone of this repo, `cargo install --path . --locked` installs the same binary.

A harness starts the server by the name `super-skills`, so the binary must be on the `PATH` of the harness. Check with `command -v super-skills` in the shell where you start the harness.

The binary has six commands:

| Command | What it does |
| --- | --- |
| `super-skills mcp` | Serves the four tools over MCP on stdio. The harness starts it. |
| `super-skills call <tool>` | Runs one tool from a shell: JSON arguments on stdin, one JSON line on stdout. It prints the same text that the server answers. |
| `super-skills init [claude\|codex\|agy\|cursor]` | Registers the server in one project for one harness, or for all four when no harness is named. |
| `super-skills list [--layer <layer>]...` | Prints the name, layer and short description of every skill, one line each. `--layer atom`, `molecule` or `organism` prints only the skills of that layer, and may be repeated. |
| `super-skills add <skill>... [--for <harness>]... [--with-links]` | Copies whole skills into the project's skills folder of each harness, so the harness lists them as skills of its own. `--with-links` also copies every skill that they link to. |
| `super-skills check <folder>` | Checks a folder of skills. |

`mcp`, `call`, `list` and `add` also take `--library <folder>` and `--only`, to serve your own skills (see [Serve your own skills](#serve-your-own-skills)). `mcp` and `call` also take `--store <dir>`. `init` and `add` take `--dry-run`, which writes nothing. Each command has `--help`, and the binary has `--version`.

## Add a skill to your project by name

`list` and `add` are for a person who already knows the skill they want and does not need an orchestrator. `list` prints every skill with its layer:

```console
$ super-skills list
agent-orchestration                 organism  How to orchestrate agent work from evidence: pick pattern, venue, …
agent-prompting                     organism  How to write brief for sub-agent by its model + effort level. …
code-commenting                     atom      Hard rules for code comments. Best comment is no comment. …
code-design-sketch                  organism  Design sketch before code: boxes, arrows, one named pattern, …
…
```

The layer says if a skill is built from other skills. A skill links to another skill when its header names that skill in `metadata.requires`, or in the `skill` of an `metadata.open_when` item. A name in `replaces` or in the text of the skill is not a link.

- An **atom** links to no skill, such as `code-tdd`.
- A **molecule** links only to atoms, such as `code-tests-unit-testing`, which links to `code-tdd`.
- An **organism** links to at least one skill that is not an atom, such as `code-essentials`. Two skills that link to each other, such as `simplify` and `communicate-clearly`, are both organisms.

`list --layer atom` prints only the atoms; `--layer` may be repeated.

`add` copies every file of each named skill into `<folder>/<skill>/`, relative to the current folder:

```console
$ super-skills add code-tdd code-commenting
added .claude/skills/code-tdd
added .agents/skills/code-tdd
added .claude/skills/code-commenting
added .agents/skills/code-commenting
```

With no `--for`, it writes `.claude/skills`, which Claude Code reads, and `.agents/skills`, which Codex, Antigravity and Cursor read. `--for <harness>` picks the folder of one harness and may be repeated: `claude` is `.claude/skills`, `codex` and `agy` are `.agents/skills`, and `cursor` is `.cursor/skills`. Cursor also reads `.claude/skills`, so with no `--for` it may list a skill twice; `--for cursor` alone avoids that. Not proven in a live Cursor session.

`add` copies only the skills that you name. With `--with-links`, it also copies each skill that they link to, and each skill that those link to, so a molecule or an organism arrives with all its parts:

```console
$ super-skills add code-tests-unit-testing --for claude --with-links
added .claude/skills/code-tests-unit-testing
added .claude/skills/code-tdd
```

A second run prints `unchanged` and writes nothing. If a skill folder is already there with other files, such as your own edits, `add` refuses, names the folder and writes nothing; `--force` replaces that folder whole. An unknown name also writes nothing.

Unlike `ingest`, `add` puts the skills where the harness lists them as its own. That is on purpose: you chose them. Commit them or not, as you like; `add` writes no `.gitignore`.

## Quick start

Run `init` in the root folder of the project, with the name of one harness, or with none to set up all four at once. It does three things for each harness:

1. It makes the store, the folder where `ingest` copies skill files, with a `.gitignore` that holds `*`.
2. It writes the harness's project file, which tells the harness to start `super-skills mcp --store <store>`. It keeps every other entry of a file that is there.
3. It prints the step that only you can take: approve, trust or allow the server.

`init` writes nothing under your home folder, and `--dry-run` writes nothing at all. The four registrations do not clash: each harness reads only its own project file. Codex and Antigravity share the store `.agents/super-skills`, which is safe because `ingest` only adds files and never changes one. If one project file cannot be parsed, a run of all four writes nothing. [docs/harnesses.md](docs/harnesses.md) has every detail and its source.

Claude Code, Antigravity and Codex were each tested with one headless session in a new project, with `super-skills` installed by `cargo install` and the prompt that the commands show. Cursor was tested with its CLI's `mcp` commands only.

### Claude Code

```console
$ super-skills init claude
wrote .mcp.json
wrote .claude/super-skills/.gitignore
Steps that init does not take:
  Claude Code asks you to approve the project server super-skills at the next interactive start of `claude` in this folder.
  To register the server for your user instead, in every project: claude mcp add --scope user super-skills -- super-skills mcp --store .claude/super-skills
```

For an interactive session, start `claude` in the project folder and approve the server. Until you do, Claude Code does not connect to it.

A headless `claude -p` run needs no approval. This run, with Claude Code 2.1.337, printed `code-essentials` and `code-tdd`:

```console
claude -p "Search the super-skills MCP server for a Rust build task and print the names of the skills found." \
  --mcp-config .mcp.json --strict-mcp-config \
  --allowedTools "mcp__super-skills__head,mcp__super-skills__search" --output-format json
```

That run allowed only `head` and `search`. An agent that also describes and ingests needs `mcp__super-skills__describe` and `mcp__super-skills__ingest` in `--allowedTools` too.

### Antigravity

```console
$ super-skills init agy
wrote .agents/mcp_config.json
wrote .agents/super-skills/.gitignore
Steps that init does not take:
  Antigravity asks before each call of an MCP tool, and a headless `agy -p` run denies it. Allow the server: add "mcp(super-skills/*)" to permissions.allow in ~/.gemini/antigravity-cli/settings.json, or pass --settings '{"permissions":{"allow":["mcp(super-skills/*)"]}}' to one session.
  To register the server for your user instead, in every project: agy mcp add super-skills -- super-skills mcp --store .agents/super-skills
```

This run, with agy 1.5.16, called `search` twice and printed `code-essentials` and `code-tdd`:

```console
agy -p "Search the super-skills MCP server for a Rust build task and print the names of the skills found." \
  --settings '{"permissions":{"allow":["mcp(super-skills/*)"]}}' --output-format json --print-timeout 300s
```

Antigravity read `.agents/mcp_config.json` in a workspace that it did not trust. `agy mcp list` reads only the user-level file, so it does not show the server after `init agy`; that is expected.

Antigravity has a strict mode, a setting in which the agent obeys `.gitignore`. Its documentation says that in strict mode an agent cannot open an ignored file, and the store ignores every file. So run an agent that must read skill files with strict mode off. The documentation does not name the key of that setting, and no session has tested this.

### Codex

```console
$ super-skills init codex
wrote .codex/config.toml
wrote .agents/super-skills/.gitignore
Steps that init does not take:
  Codex loads .codex/config.toml only in a trusted project. Trust this one: start `codex` here and accept the trust prompt, or add these lines to ~/.codex/config.toml:
    [projects."<project>"]
    trust_level = "trusted"
  To register the server for your user instead, in every project: codex mcp add super-skills -- super-skills mcp --store .agents/super-skills
```

In place of `<project>`, `init` prints the absolute path of the project. Take that trust step: Codex reads `.codex/config.toml` only in a trusted project, and trust given on the command line as `-c 'projects."<project>".trust_level="trusted"'` does not count.

What is proven with codex-cli 0.171.0: after the trust step, `codex mcp list` shows `super-skills` as `enabled`. That a session then calls the tools is not proven.

On the test machine, the Mac on which these runs were made, a `codex exec` session called `search` and named `code-essentials`, a skill of the library, but only with a workaround. With its default settings, Codex runs every tool call through a helper program, `codex-code-mode-host`. On that machine macOS never let the helper start, so no tool ran, not even Codex's own shell, and Codex logged `gRPC code-mode host timed out waiting for session opening response`. The workaround makes Codex call tools without the helper. Codex picks the mode from its model catalog, the list of models and their settings, where the key `tool_mode` asks for the helper. The workaround gives Codex a catalog file whose model has no `tool_mode`. You need it only if your own Codex prints that error on the stderr of `codex exec`, and its tools time out. The paragraph "A session that calls the tools" of [docs/harnesses.md](docs/harnesses.md#codex) gives the command line.

Not proven: a session with Codex's default settings on a machine where the helper starts.

### Cursor

```console
$ super-skills init cursor
wrote .cursor/mcp.json
wrote .cursor/super-skills/.gitignore
Steps that init does not take:
  Cursor loads a project server only once it is approved: run `cursor-agent mcp enable super-skills` here, or approve it in Cursor. A headless `cursor-agent -p` run rejects each MCP call that is not allowed: add "Mcp(super-skills:*)" to permissions.allow in .cursor/cli.json or ~/.cursor/cli-config.json.
  To register the server for your user instead, in every project: copy the super-skills entry of .cursor/mcp.json into ~/.cursor/mcp.json
```

Cursor has no command that registers a server for the user, so that step is done by hand.

What is proven with the Cursor CLI 2026.04.08: `cursor-agent mcp list` reads `.cursor/mcp.json` and shows `super-skills: not loaded (needs approval)`. After `cursor-agent mcp enable super-skills`, `cursor-agent mcp list-tools super-skills` lists the four tools. A headless `cursor-agent -p` session that calls them is not proven, because the test machine had no signed-in Cursor account:

```console
cursor-agent -p "Search the super-skills MCP server for a Rust build task and print the names of the skills found." \
  --approve-mcps --trust --output-format json
```

That command needs the allow rule `Mcp(super-skills:*)` that the step above names.

## The four tools, in one flow

| Tool | What it does |
| --- | --- |
| `head` | Answers the library's `version`, its number of skills and its `engine`. With `include`, it adds the vocabulary, the skill names, the folders left out, and the tree of categories. |
| `search` | Takes one request form for each task and answers the skills that fit, in ranked order. |
| `describe` | Answers the detail of the named skills and their files, and no text of a skill. |
| `ingest` | Copies the chosen files into the store and answers the folder `dir` that holds them. |

An orchestrator calls `search`, then `describe`, then `ingest`, then reads the files. The examples below run each tool with `super-skills call`. Each answer is real; `…` marks each cut.

**1. Search** with one request form for the task. `facts` holds what is true of the task. `activity` takes one term of the vocabulary, the fixed set of terms that the search knows (see [below](#the-hierarchy-and-the-vocabulary)).

```console
$ echo '{"requests":[{"id":"t1","facts":{"writes_code":true,"languages":["rust"]},"activity":"build"}]}' \
    | super-skills call search
{"index_version":"sha256:6482e1c2f2fac9fab1d4ac038f0515a6fb64d1d29da957b98ee9c8fe794f5d3a","results":[{"request":"t1","items":[
  {"skill":"code-essentials",…,"tier":"A","why":"rule: writes_code=true",…,"files":[{"path":"rust.md","role":"language","language":"rust",…}],"open_when":[…]},
  {"skill":"code-tdd",…,"tier":"B","why":"declared: activity build; scope met",…,"files":[{"path":"rust.md","role":"language","language":"rust",…}],"open_when":[{"file":"deep-modules.md","when":"you look for deep modules while you plan"},…]}],
  "more":0,"cursor":null,"gaps":[],"unrecognised":[],"dropped":[]}]}
```

The tier says which lookup found the skill. Tier A matched the facts that the skill claims (`code-essentials` claims `writes_code`). Tier B matched a term that the skill claims (`code-tdd` claims the activity `build`). Tier C is a keyword match on `needs`, an optional field of the form that holds up to 3 phrases in the task's own words. Each tier C item carries a `confirm` question, which the caller answers yes or no before it uses the skill. `index_version` is the same value as the `version` of the other tools. `open_when` lists the files and skills that a worker opens only in the case that `when` names.

**2. Describe** a candidate to decide which of its files the worker needs.

```console
$ echo '{"skills":["code-tdd"]}' | super-skills call describe
{"version":"sha256:6482e1c2…","skills":[{"skill":"code-tdd","library":"super-skills","url":"skill://super-skills/testing/code-tdd/SKILL.md",
  "description":"This skill gives test-driven development with a red-green-refactor loop.",…,"words":751,"files":[
  {"path":"deep-modules.md","role":"topic","when":"you look for deep modules while you plan","words":102,…},…,
  {"path":"rust.md","role":"language","language":"rust","words":34,…},…]}],"more":[]}
```

**3. Ingest** the chosen files. `root` is the absolute path of the project. `version` binds the call to the search: if the library changed since, `ingest` refuses with `changed`.

```console
$ echo '{"root":"/path/to/project","version":"sha256:6482e1c2f2fac9fab1d4ac038f0515a6fb64d1d29da957b98ee9c8fe794f5d3a","items":[{"skill":"code-tdd","file":"SKILL.md"},{"skill":"code-tdd","file":"rust.md"}]}' \
    | super-skills call ingest
{"version":"sha256:6482e1c2…","dir":"/path/to/project/.super-skills/6482e1c2f2fa","files":[
  {"skill":"code-tdd","file":"SKILL.md","sha256":"ef5c4297…"},
  {"skill":"code-tdd","file":"rust.md","sha256":"3fbd5cf0…"}]}
```

`call` uses the default store `.super-skills`; under a harness, the server uses the store that `init` set. One call copies at most 50 files. `ingest` only adds: a file that is there with other bytes refuses the whole call with `store_changed`.

**4. Read** a file under `dir`, or give its path to the worker.

```console
$ head -3 /path/to/project/.super-skills/6482e1c2f2fa/code-tdd/rust.md
# Test-Driven Development: Rust

Rust form of rules in `code-tdd/SKILL.md` and its topic files.
```

A skill file names another file as `<skill>/<file>.md`, which is a path from `dir`.

A refusal is the JSON `{"code": "...", "message": "..."}`: `call` prints it and exits 1, and the server marks the result `isError`. [docs/mcp.md](docs/mcp.md) lists each code and what the caller does.

## The hierarchy and the vocabulary

The hierarchy has four levels: library, category, skill, file. The embedded library is named `super-skills`. `head` with `include: ["tree"]` lists its 8 categories and their skills:

```console
$ echo '{"include":["tree"]}' | super-skills call head
{…,"skills":32,…,"tree":{"agent-instructions":["agent-orchestration","agent-prompting","communicate-clearly","simplify","skill-language"],"code-health":[…],"coding-standards":[…],"design":[…],"diagrams":["mermaid-diagrams"],"performance":["code-latency"],"review":["codex-adversarial-review","pr-review"],"testing":["code-bdd","code-tdd",…]}}
```

A file other than `SKILL.md` has one of three roles: `topic` (one subject), `language` (the text for one programming language) or `code` (the code examples of a topic file, in one language). Each skill and file has a `url` label such as `skill://super-skills/testing/code-tdd/SKILL.md`; no tool takes it as input.

The vocabulary is the fixed set of terms that a skill header and a request form may use. Version 2 holds 4 kinds, 8 categories, 6 facts (such as `writes_code` and `languages`), 3 scope keys, 8 activities (such as `build` and `fix`), 13 touches (parts of the work, such as `retry` and `dependencies`), 2 qualities (`latency` and `readability`), 8 artefacts (such as `unit-test` and `plan`) and 24 languages. `head` with `include: ["vocabulary"]` lists every term with its meaning. [docs/search.md](docs/search.md) explains the header, the request form and the three lookups.

## The language rule

A file with a language goes only to a task in that language. A skill's `SKILL.md` holds the rules that are true in every language, and the text for one language sits beside it in a language file, such as `code-tdd/rust.md`.

The search above named `rust`, so each item carries its `rust.md`. When an `open_when` item names a skill and no file, the search follows it with one item for each language file of that skill in the form's languages: `code-essentials` lists `code-ergonomics`, then its two Rust files `examples.md` and `rust.md`.

The library holds language text for Rust and TypeScript only. A form with another language gets no language file and, when `writes_code` is true, one gap line for that language:

```console
$ echo '{"requests":[{"id":"t2","facts":{"writes_code":true,"languages":["python"]},"activity":"build"}]}' \
    | super-skills call search
{…,"items":[{"skill":"code-essentials",…},{"skill":"code-tdd",…}],…,"gaps":[{"need":"languages:python","reason":"no skill claims the language python"}],…}
```

## Serve your own skills

Check your folder of skill folders first. Each skill must print `ok`. Here `my-skills` holds one skill, `py-unit-tests`, the example of [docs/search.md](docs/search.md):

```console
$ super-skills check my-skills
ok my-skills/py-unit-tests
```

`check` also runs the intent check: each phrase of a skill's `intents` (3 to 5 requests that the skill answers) must find that skill in the top five of a keyword search among your skills and the embedded ones. [docs/search.md](docs/search.md) gives the header format and every rule.

Then serve the folder with `--library`. Both `mcp` and `call` take the same three options:

| Option | What it does |
| --- | --- |
| `--library <folder>` | Serves a folder of skill folders. Give it more than once for several folders. A skill of an earlier folder hides a skill of the same name in every later one. The embedded library comes last. |
| `--only` | Leaves the embedded library out. It needs a `--library`. |
| `--store <dir>` | Sets where `ingest` writes, relative to the `root` of each call. Left out, `.super-skills`. |

```console
$ echo '{}' | super-skills call head --library my-skills
{"protocol":"skills/2","library":"my-skills","version":"sha256:85448d31…","skills":30,"vocabulary":"2","engine":"super-skills/0.1.0 sqlite/3.54.1"}
```

The `library` of a skill is the base name of its folder. To serve the folder in a harness, add `"--library"` and the folder's absolute path to the `args` of the `super-skills` entry in the file that `init` wrote. Running `init` again replaces that entry whole and drops the option.

## Determinism

The same `version`, the same `engine` and the same request give the same bytes on one platform.

- `version` is a hash of every served file and the vocabulary version. It changes when a file changes, and not otherwise.
- `engine` names the crate version and the SQLite version. SQLite is built into the binary at a pinned version, and `Cargo.lock` ships with the crate.
- Lookups A and B use no scores and read no statistics of the library. So adding skills does not change what they find.
- Lookup C ranks keyword hits with bm25, a score that weighs a word by how many skills hold it. So it reads statistics of the library, and adding a skill can change its scores. That is why each tier C item carries a `confirm` question and never stands before a tier A or B item.
- Not proven: that two processor types, such as x86-64 and ARM, give the same order of keyword hits.

## Not built, and why

- A `get` tool that answers the text of a skill: `ingest` covers it, and keeps the text out of the orchestrator's context.
- Facts that the server reads from the repo: no shipped skill claims one. A form still takes `repo_has` and `repo_dependencies` from the caller.
- A user-scope registration written by `init`: each harness has its own command for it, and `init` prints that command.
- A keyword scorer that uses no statistics of the library: it must first be measured on the gate fixtures of super-rex, the labelled tasks with which super-rex measures its search.
- Rules for Python, Go, C# and other languages: the owner of this project directs that text.
- A placement function with a cap: it stays with each orchestrator. Every item carries `tier`, `placement` and `confirm` for it. `placement` is `full` (the whole `SKILL.md` goes into the worker's prompt) or `open-when` (the worker reads it only in its case).
- Hosted libraries, follow and pin, `--listed`, `--name`, `last-version` and the rule table of super-rex: they are the work of an orchestrator, and `super-skills` serves the embedded library and local folders (`--library`). Rule D13 of [docs/design.md](docs/design.md) gives the same reason.
- Publishing the crate: the owner publishes.

## For the library's maintainer

These scripts are tools of the library's maintainer, who keeps the library true to its source in super-rex. A user of `super-skills` never needs them.

- `scripts/check-library-map.sh <super-rex path>` needs a checkout of super-rex on disk. It fails when a heading of an original skill file has no row in [docs/library-map.md](docs/library-map.md).
- `scripts/check-spans.sh` needs only `bash`. It fails when a span `<skill>/<file>.md` in `library/` names no file and the map does not keep it.
- `tests/fixtures/rex-0.18.0/record.sh` needs `rex` 0.18.0, the command of super-rex, and `jq` 1.7 on `PATH`. It records the answers of rex over a frozen copy of its library, which a test of this repo compares with the answers of `super-skills`.

## Documents

- [docs/harnesses.md](docs/harnesses.md): the setup of each harness, with sources.
- [docs/mcp.md](docs/mcp.md): the server, the four tools, the refusal codes and the store.
- [docs/search.md](docs/search.md): the skill header, `check`, the request form and the order of an answer.
- [docs/library-map.md](docs/library-map.md): how the skills of super-rex became this library.
- [docs/design.md](docs/design.md): the design contract.
- [CHANGELOG.md](CHANGELOG.md): the changes of each version.

MIT licensed: see [LICENSE](LICENSE).
