# super-skills

`super-skills` serves a library of 27 skills for coding agents over MCP, and finds the skills for a task with a deterministic search. You install one binary with `cargo`, run `super-skills init` in a project, and an agent in Claude Code or Antigravity can then search the library, choose skills, and copy their files into the project. `init` also sets up Codex and Cursor. A Codex session called the tools with Codex's default settings on one Mac; on the test machine it needed a workaround for a fault of Codex itself (see [Codex](#codex)).

A skill is a folder of plain Markdown files: a `SKILL.md`, and often files on one topic or for one programming language. The library is embedded in the binary, so the install needs no other file.

## Who calls it

The caller is an orchestrator: a program or an agent that plans a job, searches the library once for each task, chooses skills, and gives each worker agent the paths of the files it needs.

A skill reaches an agent only that way. The server offers MCP tools and nothing else, and it copies files into a folder that no harness scans. So no harness lists these skills as its own, and an agent reads a skill file only when an orchestrator gives it the path.

## Install

```console
cargo install super-skills --locked
```

The build compiles SQLite from its C source, because the keyword search runs on FTS5, the full-text search of SQLite. So it needs a C compiler (`cc`, `gcc` or `clang`) and Rust 1.89 or later. From a clone of this repo, `cargo install --path . --locked` installs the same binary.

It is tested on Linux, in CI, and on macOS. It is not tested on Windows, and its own tests do not build there.

A harness starts the server by the name `super-skills`, so the binary must be on the `PATH` of the harness. Check with `command -v super-skills` in the shell where you start the harness.

The binary has six commands:

| Command | What it does |
| --- | --- |
| `super-skills mcp` | Serves the four tools over MCP on stdio. The harness starts it. |
| `super-skills call <tool>` | Runs one tool from a shell: JSON arguments on stdin, one JSON line on stdout. It prints the same text that the server answers. |
| `super-skills init [claude\|codex\|agy\|cursor]` | Registers the server in one project for one harness, or for all four when no harness is named. |
| `super-skills list [--layer <layer>]...` | Prints the name, layer and short description of every skill, one line each. `--layer atom` or `molecule` prints only the skills of that layer, and may be repeated. |
| `super-skills add <skill>... [--for <harness>]... [--with-links]` | Copies whole skills into the project's skills folder of each harness, so the harness lists them as skills of its own. `--with-links` also copies every skill that they link to. |
| `super-skills check <folder>` | Checks a folder of skills. |

`mcp`, `call`, `list` and `add` also take `--library <folder>` and `--only`, to serve your own skills (see [Serve your own skills](#serve-your-own-skills)). `mcp` and `call` also take `--store <dir>`. `init` and `add` take `--dry-run`, which writes nothing. Each command has `--help`, and the binary has `--version`.

## Add a skill to your project by name

`list` and `add` are for a person who already knows the skill they want and does not need an orchestrator. `list` prints every skill with its layer:

```console
$ super-skills list
agent-orchestration-kit  molecule  How to orchestrate agent work from evidence: pick pattern, venue, …
agent-prompt-validation  atom      Turns a prompt into a temporary validation file: what good looks like, …
agent-skill-language     atom      Language for skills, prompts, and agent instructions: …
…
```

The layer says if a skill is built from other skills. A skill links to another skill when its header names that skill in `metadata.requires`, or in the `skill` of an `metadata.open_when` item. A name in `replaces` is not a link, and the text of a skill names only skills that its header links to (rule B6 of `check`).

- An **atom** links to no skill, such as `test-tdd`.
- A **molecule** links to at most 3 skills, each an atom, such as `test-bdd-kit`. The name of a molecule ends in `-kit`.

`check` (rule M15) keeps every skill an atom or a molecule. In a folder of skills that fails it, `list` shows a third layer, `organism`: a skill that links to a skill that is not an atom.

`list --layer atom` prints only the atoms; `--layer` may be repeated.

`add` copies every file of each named skill into `<folder>/<skill>/`, relative to the current folder:

```console
$ super-skills add test-tdd code-comments
added .claude/skills/test-tdd
added .agents/skills/test-tdd
added .claude/skills/code-comments
added .agents/skills/code-comments
```

With no `--for`, it writes `.claude/skills`, which Claude Code reads, and `.agents/skills`, which Codex, Antigravity and Cursor read. `--for <harness>` picks the folder of one harness and may be repeated: `claude` is `.claude/skills`, `codex` and `agy` are `.agents/skills`, and `cursor` is `.cursor/skills`. Cursor also reads `.claude/skills`, so with no `--for` it may list a skill twice; `--for cursor` alone avoids that. Not proven in a live Cursor session.

`add` copies only the skills that you name. With `--with-links`, it also copies each skill that they link to, so a molecule arrives with all its parts:

```console
$ super-skills add test-bdd-kit --for claude --with-links
added .claude/skills/test-bdd-kit
added .claude/skills/code-failure-policy
added .claude/skills/test-kinds
added .claude/skills/test-tdd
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

A headless `claude -p` run needs no approval. This run, with Claude Code 2.1.337, printed `code-essentials-kit` and `test-tdd`:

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

This run, with agy 1.5.16, called `search` twice and printed `code-essentials-kit` and `test-tdd`:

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

What is proven with codex-cli 0.171.0: after the trust step, `codex mcp list` shows `super-skills` as `enabled`. With codex-cli 0.180.0 on a second Mac, a `codex exec` session in a project trusted by those lines read the file that `init codex` wrote and called `search`.

On the test machine, the Mac on which these runs were made, a `codex exec` session called `search` and named `code-essentials-kit`, a skill of the library, but only with a workaround. With its default settings, Codex runs every tool call through a helper program, `codex-code-mode-host`. On that machine macOS never let the helper start, so no tool ran, not even Codex's own shell, and Codex logged `gRPC code-mode host timed out waiting for session opening response`. The workaround makes Codex call tools without the helper. Codex picks the mode from its model catalog, the list of models and their settings, where the key `tool_mode` asks for the helper. The workaround gives Codex a catalog file whose model has no `tool_mode`. You need it only if your own Codex prints that error on the stderr of `codex exec`, and its tools time out. The paragraph "A session that calls the tools" of [docs/harnesses.md](docs/harnesses.md#codex) gives the command line.

On a second Mac, where the helper starts, no workaround was needed: with codex-cli 0.180.0 and Codex's default settings, a `codex exec` session called `search` and named `code-essentials-kit`, `test-bdd-kit` and `test-tdd`. That run used a binary built from this repo, not one installed by `cargo install`.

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
| `head` | Answers the library's `version`, its number of skills and its `engine`. With `include`, it adds the vocabulary, the skill names, the folders left out, and the tree of categories with each skill's layer, card and any role it claims. |
| `search` | Takes one request form for each task and answers the skills that fit, in ranked order, each with its `path`, `layer`, `links` and the files that fit the task. |
| `describe` | Optional. Answers the full detail of the named skills and their files, and no text of a skill. |
| `ingest` | Copies the chosen files into the store and answers the absolute `path` of each. |

An orchestrator calls `search`, then `ingest`, then reads the files; `describe` is there when a search item does not say enough. The smallest search is `{"requests":[{"id":"t","needs":["error messages"]}]}`. The examples below run each tool with `super-skills call`. Each answer is real; `…` marks each cut.

**1. Search** with one request form for the task. `facts` holds what is true of the task. `activity` takes one term of the vocabulary, the fixed set of terms that the search knows (see [below](#the-hierarchy-and-the-vocabulary)).

```console
$ echo '{"requests":[{"id":"t1","facts":{"writes_code":true,"languages":["rust"]},"activity":"build"}]}' \
    | super-skills call search
{"index_version":"sha256:…","results":[{"request":"t1","items":[
  {"skill":"code-essentials-kit","library":"super-skills","path":"code-essentials-kit/SKILL.md","layer":"molecule","links":[…],…,"tier":"A","why":"rule: writes_code=true",…,"files":[{"path":"rust.md","role":"language","language":"rust",…}],"open_when":[…]},
  {"skill":"test-bdd-kit","library":"super-skills","path":"test-bdd-kit/SKILL.md","layer":"molecule","links":[…],…,"tier":"B","why":"declared: activity build; scope met",…,"files":[{"path":"rust.md","role":"language","language":"rust",…}],"open_when":[…]},
  {"skill":"test-tdd","library":"super-skills","path":"test-tdd/SKILL.md","layer":"atom","links":[],…,"tier":"B","why":"declared: activity build; scope met",…,"files":[{"path":"rust.md","role":"language","language":"rust",…}],"open_when":[{"file":"deep-modules.md","when":"you look for deep modules while you plan"},…]}],
  "more":0,"cursor":null,"gaps":[],"unrecognised":[],"dropped":[]}]}
```

The tier says which lookup found the skill. Tier A matched the facts that the skill claims (`code-essentials-kit` claims `writes_code`). Tier B matched a term that the skill claims (`test-tdd` claims the activity `build`). Tier C is a keyword match on `needs`, an optional field of the form that holds up to 3 phrases in the task's own words. Each phrase or vocabulary term can have up to 30 words. Each tier C item carries a `confirm` question, which the caller answers yes or no before it uses the skill. `index_version` is the same value as the `version` of the other tools. `open_when` lists the files and skills that a worker opens only in the case that `when` names.

**2. Describe**, if you need to, a candidate to see every file it has.

```console
$ echo '{"skills":["test-tdd"]}' | super-skills call describe
{"version":"sha256:…","skills":[{"skill":"test-tdd","library":"super-skills","path":"test-tdd/SKILL.md",
  "description":"Test-driven development: one failing test, minimal code, refactor, one behavior at a time through public interfaces.",…,"layer":"atom","links":[],"words":805,"files":[
  {"path":"deep-modules.md","role":"topic","when":"you look for deep modules while you plan","words":64,…},…,
  {"path":"rust.md","role":"language","language":"rust","words":34,…},…]}],"more":[]}
```

**3. Ingest** the chosen files. `root` is the absolute path of the project. An item names one `file`, or no file for every file of the skill, or `languages` for every file but those of other languages. `version` binds the call to the search: if the library changed since, `ingest` refuses with `changed`.

```console
$ echo '{"root":"/path/to/project","version":"sha256:<the index_version of the search>","items":[{"skill":"test-tdd","file":"SKILL.md"},{"skill":"test-tdd","file":"rust.md"}]}' \
    | super-skills call ingest
{"version":"sha256:…","dir":"/path/to/project/.super-skills/<12 hex digits>","files":[
  {"skill":"test-tdd","file":"SKILL.md","path":"/path/to/project/.super-skills/<12 hex digits>/test-tdd/SKILL.md"},
  {"skill":"test-tdd","file":"rust.md","path":"/path/to/project/.super-skills/<12 hex digits>/test-tdd/rust.md"}]}
```

`call` uses the default store `.super-skills`; under a harness, the server uses the store that `init` set. One answer is at most 10,000 bytes, about 50 files; a call over it is refused, and the message says how many files fit. `ingest` only adds: a file that is there with other bytes refuses the whole call with `store_changed`. No answer holds a sha256 unless the call sets `keep_hashes: true`.

**4. Read** each `path`, or give it to the worker.

```console
$ head -3 /path/to/project/.super-skills/<12 hex digits>/test-tdd/rust.md
# Test-Driven Development: Rust

Rust form of rules in `test-tdd/SKILL.md` and its topic files.
```

A skill file names another file as `<skill>/<file>.md`, which is a path from `dir`.

A refusal is the JSON `{"code": "...", "message": "..."}`: `call` prints it and exits 1, and the server marks the result `isError`. A skill name that no library holds is refused with the nearest served names. `super-skills call --help` lists the tools with an example of each. [docs/mcp.md](docs/mcp.md) lists each code and what the caller does.

## The hierarchy and the vocabulary

The hierarchy has four levels: library, category, skill, file. The embedded library is named `super-skills`. `head` with `include: ["tree"]` lists its 10 categories and their skills, each with its layer and card:

```console
$ echo '{"include":["tree"]}' | super-skills call head
{…,"skills":27,…,"tree":{"agent-instructions":[{"skill":"agent-orchestration-kit","layer":"molecule","card":"…"},…],"code-health":[…],"coding-standards":[…],"design":[…],"diagrams":[…],"performance":[…],"review":[…],"testing":[…],"version-control":[…],"writing":[{"skill":"write-clearly","layer":"atom","card":"…"}]}}
```

The name of a skill starts with the prefix of its category: `agent-`, `audit-` (code-health), `code-` (coding-standards), `design-`, `diagram-`, `git-` (version-control), `perf-`, `review-`, `test-` and `write-`.

A file other than `SKILL.md` has one of three roles: `topic` (one subject), `language` (the text for one programming language) or `code` (the code examples of a topic file in one language). A topic may have code in many languages side by side, such as `measure-rust.md`, `measure-go.md` and `python/measure.md` beside `measure.md`. A search item names its skill by `path`, such as `test-tdd/SKILL.md`, the path of its entry file under the store folder that `ingest` answers.

The vocabulary is the fixed set of terms that a skill header and a request form may use. Version 4 holds 4 kinds, 10 categories, 6 facts (such as `writes_code` and `languages`), 3 scope keys, 8 activities (such as `build` and `fix`), 13 touches (parts of the work, such as `retry` and `dependencies`), 2 qualities (`latency` and `readability`), 8 artefacts (such as `unit-test` and `plan`) and 24 languages. `head` with `include: ["vocabulary"]` lists every term with its meaning. [docs/search.md](docs/search.md) explains the header, the request form and the three lookups.

## The language rule

A file with a language goes only to a task in that language. A skill's `SKILL.md` holds the rules that are true in every language, and the text for one language sits beside it in a language file, such as `test-tdd/rust.md`.

The search above named `rust`, so each item carries its `rust.md`. When an `open_when` item names a skill and no file, the search follows it with one item for each language file of that skill in the form's languages: `code-essentials-kit` lists each atom it links to, then that atom's Rust files.

The library holds language text for Rust and TypeScript only. A form with another language gets no language file and, when `writes_code` is true, one gap line for that language:

```console
$ echo '{"requests":[{"id":"t2","facts":{"writes_code":true,"languages":["python"]},"activity":"build"}]}' \
    | super-skills call search
{…,"items":[{"skill":"code-essentials-kit",…},{"skill":"test-bdd-kit",…},{"skill":"test-tdd",…}],…,"gaps":[{"need":"languages:python","reason":"no skill claims the language python"}],…}
```

## Serve your own skills

Check your folder of skill folders first. Each skill must print `ok`. Here `my-skills` holds one skill, `py-unit-tests`, the example of [docs/search.md](docs/search.md):

```console
$ super-skills check my-skills
ok my-skills/py-unit-tests
```

`check` also tests each of a skill's 3 to 5 `intents` as a keyword search. Each phrase must fit the 30-word limit and return the skill among the top five results over your skills and the embedded library. [docs/search.md](docs/search.md) gives the header format and every rule.

Then serve the folder with `--library`. Both `mcp` and `call` take the same three options:

| Option | What it does |
| --- | --- |
| `--library <folder>` | Serves a folder of skill folders. Give it more than once for several folders. A skill of an earlier folder hides a skill of the same name in every later one. The embedded library comes last. |
| `--only` | Leaves the embedded library out. It needs a `--library`. |
| `--store <dir>` | Sets where `ingest` writes, relative to the `root` of each call. Left out, `.super-skills`. |

```console
$ echo '{}' | super-skills call head --library my-skills
{"protocol":"skills/2","library":"my-skills","version":"sha256:…","skills":28,"vocabulary":"4","engine":"super-skills/0.6.0 sqlite/3.54.1"}
```

The `library` of a skill is the base name of its folder. To serve the folder in a harness, add `"--library"` and the folder's absolute path to the `args` of the `super-skills` entry in the file that `init` wrote. Running `init` again replaces that entry whole and drops the option.

## Determinism

On one platform, the same request, `version` and `engine` give the same search answer byte for byte when the libraries and their order are unchanged. The file hash omits library names, priority and hidden copies. Priority can change the order of declared matches. A hidden copy can change `dropped` and how many items fit on a page, but it cannot change the keyword scores.

- `version` is a hash of every served file and the vocabulary version. It changes when a served file or the vocabulary version changes.
- `engine` names the crate version and the SQLite version. SQLite is built into the binary at a pinned version, and `Cargo.lock` ships with the crate.
- Lookups A and B use no scores and read no statistics of the library. An unrelated skill cannot change the rank of a declared match.
- Lookup C ranks keyword hits with bm25, a score that weighs a word by how many skills hold it. So it reads statistics of the library, and adding a skill can change its scores. That is why each tier C item carries a `confirm` question and never stands before a tier A or B item.
- Two processor types: CI gives every answer of `tests/e2e/recorded`, byte for byte, on arm64 and on x86-64. That is checked for those answers and not proven for every request.

## Not built, and why

- A `get` tool that answers the text of a skill: `ingest` covers it, and keeps the text out of the orchestrator's context.
- Facts that the server reads from the repo: no shipped skill claims one. A form still takes `repo_has` and `repo_dependencies` from the caller.
- A user-scope registration written by `init`: each harness has its own command for it, and `init` prints that command.
- A keyword scorer that uses no statistics of the library: it must first be measured on a set of labelled tasks.
- One form for a word of the keyword search, so that `test` finds `tests`: a need matches a word as the skill writes it. Treating singular and plural as one word was measured: 5 more of 91 file titles found their skill, and needs that fit no skill got about a sixth more skills back.
- Rules for Python, Go, C# and other languages: the owner of this project directs that text.
- A placement function with a cap: it stays with each orchestrator. Every item carries `tier`, `placement` and `confirm` for it. `placement` is `full` (the whole `SKILL.md` goes into the worker's prompt) or `open-when` (the worker reads it only in its case).
- Hosted libraries, follow and pin, and a rule table: they are the work of an orchestrator, and `super-skills` serves the embedded library and local folders (`--library`). Rule D13 of [docs/design.md](docs/design.md) gives the same reason.
- Publishing the crate: the owner publishes.

## For the library's maintainer

This script is a tool of the library's maintainer. A user of `super-skills` never needs it.

- `scripts/check-spans.sh` needs only `bash`. It fails when a span `<skill>/<file>.md` in `library/` names no file and [docs/library-map.md](docs/library-map.md) does not keep it.

## Documents

- [docs/harnesses.md](docs/harnesses.md): the setup of each harness, with sources.
- [docs/mcp.md](docs/mcp.md): the server, the four tools, the refusal codes and the store.
- [docs/search.md](docs/search.md): the skill header, `check`, the request form and the order of an answer.
- [docs/library-map.md](docs/library-map.md): the skills of the library, by category and layer.
- [docs/design.md](docs/design.md): the design contract.
- [CHANGELOG.md](CHANGELOG.md): the changes of each version.

MIT licensed: see [LICENSE](LICENSE).
