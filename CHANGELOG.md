# Changelog

## Unreleased

These changes alter the answers of `search`, so the next release needs a new crate version: one `engine` string must not stand for two different answers.

- Keyword search (tier C) no longer searches common words such as `the`, `to` and `how`, so a need that holds no other word matches nothing and is reported under `gaps`. Before, `the` alone found five skills.
- Keyword search also reads the `when_to_use` of every skill and the `when` of each of its files. Before, it read only the name, the card and the intents, so a phrase that a skill quotes in its own `when_to_use`, such as "false sharing", could miss that skill.
- Keyword search gives extra weight to the full phrase and adjacent pairs of searched words. For example, `error type` gets a boost when the words appear together.
- A batch of tasks builds the keyword index once per search call. The next call reads the libraries again.
- A hidden copy of a skill no longer affects keyword scores. The search still reports hidden copies of matching names under `dropped`.
- Cursors now check the search engine and the order of results. Restart without the cursor after an upgrade or a change in library priority that reorders results.
- Each `needs` phrase, `activity` and item of `touches`, `must_have` or `artefacts` has a 30-word limit. One longer value rejects the whole call with `bad_arguments`.
- The intent check (M14) now uses the same word limit, file conditions and candidate selection as keyword search.
- `describe` counts pending names toward its 10,000-byte limit. If the first skill and those names cannot fit together, request fewer names or the first skill alone.
- Six skills claim terms that no skill claimed: `agent-orchestration-kit` the artefact `brief`, `audit-smells-kit` the touch `legacy-code`, `test-tdd` the touch `system-boundary`, `test-kinds` the activity `test`, `perf-latency` the touches `threads` and `allocation`, and `code-essentials-kit` the quality `readability` for tasks that write code. The library `version` changes.
- `head` with `include: ["tree"]` gives each skill that claims a role its `role`, so a caller can list the roles that the library knows.
- `tests/e2e/trigger_phrases.rs` holds the keyword search to 266 phrases from the library's own `when_to_use`, `intents` and `when` lines, each of which should find the skill that wrote it. Each does, and 7 do not find it first; before these changes, 49 missed their skill and 76 did not find it first.
- `.github/workflows/ci.yml` runs the format check, clippy, the tests and `scripts/check-spans.sh` on each push to `main` and each pull request, on arm64 and on x86-64. Both give the recorded answers byte for byte, which the README listed as not proven. A second job builds the binary with the Rust version that `Cargo.toml` promises.
- Codex: with codex-cli 0.180.0 on a second Mac, two `codex exec` sessions called `search` with Codex's default settings and no workaround, one of them through the `.codex/config.toml` of `init codex` in a trusted project. The README listed both as not proven; it and `docs/harnesses.md` now give the runs.

## 0.6.0 - 2026-12-12

- Added `git-commit` for validated commit subjects and Git delivery. Vocabulary 4 adds the `version-control` category and its `git-` prefix. Search by the `git-commit` role to select it directly.
- The embedded library now contains 27 skills. Its version hash has changed, so clients that pin a library version should refresh it with `head`.
- Updated Serde to 1.0.230 and serde_json to 1.0.157 for parsing skill calls.

## 0.5.0 - 2026-12-09

- The skill `design-interview` is now `design-grill-me`, so its name says what it does again ("grill me"). Its text has not changed. The old name no longer resolves. The library `version` changes.

## 0.4.0 - 2026-12-08

- `agent-orchestration-kit` no longer holds the pattern Planner-executor: no reason in `## Reasons to change from freehand` selected it, and the skill already forbids cheap implementers for hard code, so nothing could pick it. The patterns after it are numbered one lower. The library `version` changes.

## 0.3.0 - 2026-12-08

- `add` and `init` no longer stop with a panic when the reader of their stdout has gone, as in `super-skills add a b c | head -1`: every skill and every file is still written, and the exit code is 0. Before, the run ended at the first line that stdout did not take and left the rest unwritten.
- `add` writes a skill that is named twice once, and prints one line for it.
- A refusal with the code `unreadable` now names the file or folder that could not be read and gives the reason of the system, such as `cannot read the library: /skills/my-skill/notes: Permission denied (os error 13)`. Before, `head` answered only `Permission denied (os error 13)`, `search`, `describe` and `ingest` named a folder with no reason, and a failure to list a library folder named the first `--library` folder, whichever one it was. `search_failed` gives the reason of SQLite too.
- `describe` and `add` no longer say `cannot read <skill>/<file>:` twice in the message for a file that cannot be read.
- Skill text, 17 fixes found by reading every file of `library/`, so the library `version` changes. Among them: the run commands of the runbook template in `test-kinds/real-funds.md` took a bare test name with the exact-match flag, which in Rust runs no test and prints `ok`, and now take the full name; `code-essentials-kit` no longer sends a reader to `code-comments` for a module comment, which that skill leaves out; `perf-latency` says that `fence(SeqCst)` is `lock or` on x86_64, not `mfence`, no longer names a plain fill as a way to pre-fault beside the rule that a zero fill does not, and four of its file references name the file that holds the detail; `diagram-mermaid` puts the `-` that deactivates after the arrow and calls the tooltip the second string; `design-spike` no longer asks for an exact version pin, which `code-dependencies` forbids; `agent-skill-language` lists `allowed-tools` among the header keys of H8; `code-names-and-types` no longer calls a clone of `Box<str>` cheap; and five Rust examples of `test-kinds` compile as written.
- The recorded answers of `head` hold the current engine, so `cargo test` passes again; the release of 0.2.0 changed the version and left them at 0.1.0. The `head` examples of the README, `docs/mcp.md` and `docs/search.md` show the current engine too.
- `.pre-commit-config.yaml`: `pre-commit install` now installs the pre-push hook too, so `cargo test` and `trivy` run; `cargo test` and `cargo clippy` also run when `Cargo.toml`, `Cargo.lock`, `library/`, `vocab/` or a test fixture changes with no Rust file, which is how the stale recorded answers got through; and `scripts/check-spans.sh` runs when `library/` or `docs/library-map.md` changes.

## 0.2.0 - 2026-12-08

- The library holds 26 skills, 20 atoms and 6 molecules, renamed to `<domain>-<subject>[-<language or tool>]`, where the prefix names the category and a molecule ends in `-kit` (for example `code-tdd` is `test-tdd`, `code-essentials` is `code-essentials-kit`, `gap-ts` is `code-safety-ts`). Old names no longer resolve. Merges: `agent-prompting` into `agent-orchestration-kit`, `simplify` into `write-clearly`, the four `code-tests-*` skills into `test-kinds`, `code-validation-plan` into `test-bdd-kit`. Sister lists, rex roles and reply codes, and the module-comment form (the harness writes that comment) are gone from the skills.
- Six reviewers challenged every skill: 75 major fixes, among them a read-only gap in round 2 of `review-adversarial`, macOS `grep` sweeps that always found nothing, a real-funds test filter that could start a second test, a scheduler setting in `perf-latency` that could hang a host, a check that a dependency name is a real package, and Mermaid syntax that did not render.
- Every skill is an atom or a molecule. `check` rule M15: a header links to at most 3 skills, each an atom. Rule B6: a skill named in a code span of the text is one that the header links to in `requires` or `open_when`. Vocabulary version 3 adds the category `writing`.
- `search` items carry `path` (`<skill>/SKILL.md` under the `dir` of `ingest`), `layer` and `links`, in place of the `skill://` url, and a keyword match quotes its need. `describe` answers `path` too. No answer holds a sha256 unless the call sets `keep_hashes`.
- `ingest` answers the absolute `path` of each file, takes `languages` on an item, and has no file count limit: its one limit is the 10,000 bytes of its answer, and a refusal says how many files fit.
- `head` `tree` lists each skill with its layer and card. `not_found` names the nearest served names. `unknown_tool` and `call --help` list the four tools and say the JSON goes on stdin. New server instructions and tool descriptions.
- A topic may hold code twins in many languages side by side: `x-<lang>.md`, `<lang>/x.md`, or `x-code.md` for one language. Check M8 finds a file named for one language that declares another.
- The rex 0.18.0 parity test, its frozen fixture, `DELTAS.md`, `record.sh` and `scripts/check-library-map.sh` are gone; `docs/library-map.md` is a short map of the current library.
- New skill `agent-orchestration`, written in the style of `skill-language`: for each job it picks pattern, venue, model and effort, and says whether the orchestrator does the job or delegates it. Freehand (one agent, an outcome brief, no prescribed method) is the default; each other pattern needs a named reason. Every claim cites one of 52 numbered sources. A Fable 5.2 review checked it before release. `agent-prompting` and `codex-adversarial-review` link to it, and a Codex challenger now runs only on a frontier model. The library holds 32 skills.
- Two new skills, written in the style of `skill-language`: `code-bdd` (behavior-driven development: Given/When/Then scenarios from the request, each one an outside-in acceptance test, with Rust and TypeScript files) and `prompt-validation` (a temporary validation file for one prompt: what good looks like, MUST checks that are not negotiable, and NEGOTIABLE checks that only a real blocker can waive, then a verdict after the work). The library holds 31 skills.
- Each skill has a layer, by the skills that its header links to in `requires` and `open_when`: an `atom` links to none, a `molecule` only to atoms, an `organism` to a skill that is not an atom. `list` prints the layer between the name and the description, and `--layer` filters by it. `describe` answers `layer` and `links` for each skill. `add --with-links` also copies every skill that the named skills link to, directly or not.
- `init cursor` registers the server for Cursor in `.cursor/mcp.json`, with the store `.cursor/super-skills`. The Cursor CLI 2026.04.08 loads the four tools after `cursor-agent mcp enable super-skills`; a headless session is not proven.
- `list` prints the name and short description of every served skill. `add <skill>...` copies whole skills into the skills folder of each harness (`--for`, or `.claude/skills` and `.agents/skills` by default), refuses to change a folder that holds other files unless `--force`, and takes `--dry-run`, `--library` and `--only`.
- `init` with no harness registers the server for all four harnesses in one run, and writes nothing if one project file cannot be parsed.
- The skill `code-commenting` asks for the module comment in the form "Provides [what code] to support [what bigger picture] so that [what outcome]."

## 0.1.0

The first version. The skill library engine of super-rex 0.18.0 moves into its own crate, with the skill library embedded in the binary.

- The library holds 29 skills in 8 categories: the 25 skills of super-rex's library, its skills `pr-review`, `simplify` and `grill-me`, and `communicate-clearly`, which was written for this library and has no original in super-rex. Each name of a copied skill lost the prefix `rex-`. [docs/library-map.md](docs/library-map.md) says what changed in each skill.
- Four commands: `mcp` serves the tools over MCP on stdio, `call <tool>` runs one tool from a shell, `init <claude|codex|agy>` registers the server in a project, and `check <folder>` checks a folder of skills.
- Four tools: `head`, `search`, `describe` and `ingest`. `ingest` copies the chosen files into a store folder that no harness scans. There is no `get`, no MCP prompt and no MCP resource, so no harness lists the skills as its own.
- `search` takes the request form of rex unchanged. Over a frozen copy of rex's library, `head` and `search` answer what rex 0.18.0 answers, apart from the fields `url`, `engine` and `protocol`; `tests/fixtures/rex-0.18.0/DELTAS.md` lists each other difference with its reason. Each item gains a `url` such as `skill://super-skills/testing/code-tdd/SKILL.md`.
- The language rule: a file with a language goes only to a task in that language. The library holds language text for Rust and TypeScript.
- The default `token_budget` of `search` is 1000 tokens for each item of `limit`, not the 200 of rex: a page at the default holds every item with all its fields.
- Determinism: the same `version`, `engine` and request give the same bytes on one platform. SQLite is built into the binary at a pinned version.
- `check` runs the intent check, rule M14, on every run: each phrase of `intents` must find its own skill in the top five, among the checked skills and the embedded library.
- A store that cannot be written answers the refusal code `unwritable`.
- `init` is proven in a headless session of Claude Code 2.1.337 and of Antigravity (agy 1.5.16). With codex-cli 0.171.0, Codex accepts the server in a trusted project, and a `codex exec` session called `search` with a workaround for a fault of Codex's code-mode host on the test machine (see `docs/harnesses.md`).
- The `supplied_by` labels of the vocabulary are `program` and `agent`, in place of two labels that named parts of one orchestrator, and the skill `code-tests-integration-testing` names its two environment variables `PROD_API` and `REAL_FUNDS`. The vocabulary version stays `"2"`.
- The sample crate of the examples of `code-tests-contract-seams`, `code-tests-fitness-functions` and `code-tests-integration-testing` is `tradebot`, and the examples of `docs/mcp.md` run over the test skills of `tests/fixtures/skills-search`.
