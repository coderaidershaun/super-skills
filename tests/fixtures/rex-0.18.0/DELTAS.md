# Differences from rex 0.18.0

Each difference between this crate and rex 0.18.0, and each part of rex 0.18.0 that was not carried, with its reason, one line each (rule D1 of `docs/design.md`).

The proof is `tests/fitness/differential.rs`. It sends each request of `requests.jsonl` to `super-skills call <tool> --only --library tests/fixtures/rex-0.18.0/library` and compares the answer, as a JSON value, with the answer of `rex skills serve` in `answers.jsonl`, which `record.sh` recorded. `library/` and `vocab/terms.json` are byte copies of `plugin/library` and `plugin/vocab/terms.json` of super-rex 0.18.0.

## Differences that the test allows

Nothing else is set aside. The test applies these to the answer of rex, then compares the whole answer.

- `protocol` of `head` is `skills/2`, not `skills/1`: the request form, the answers and the tool set changed (`get` is gone, `tree` and `url` are new). The test sets it aside after it checks the value.
- `engine` is a new field of `head`: the crate version and the SQLite version of the binary, which with `version` decide the bytes of an answer (D12). The test sets it aside after it checks that it starts with `super-skills/`.
- `url` is a new field of each `search` item, `skill://<library>/<category>/<skill>/SKILL.md`: a caller reads a skill file by it. The test sets it aside after it checks that it starts with `skill://library/`.
- `head` with `include: ["vocabulary"]`: the meaning of the fact `languages` is "The languages of the task's code, each by its short name, such as rust or ts.", not "…, as rex codebase --only names them.": the old meaning named a rex command. The test puts the new meaning into the answer of rex.
- `head` with `include: ["vocabulary"]`: the `supplied_by` of a fact is `program`, not `mod`, and `agent`, not `decision-agent`: the old labels named parts of one orchestrator. The test puts each new label into the answer of rex, each old label against its one new label. `vocabulary` stays `"2"`, because the values of `supplied_by` are not terms and the search reads neither (`docs/search.md`), the earlier reword of the meaning of `languages` kept `"2"`, and the next section says `vocabulary` is always `"2"` and `version` hashes `vocabulary\t2`, so a bump would change every answer and the test could not excuse only the two labels.
- `search` with no `token_budget`: the default is 1000 tokens for each item of `limit`, not 200, so that a page at the default holds every item with all its fields. The test sends each such request with `token_budget` set to 200 for each item of its `limit`, the budget rex gave it, and compares the whole answer.
- `head` with an unknown `include` value: the `bad_arguments` message lists `"vocabulary", "names", "skipped" and "tree"`, because `include` gained `tree`. The test compares the code and the whole message, after it writes `"names", "skipped" and "tree"` for `"names" and "skipped"` in the message of rex.

## Named changes that show no other difference over the fixture

- `include` of `head` takes `tree`: each category in name order with the names of its served skills. rex refuses `tree`, so no recorded request asks for it.
- The vocabulary has one source, the binary. A `vocab/terms.json` beside a served folder is not read, so `vocabulary` is always `"2"` and `version` always hashes `vocabulary\t2`. Over the fixture the answers are the same, because rex read the same file beside `library/`.
- The top-level `about` of `vocab/terms.json` no longer names `plugin/assign/table.json` or `rex skills check`. `head` never shows it, because it answers only the groups of terms.
- Languages follow rule D7. The constant `BASE_LANGUAGE` is gone, so Rust is no longer exempt from a gap. A language is covered when a served skill names it in `claims.facts.languages`, in `scope.languages`, or as the `language` of a file. Over the fixture Rust is covered by `scope.languages` of `rex-code-latency` and by the `language` of its code files, so Rust still gets no gap and no answer changes.
- An `open_when` item that names a skill and no file is followed by one item for each `role: language` file of that skill whose language the form names, with the same `when`, in path order (D7). Code files (`role: code`) are not added. No skill of the fixture has a language file, so no answer changes.
- `check` rule H7 (the listing entry fits a harness's limit) is gone: it measured one harness.
- `check` rule H8 accepts exactly the header keys `name`, `description`, `when_to_use`, `metadata`, `license`, `compatibility` and `allowed-tools`, and its message names no harness: the old rule took the keys of one harness.
- `check` rule B4 checks a code span `<name>/<file>.md` only when `<name>` is a skill of the checked folder or of the embedded library, and the file must exist: the test of the prefix `rex-` and the list of harness folders named one project's layout.

## Other differences of `check`

`super-skills check <folder>` against `rex skills check <folder>`. The lines on H7, H8 and B4 are above.

- Over the frozen fixture, `rex-agent-prompting`, `rex-code-improve-codebase-architecture` and `rex-codex-adversarial-review` each get an M10 finding, because their `open_when` names `orchestration-builder`; rex printed `ok` for each. A check knows only the skills of the checked folder and of the embedded library, and `plugin/skills`, which held `orchestration-builder`, is not carried (D11). The owner accepted it: D6 keeps M10, D11 does not carry `orchestration-builder`, so the finding is true for this crate.
- M10 and M11 for a missing skill end `…which is no skill beside this one or in the embedded library`, not `…which is no skill in plugin/skills, plugin/library or .rex/skills`: no message names a folder of super-rex (D6).
- The stderr line `warning: intent check skipped; give --pool <folder> …` is not printed: the command has no `--pool` option (D10), so the line would name an option that does not exist.
- `SKIP_LINE`, `has_intents` and `print_skip_line` are removed from `src/check/intents.rs`: with the skip line gone they had no caller, and code with no caller fails the build.
- M14, the intent check, runs on every check with no option: it searches the checked skills together with the embedded library, where rex searched them with the folders of `--pool`, which the command does not have (D10). A checked skill hides the embedded skill of the same name, as an earlier library hides a later one. Over the frozen fixture every phrase still finds its own skill in the top five, so the result of `check` does not change. `check::skills::check` takes no pool folders, and `pool_entries` is removed.
- The stderr line `warning: the intent check searched <n> skills; a pool of 1000 or more is needed for a real check` and its constant `MIN_INTENT_POOL` are removed: the embedded library is the pool by design and holds far fewer than 1,000 skills, so the line would print on every check and no option could silence it.
- The command takes exactly one path, `check <folder>` (D10). rex took several paths in one run.

## Not carried

- `serve/mod.rs` and `serve/rpc.rs`, the hand-written JSON-RPC loop: the `call` door and the MCP door of this crate replace it.
- The tool `get`, with `Libraries::read`, `Library::has_skill` and `is_plain_relative`: the later tool `ingest` covers it (D13), and code with no caller fails the build.
- `list.rs`, `last_version.rs` and every use of the store of super-rex: they serve the orchestration of super-rex, not the search.
- The places that `check` read from a repo's config (`list::places`, the repo's `.rex/skills`, `plugin/skills`): a check knows the embedded library and the neighbours of the checked skill.
- `search/cli.rs`, `index_file::run` and the command `rex skills index`: the `call` door replaces the commands.
- The flags `--name`, `--listed`, `--keyword-ratio` and `--keyword-scores`: the request leaves them out. `search_with` and `KeywordSettings` keep their parameters.
- Later, at the request of the owner, `search_with`, `KeywordSettings`, `lookup_c_at_ratio`, the score display (`Item.score`, `Item.best_score`, `Candidate.keyword_score`, `KeywordScore`) and the `keyword_ratio` of a cursor are removed after all: no flag reached them, so the ratio was always 0.5, no score showed and a cursor never bound a ratio. No answer and no cursor changes. `lookup_c` is the one function of lookup C. Git keeps the code for a measurement of the keyword search.
- The model of `--listed`: `Library::Folder.listed`, `path_from_root`, `relative_path`, `declares_metadata`, `text_declares_metadata`, `SkillSource.folder`, `SkillEntry.folder` and `SkillEntry::path_from_library`: with `--listed` gone they mean nothing. Urls of `IndexFile` are `<skill>/SKILL.md`.
- `label_with_served_name` of the serve tool, with its `SMELL`: it served only `--name`.
- `FailureClass`, `CommandError`, `RexError` and `SearchError::failure_class`: they were the exit codes of rex; the `call` door chooses its own.
- `SearchError::Stdin`: only the search command read stdin.
- The vocabulary read beside a folder: `library/vocabulary.rs`, `LibraryError::{VocabularyRead, VocabularyInvalid}` and `optional_file::read_if_present` (named change of the vocabulary).
- The unit test in `search/load.rs` for a folder of listed skills: `--listed` is not carried.

## Differences that the fixture does not show

- The embedded library is `library/` of this repo and is named `super-skills`. rex embedded `plugin/library`, named it `super-rex`, and joined the listed skills of `plugin/skills`.
- With `--library` folders, the embedded library comes last unless `--only` is given. In rex, folders replaced it. Each test serves its folders with `--only`.
- A folder with no `vocab/terms.json` beside it answers `vocabulary: "2"` and the version of the binary's vocabulary. rex answered `null` and another `version`. A broken `terms.json` beside a folder is no longer an error.
- A language named only by a file or by `scope.languages` now counts as covered (D7). Two ported expectations changed for it, in `src/search/claims_tests.rs` and `tests/integration/search/language_files.rs`.
- `url` is not counted by the size limit, so a page can be larger than its `token_budget` estimate by the bytes of its urls: the request adds `url` after the limit so that it never changes which items a page holds.
- `tree` lists the skills that `names` lists, less a skill with no readable `metadata`, which has no category.
- A missing `--library` folder exits 2 with one `error:` line on stderr. rex serve exited 1 at start.
- `--only` with no `--library` exits 2: it would serve nothing.
- Arguments on stdin that are not JSON are refused as `bad_arguments` with exit 1. rex serve answered a JSON-RPC parse error.
- Empty stdin counts as `{}`.
- A skipped folder prints no warning on stderr: `head` with `include: ["skipped"]` names it.
- `--store` is read and not used until the tool `ingest` exists.
- `Index::from_folders(&[])` gives an empty index. In rex it gave the embedded library.
- The static `IndexFile` document still says `protocol: "skills/1"`: nothing serves it yet, and the tool `describe` will decide.
- `IndexFile`, with its file `search/index_file.rs` and the `Serialize` of `SkillMetadata` that only it used, is removed, later than the line above: no tool serves the static index document, and the owner asked to remove code that no caller reaches. Its tests now read the `Index` that the loader builds.
- The message of `SearchError::BadKeywordRatio` no longer names the flag `--keyword-ratio`: no call can reach it.
- `SearchError::BadKeywordRatio` is removed, later than the line above: with `KeywordSettings` gone nothing builds it, and no call could reach it.
- The module `search` is private, and `Index::from_folders` and `SkillEntry::new`, which no call of the binary reaches, are test code. The lines above about `Index::from_folders` hold for the tests alone.
- `Vocabulary::aliases_version`, the field that it read and the `version` field of the alias file as the vocabulary reads it are removed: only a test read them. `vocab/aliases.json` keeps its `version` line, which the reader now leaves aside.

## Tests not ported

- `tests/integration/skills_serve/protocol.rs`: it tests the JSON-RPC loop, which is not carried.
- `tests/integration/skills_serve/exchange.rs`: it tests the JSON-RPC loop and its exchange fixtures.
- `tests/integration/skills_serve/listed.rs`: `--listed` is not carried.
- `tests/integration/skills_serve/plugin_library.rs`: it tests `--name` over `plugin/library`; `--name` is not carried, and the library name rule is tested in `tests/integration/call`.
- `tests/integration/library_record/served_name.rs`: `--name` is not carried.
- `tests/integration/library_record/last_version.rs`: `last_version.rs` and the store are not carried.
- `tests/integration/library_record/record_ingest.rs`, `record_migrate.rs`, `record_two_ingest.rs`, `record_two_migrate.rs`, `record_two_refused.rs`, `batch_schema.rs` and `support.rs`: they test the record of libraries in the store of super-rex, which is not carried.
- `tests/integration/oms_skills/skills/list.rs`: `list.rs` is not carried.
- Each test of `get` in `skills_serve/errors.rs`, `served_set.rs` and `shadowing.rs`: `get` is not carried.
- The stderr warning test for skipped folders of `skills_serve/skipped.rs`: the warning is not carried.
- `tests/integration/skills_search/intent_check.rs`: it tests `rex skills check --pool`, and `super-skills check` has no `--pool` option (D10). `tests/integration/check/intents.rs` tests M14 against the embedded library in its place.
- `tests/integration/skills_search/keyword_options.rs`: it tests `--keyword-ratio` and `--keyword-scores`, which are not carried.
