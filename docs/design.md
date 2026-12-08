# super-skills: the design contract

This file is the contract between the jobs that build `super-skills`. Each rule has a number. A job that cannot keep a rule stops and reports; it does not bend the rule.

## What super-skills is

`super-skills` is the skill library engine of super-rex 0.18.0, moved into its own crate with the skill library embedded. One small MCP server serves it to any agent harness, and one `init` command sets a project up for a harness.

Its callers are orchestration layers: programs like super-rex that plan a job, search the library once for each task, choose skills, and give each worker the files it needs. A skill here is a set of plain Markdown files. No harness lists them as skills of its own, and no agent sees them unless an orchestrator hands it a path.

The principles that decide a doubt, in this order:

1. The match comes first. How a skill is matched to a problem must be deterministic, and the MCP server and the search are the most important parts.
2. Complexity is the enemy, and the result must still work exceptionally well. Each added concept, flag, file or mode needs a reason.
3. No caller loads the library as skills of its harness. A skill reaches an agent only as a file that an orchestrator chose.
4. The categorisation of super-rex is kept, and the files are tied to no single harness.
5. The callers are orchestration layers, built to work with this library.

## D1. Move, do not rewrite

The engine is `src/commands/skills/**` of super-rex 0.18.0 (7,430 lines of Rust), carried over file by file, with its tests, into `src/search/`, `src/check/`, `src/library/` and `src/vocabulary/`.

The proof is the differential test. The frozen fixture `tests/fixtures/rex-0.18.0/` holds a byte copy of super-rex `plugin/library` as `library/` and of `plugin/vocab/terms.json` as `vocab/terms.json`. Served alone (`--only --library tests/fixtures/rex-0.18.0/library`), every answer of `head` and `search` equals, as a JSON value, the answer recorded from `rex skills serve --library <fixture>/library` of rex 0.18.0, with `version`, `index_version` and each cursor included, once the fields `engine`, `url` and `protocol` are set aside. Any other difference is a defect, or one line of `tests/fixtures/rex-0.18.0/DELTAS.md` with its reason. Each named change of this contract is chosen so that it shows no difference over the frozen fixture.

## D2. One workspace, two crates

- Root package `super-skills`: library crate `super_skills` and binary `super-skills`. The library crate promises one function, `run`, which runs one command line and returns its exit code, and the binary only calls it, so the six commands (D10) are the one contract of the package. Every module of the crate is private, so the compiler holds the whole public surface: `run` alone. A test that reads the inside of a module is a unit test inside `src/`; every other test reaches the crate through the binary. The skill library (`library/`) and the vocabulary (`vocab/`) are embedded in the binary, so `cargo install super-skills` needs no other file.
- Member `client/`: crate `super-skills-client`, `publish = false`. It starts the real `super-skills mcp` binary as a child process and speaks MCP to it over stdio, as an end user's harness does. The end-to-end tests of the server go through it, and `tests/e2e/recorded.rs` also runs the `call` door. Tests that start the binary sit in `tests/` of the root package, where Cargo gives the path of the binary, and use the client as a path dev-dependency.

## D3. One function, two doors

`tool(served, name, arguments) -> answer | {code, message}` is the whole server, where `served` is the libraries that a door opens once from its options.

- `super-skills mcp` wraps it in an MCP server over stdio, built on the `rmcp` crate.
- `super-skills call <tool>` wraps it in stdin and stdout: the JSON arguments on stdin, one JSON line on stdout. Exit 0 with the answer; exit 1 with the `{code, message}` line on stdout; exit 2 for wrong use of the command.

Both doors take the same three options and no other:

- `--library <folder>`: a folder of skill folders. Many, in order. A skill of an earlier folder hides the skill of that name in every later one, as a whole skill. The embedded library comes last.
- `--only`: leave the embedded library out.
- `--store <dir>`: where `ingest` writes, relative to the `root` of each call. Left out, `.super-skills`.

`library` of an item is `super-skills` for the embedded library and the base name of the folder for a folder.

## D4. Four tools, each with one job and one answer form

| Tool | Takes | Answers |
| --- | --- | --- |
| `head` | `include`: any of `vocabulary`, `names`, `skipped`, `tree` | `protocol` (`skills/2`), `library`, `version`, `skills`, `vocabulary`, `engine`; then what `include` asks for. `tree` is each category with the names of its skills. |
| `search` | The arguments of rex, unchanged: `requests` (one form for each task), `limit`, `cursor`, `kinds`, `categories`, `token_budget`, `keep_hashes` | As rex. Each item gains one `url`, added after the size limit, so that no page changes. |
| `describe` | `skills`: 1 or more names | The detail of each skill, in the order asked, and no text of a skill: library, `url`, description, when_to_use, kind, category, claims, scope, not_when, intents, placement, relations, `layer` and `links`, the sha256 and word count of `SKILL.md`, and each file with path, role, language, `when`, words and sha256. It stops before 10,000 bytes, after at least one skill, and lists the rest under `more`. |
| `ingest` | `root` (required: the absolute path of the project or worktree), `items` of `{skill, file?}` (no `file` = every file of the skill), `version?` | It copies each file into the store (D8) and answers `version`, `dir` and `{skill, file, sha256}` for each file. At most 50 files in one call. |

Rules for all four:

1. An answer is one JSON text block. No `structuredContent`.
2. A refusal is a result with `isError: true` and the text `{"code": "...", "message": "..."}`. Codes: `not_found`, `bad_cursor`, `stale_cursor`, `bad_arguments`, `unreadable`, `search_failed`, `changed`, `store_changed`, `unwritable`, and `unknown_tool` at the `call` door.
3. The server offers no MCP prompts, no MCP resources, and not the MCP Skills extension. With any of them a harness would list the library's skills by itself.
4. Annotations: `head`, `search`, `describe` are read-only, idempotent, closed world. `ingest` is not read-only, not destructive, idempotent, closed world. A headless run can then call each tool with no approval.
5. Sizes: `tools/list` is at most 6,000 bytes. `ingest` answers at most 10,000 bytes, and `describe` too, except one skill whose detail alone is larger. `head` does not bound its answer; over the embedded library it stays under 10,000 bytes. `search`: each form costs at most 2.5 bytes for each token of its `token_budget` (25,000 bytes at the default budget of 1000 tokens for each item of a page of 10), not counting the `url` of each item, which is added after the size limit, and except a page marked `over_budget`.
6. The server's `instructions` are a few sentences: search with one form for each task, describe, then ingest and read the paths. The description and schema of `search` teach the form: the schema declares every field of a form, and the descriptions name the terms of the vocabulary.
7. There is no `get`. A caller that wants text calls `ingest` and reads the file.

## D5. Hierarchy = the categorisation of super-rex, unchanged

- The hierarchy is library, category, skill, file (role `topic`, `language` or `code`, with its language), with kind, claims, scope, placement and the relations `requires`, `replaces`, `open_when`. The term set of vocabulary version 2 stays as it is: 4 kinds, 8 categories, the facts, 3 scope keys, 8 activities, 13 touches, 2 qualities, 8 artefacts, 24 languages.
- The vocabulary has one source, the binary (`vocab/terms.json` and `vocab/aliases.json` of this repo, embedded). A `vocab/terms.json` beside a served folder is not read, so what `head` shows is what the search uses. Its version stays `2` while the term set is unchanged. Only a meaning that names super-rex's mod is reworded.
- `url` is `skill://<library>/<category>/<skill>/SKILL.md`, or `skill://<library>/<skill>/SKILL.md` for a skill with no category. It is a label of the hierarchy that no tool takes as input. The `url` of a file is the same with the file's path in place of `SKILL.md`.
- On disk a library is flat: `<library>/<skill>/SKILL.md` and the skill's other files. The folder name is the skill's `name`.

## D6. Harness-neutral files

- A header may hold the keys `name`, `description`, `when_to_use`, `metadata`, and the keys of the Agent Skills format `license`, `compatibility`, `allowed-tools`. The shipped library uses only the first four.
- `check` keeps the rules of rex with these changes: rules H7 and H8 go, and H8 becomes the key list above; H4, H5 and H9 stay; rule B4 becomes: a span `<name>/<file>.md` whose `<name>` is a skill of the checked folder or of the embedded library must name a file that exists. The test for the prefix `rex-` and the list of harness folders go. No message names Claude Code, a SuperRex tool or a SuperRex folder.
- The text of a skill names no tool, folder or feature of one harness and none of SuperRex's mod. To send a reader to another file it says: read `<skill>/<file>.md`. That is a path from the folder `dir` that `ingest` answers.
- Text that is truly for one harness or one model family stays only when its `when` or `not_when` says so, and `docs/library-map.md` lists it.

## D7. Languages: one rule

A file with a `language` goes only to a task in that language.

- A ubiquitous skill has no `scope.languages`, and its `SKILL.md` holds only rules that are true in every language.
- Language text sits beside the rule it belongs to, as a language file of that skill (`{ path: rust.md, role: language, language: rust }`) or a code twin (`role: code`). Example: `code-error-writing/SKILL.md` is errors in any language; `code-error-writing/rust.md` is thiserror in a library and anyhow at the binary edge.
- The digest `code-essentials` holds a language file for each language that has text. It is what a code task gets at tier A by code.
- A rulebook that claims nothing keeps claiming nothing. Its `SKILL.md` names its language files in one router line.
- New in the engine: an `open_when` item that names a skill and no file is followed by one item for each language file of that skill whose language the form names, with the same `when`. It shows no difference over the frozen fixture, which has no language file.
- A whole skill is for one language only when all of it is.
- `BASE_LANGUAGE` goes. A language is covered when a served skill names it in `claims.facts.languages`, in `scope.languages`, or as the `language` of a file. Each requested language that is not covered, with `writes_code` true, gets the gap line of rex, unchanged.
- No rule is written for a language that super-rex's skills hold no text for.

## D8. The store

`ingest` writes `<root>/<store>/<first 12 hex digits of version>/<skill>/<file>`, and answers that folder as `dir`.

- The same path always holds the same bytes. Two jobs at once cannot change each other's files. There is no manifest file.
- `ingest` only adds. A file that is there with the same bytes is left. A file that is there with other bytes refuses the whole call with `store_changed`, and nothing is written. A `version` that is given and is not the library's refuses with `changed`.
- `ingest` makes the store, and a `.gitignore` in it that holds the one line `*`, when they are missing. It writes each file through a temp file and a rename. It refuses a path that leaves the store and never follows a link out of it. It removes nothing but its own temp file after a failed write: the store is a cache that a person may delete.
- `<store>` is never a folder that a harness scans: `.claude/super-skills` for Claude Code, `.agents/super-skills` for Codex and Antigravity, `.cursor/super-skills` for Cursor, `.super-skills` by default.

## D9. `super-skills init [claude|codex|agy|cursor]`

- It writes the project-scope registration that starts `super-skills mcp --store <store>`: `.mcp.json` for claude, `.codex/config.toml` for codex, `.agents/mcp_config.json` for agy, `.cursor/mcp.json` for cursor. With no harness it does this for all four, and decides every write before the first. It merges into a file that is there and keeps every other entry and key. It writes through a temp file and a rename. A file it cannot parse is left as it is, and the command exits 1 with one line. A second run changes no byte.
- It makes the store folder and its `.gitignore` (the one line `*`) when they are missing.
- It prints what it cannot do for the person: the trust or permission step of that harness, and how to register the server for the user, by the harness's own command or, for Cursor, which has none, by hand. It runs neither.
- `--dry-run` writes nothing and names each file.
- It writes no file under the home folder, no instruction file (`CLAUDE.md`, `AGENTS.md`, `GEMINI.md`) and nothing in a folder a harness scans.

## D10. The CLI is six commands

`mcp`, `call <tool>`, `init [harness]`, `list`, `add <skill>...`, `check <folder>`.

- A skill links to each other served skill that its header names in `metadata.requires` or in the `skill` of a `metadata.open_when` item. `replaces` and the text of a skill hold no link. A name goes to the skill that `describe` gives for it: the first library that holds the name wins. The layer of a skill follows from its links: an `atom` has none, a `molecule` links only to atoms, and an `organism` links to at least one skill that is not an atom. `src/search/` computes the links and the layers from the index once for each scan of the libraries, and `list`, `add` and `describe` read them from that scan.
- `list` prints each served skill in name order: its name, padded to the longest name, its layer, and its card, the description cut to 30 words. `--layer <atom|molecule|organism>` keeps only the skills of that layer, and may be repeated.
- `add` copies every file of each named skill into `<folder>/<skill>/` for the skills folder of each harness of `--for`, each folder once: `.claude/skills`, `.agents/skills` (codex and agy) or `.cursor/skills`. With no `--for` it writes `.claude/skills` and `.agents/skills`. It checks every folder before the first write: a folder that holds other files refuses the run unless `--force`, which replaces the folder whole. `--dry-run` writes nothing. `--with-links` adds, after the named skills, each skill that they link to, directly or through other skills, each once, and checks each of them before the first write too.
- `list` and `add` take `--library` and `--only` as `mcp` and `call` do, and read the libraries through the same `Served`, so they name the same skills.

## D11. The skills

The library holds 32 skills: the 25 of super-rex `plugin/library/`, `rex-pr-review`, `rex-simplify` and `rex-grill-me` of `plugin/skills/`, and `communicate-clearly`, `code-bdd`, `prompt-validation` and `agent-orchestration`, which were written for this library and have no original in super-rex. Each new name of a copied skill is the old name less `rex-`; another rename needs a reason in `docs/library-map.md`. Not copied: `orchestration-builder`, `orchestration-master`, `rex-deliver`, `rex-feedback`, `rex-rules`. They are the operating instructions of SuperRex's own mod and mean nothing outside it.

## D12. Determinism

The same `version`, the same `engine` and the same request give the same bytes on one platform.

- `version` is the hash of every served file and the vocabulary version, as in rex.
- `engine` is one string made of the crate version and the SQLite version that the binary holds.
- `rusqlite` and `rmcp` are pinned to exact versions, and `Cargo.lock` is committed and packaged.
- Lookups A and B read no statistics of the library. Lookup C (SQLite FTS5 with bm25) does; every tier C item carries a `confirm` question and none stands before a tier A or B item. `docs/search.md` says so.

## D13. Not built, each with its reason

- `get`: `ingest` covers it.
- Repo facts read by the server: no shipped skill claims one. A form still takes `repo_has` and `repo_dependencies` from the caller.
- A user-scope registration written by `init`: each harness has its own command for it.
- A user-scope `add`, into a skills folder under the home folder: `add` writes only below the current folder.
- A keyword scorer with no library statistics: it must be measured first, on the gate fixtures of super-rex.
- Rules for Python, Go, C# and other languages: the owner directs that text.
- A placement function with a cap: it stays with each orchestrator. Every answer carries `tier`, `placement` and `confirm` for it.
- Hosted libraries, follow and pin, `--listed`, `--name`, `last-version`, the rule table: they are the work of an orchestrator, and this crate serves the embedded library and local folders.
- `cargo publish`: the owner publishes.

## D14. The tree and its rules

The tree of `src/` says how the code works. `src/cli.rs` is the command line: it hands each command to the entry function of its job. The jobs are `src/serve/` (the function `tool`, its four tools and its two doors, D3, and the commands `list` and `add`, D10), `src/check/` (D6) and `src/init/` (D9). `src/search/` is the search that `serve` and `check` read. `src/library/` (where skills come from) and `src/vocabulary/` (the terms of a header and of a request form) are the data that they all share.

Each rule of the tree has a guard, which fails when a change breaks the rule:

| Rule | Guard |
| --- | --- |
| The library crate promises one function, `run` (D2), and exports no macro: `pub use cli::run;` is the one `pub` line of `src/lib.rs`, and no module has a path from outside. The compiler refuses a `pub` that no caller of the crate can reach; no `allow` attribute switches a lint off, and each `expect` attribute gives its reason. | `#![deny(unreachable_pub)]` in `src/lib.rs`, and `tests/fitness/public_surface.rs` |
| The top modules depend in one direction: `cli` on `serve`, `check` and `init`; `serve` and `check` on `search`, `library` and `vocabulary`; `search` on `library` and `vocabulary`; `init`, `library` and `vocabulary` on no other. A file names another top module only through its root file, and every `mod` line of the crate, those of `src/lib.rs` included, is private, so the compiler refuses a path into a child of another module. | `tests/fitness/module_direction.rs` |
| An outside crate with one job is named in one place: `rmcp` and `tokio` in `src/serve/mcp/`, `clap` in `src/cli.rs`, `include_dir` in `src/library/bundle.rs`, `sha2` in `src/library/hash.rs`, `toml_edit` in `src/init/`, and `rusqlite` in `src/search/` and in `src/serve/head.rs` for the field `engine`. No home lends an item of its crate by a re-export or a type alias. | `tests/fitness/crate_confinement.rs` |
| In `src/serve/`, only `served.rs` reads the served libraries. Each tool takes the version of a call, the entry of a name and the bytes of a file from it, so no two tools can name two versions for one state of the library (D12). | `tests/fitness/served_library.rs` |
| No code file has more than 500 lines, be it a `.rs` file of `src/`, `tests/` or `client/` or a `.sh` file of `scripts/`, no folder of `src/` holds fewer than two modules beside its `mod.rs`, and every source file opens with a comment of one or two lines that says what the file is for (`AGENTS.md`). | `tests/fitness/tree_shape.rs` |

A change that needs another shape changes the table of its guard in the same commit, so the reviewer sees it.

Outside `src/`, two folders of code hold fewer than two children, because each is the root of a Cargo target: `tests/cli/` and `client/src/` hold only their root file. A folder of a skill, under `library/` or `tests/fixtures/`, is data and may hold one file.

The guards of `tests/fitness/` read the text of the source, so each holds a path and not a meaning. No guard holds a `pub(crate)` function or field to the narrowest visibility that compiles, and a type of an outside crate can still leave its home inside a type of this crate, as `rusqlite::Error` does inside `SearchError`.

- Each folder of `tests/` is one test target with its own `main.rs`, so a new test adds no test target to `Cargo.toml`.
- A test that reads the inside of the search is a unit test in `src/search/`: a `mod tests` at the foot of the file it tests, or a sibling file `<module>_tests.rs` when the file would pass 500 lines. It loads a fixture folder with no embedded library, as `--only` serves it.
- A test of the search or the server that depends on what a library holds runs over a fixture folder with `--only`. A test of `check` runs over a fixture folder too, but `check` has no `--only`: its intent check also searches the embedded library, and a span or an `open_when` item may name a skill of the embedded library. The fixtures made for `check` use intent phrases far from the words of `library/`. The frozen fixture `tests/fixtures/rex-0.18.0/` holds the same intent phrases as `library/`, so `tests/integration/check/frozen.rs` and the tests of `tests/e2e/` are the tests whose result depends on what `library/` holds.
- No test creates or changes a configuration file under the real home folder.
