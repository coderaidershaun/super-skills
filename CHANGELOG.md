# Changelog

## Unreleased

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
