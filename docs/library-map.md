# Library map

This map says how the 28 skills of super-rex became skills of `library/`, and names the three skills of `library/` that were written for this library and have no original in super-rex: `communicate-clearly`, `code-bdd` and `prompt-validation`. For each skill it gives the old and new name, kind and category, what moved to a language file, what was removed because it was bound to one harness or to SuperRex's mod, and what text stays for one harness or model family. Then come every heading of every original file with its new place, the spans that name no library file, the harness text kept, and the five skills that were not copied.

An original file is written as its path below the `plugin/` folder of super-rex, for example `library/rex-code-tdd/SKILL.md`. A new file is written as its path below `library/`. Every skill lost the prefix `rex-` in its name, folder, spans and relations. A span to a file of the same skill is written `<skill>/<file>.md`, as every other span is.

In 5 of the 11 skills of the testing, design and code-health group (`code-smells` and the four `code-tests-*` skills), "Other language: apply intent ..." became "Language other than Rust: apply intent ...", because their titles no longer say Rust. Kept there on purpose: the report line `STATUS: QUESTIONS`, and the words crate, trait and scratchpad. The example crate `rex::` of the sample trading app is renamed `tradebot::` in the three `examples.md` files, and the environment variables `REX_PROD_API` and `REX_REAL_FUNDS` of `code-tests-integration-testing` are renamed `PROD_API` and `REAL_FUNDS`.

## Skills

### agent-prompting

- Old name: rex-agent-prompting
- Kind / category: method / agent-instructions
- Language files: none
- Removed (harness or mod): SKILL.md Words "Grid agent: agent `super-rex:model-<tier>-effort-<level>` of plugin `super-rex`. Tier gives model. Level gives effort." becomes "Tier: model of agent, as `## Tiers` names it." and "Level: effort level of agent." (the grid is the plugin's agent set); Words "SuperRex job: work that a builder opened with `rex_job_open`. Its mod adds tier text to each brief at spawn." removed, and the skip rule of Procedure steps 2 and 5 now reads "IF your workflow adds brief text of tier file to each brief at start" (same rule, the mod named in general words); step 1 "from name of agent" becomes "of agent" (only a grid name held tier + level); step 3 "SuperRex job: template of `orchestration-builder/stages/3-orchestration/briefs.md`." removed (mod, and `orchestration-builder` is not copied, D11); Tiers note "Agent that is no grid agent:" becomes "Each agent:"; Refusal table `super-rex:model-high-effort-<same level>` and `super-rex:model-medium-effort-<same level>` become "Tier `high`, same level" and "Tier `medium`, same level"; line 3 of fable.md, haiku.md, opus.md, sonnet.md "Read when you start agent `super-rex:model-<tier>-effort-<level>`" becomes "Read when you start agent of tier `<tier>` (<model>), at any level"; description "grid tier" becomes "model tier", and its clause "so each agent gets only words that its model needs" is cut to keep description + when_to_use at 60 words or less after the model-family sentence went into when_to_use (body line 1 keeps the point: "Wrong words cost tokens"); the `orchestration-builder` open_when item (see Categorisation changes).
- Kept for one harness or model family: SKILL.md `## Tiers` table and the 4 tier files fable.md, haiku.md, opus.md, sonnet.md, brief text for the Claude models Haiku 5.5, Sonnet 5.5, Opus 5.5 and Fable 5.2; when_to_use says "Tier files are for Claude models.", and the `when` of each `files` item names its model.
- Categorisation changes: kind, category, claims, placement and intents same as source; files: `when` of each of the 4 items gains its model, for example "you start an agent of tier xhigh" -> "you start an agent of tier xhigh, Fable 5.2", reason D6 (model-family text named in its `when`); open_when: `{ skill: orchestration-builder, file: stages/3-orchestration/briefs.md, when: "you write a SuperRex job brief" }` -> removed, reason D11 (skill not copied) and D6 (SuperRex job).

### code-commenting

- Old name: rex-code-commenting
- Kind / category: rule / coding-standards
- Language files: none. No rule holds only a Rust construct. Kept as they are, each with its reason: `SAFETY:` is one flag in a list of flags (smells, warnings, hazards); `examples.md` holds comment text in a `rust` fence, and what it teaches is comment wording, true in every language; `module-comments.md` is one table for 20 languages, so its Rust row stays in it; `src/foo.rs`-style paths are examples of a bad cross-file pointer, a rule for every language. No router line: the skill has no language file to name.
- Removed (harness or mod): none. Renames only. The word "read" was added before the spans `code-commenting/examples.md` and `code-commenting/module-comments.md` (contract 2).
- Kept for one harness or model family: none
- Categorisation changes: none

### code-design-sketch

- Old name: rex-code-design-sketch
- Kind / category: method / design
- Language files: none (text holds no Rust construct; Mermaid is a diagram syntax, not a programming language)
- Removed (harness or mod): none
- Kept for one harness or model family: none
- Categorisation changes: none

### code-ergonomics

- Old name: rex-code-ergonomics
- Kind / category: rule / coding-standards
- Language files: new `rust.md` = Rust form of each rule, under the same heading: snake_case / PascalCase / SCREAMING_SNAKE; `#[repr(transparent)]`; `NonZeroU32`, `NonEmpty<T>`; all of "String types — pick right one", "Option / Result combinators", "Lifetimes — minimize", "Derive everything safe", "Async traps"; `thiserror` / `anyhow`, panic / `Result`; `&[T]` / `&str` / `&Path` arguments, owned returns, `impl Trait` returns, the `fn read` example; the methods-on-types code block; 3 iterator rules (`collect`, chained allocation, `.unwrap()` in a chain); `Read` / `Write` / `Display`; `dyn Trait` / `impl Trait`; `From` / `Into`; `pub(crate)`; `#[cfg(test)] mod tests`; the 3 Rust-specific comment rules; 3 Rust checklist items; the lines "This skill = Rust-specific applications" (now "This file = ...") and "IF you want bad + good code ... `examples.md`". `examples.md` (all Rust code) is now a language file. `SKILL.md` keeps each rule in neutral words. Title "Rust Ergonomics — Hard Rules" -> "Code Ergonomics — Hard Rules"; `description` "ergonomic Rust" -> "ergonomic code" + "Rust file: ..."; `when_to_use` "write or review Rust" -> "write or review code"; "Other language: apply intent ..." -> "Each rule states intent. Apply it in idiom of your language. ..." (same gap-skill sentence). Router line names `rust.md` and `examples.md`.
- Removed (harness or mod): none
- Kept for one harness or model family: none
- Categorisation changes: files: `examples.md` role `topic` -> `language` (language `rust`), its `when` kept, reason: the whole file is Rust code (D7); files: + `rust.md` (role `language`, language `rust`), reason: D7 language file. open_when: renamed only.

### code-error-writing

- Old name: rex-code-error-writing
- Kind / category: rule / coding-standards
- Language files: new `rust.md` = Rust form of each rule, under the Rust headings that `examples.md` uses: `thiserror` in a library and `anyhow` at the binary edge (iron rule, "Zero runtime cost", `Box<dyn Error>`), `#[source]`, `#[error("...")]`, `pub` on inner fields, all of "Free `?` via thiserror From" and "Transparent wrap", the 5 `anyhow` rules (`.context`, `bail!`, `anyhow!`, `anyhow::Error`, `.downcast_ref`), the `#[error]` Bad / Good line, the whole panic-vs-`Result` table (its row "Index `arr[i]` known in bounds" is Rust only), the Rust form of each Forbidden item, "Common patterns", the Rust migration steps, the `# Errors` doc rule, 8 Rust checklist items, and the pointer to `examples.md`. `examples.md` (all Rust code) is now a language file; its first line now points to `rust.md`. `SKILL.md` = errors in any language: neutral headings "Typed errors — default", "Context errors — bins + scripts only", "Crash vs returned error — decision", "Migration: context errors → typed errors"; title "Rust Error Writing" -> "Error Writing"; "Every Rust error" -> "Every error"; `description` reworded neutral + "Rust file: thiserror in libs (default), anyhow in bins, no Box<dyn Error>, no .unwrap() in prod."; `when_to_use` unchanged, so it keeps "error types". Router line names `rust.md` and `examples.md`.
- Removed (harness or mod): none
- Kept for one harness or model family: none
- Categorisation changes: files: `examples.md` role `topic` -> `language` (language `rust`), its `when` kept, reason: the whole file is Rust code (D7); files: + `rust.md` (role `language`, language `rust`), reason: D7 language file.

### code-essentials

- Old name: rex-code-essentials
- Kind / category: rule / coding-standards
- Language files: new `rust.md` = Rust form of each essential rule that has one: the names in brackets of the source (`&str`, `&[T]`, `thiserror`, `anyhow`, `.context(...)`, `Box<dyn Error>`, `Result<T, String>`, `Result`, `.unwrap()`, `.expect("why")`, `let _ =`, `Other(String)`), each with its rule, under the same heading. `SKILL.md` drops the brackets and the sentence "Names in brackets are Rust examples."; router line "Rust: read `code-essentials/rust.md`." added under the title. It stays the only coding-standards rulebook that claims `writes_code`.
- Removed (harness or mod): "open its rulebook with `rex_skill`" -> "Each heading names its rulebook. IF this page does not settle a case, THEN read `<rulebook>/SKILL.md`." (tool of SuperRex's mod, D6). `rex-gap-<language>` -> `gap-<language>` (rename).
- Kept for one harness or model family: none
- Categorisation changes: files: none -> `rust.md` (role `language`, language `rust`), reason: D7, the digest holds a language file for each language that has text. claims (`writes_code: true`) unchanged. open_when: the 4 rulebooks, renamed only.

### code-external-libraries

- Old name: rex-code-external-libraries
- Kind / category: rule / coding-standards
- Language files: new `rust.md` = Rust form of each rule, under the same heading: `Cargo.toml`, crates.io, rust-toolchain, `default-features = false`, docs.rs; the `cargo search` / `curl` block; `max_stable_version`, MSRV and `cat rust-toolchain.toml`, `cargo info`, `"1.4"` (= `^1.4`); the `reqwest` TOML example; `rustls-tls` / `native-tls`; `tokio` / `async-std`; the `derive` feature rule; the "Find feature list" block; the std-tier crate list; the docs.rs URL; `cargo new`; all of "Add command" and "Anti-patterns"; the workspace TOML example; `git = "..."` + `rev`; `cargo machete`; crate type in `pub` API; `[dependencies]` order; 7 Rust checklist items; the sister-skill note "`#[from]` external errors via thiserror". `SKILL.md` keeps each rule in neutral words: library, package registry, toolchain file, default features off, dependency file, dev dependencies. Title "Rust External Libraries" -> "External Libraries"; `description` reworded neutral + "Rust file: crates.io, default-features = false, docs.rs."; `when_to_use` "a crate" -> "a library or crate". Router line added.
- Removed (harness or mod): none
- Kept for one harness or model family: none
- Categorisation changes: files: none -> `rust.md` (role `language`, language `rust`), reason: D7 language file. claims, scope, not_when, intents unchanged.

### code-failure-policy

- Old name: rex-code-failure-policy
- Kind / category: rule / coding-standards
- Language files: new `rust.md` = the `FailureClass` code block, "whole crate", `match` with no `_ =>` arm, `anyhow` in `main`, `?`, `std::process::exit`, `let _ =` on `Result`, bare `loop`. New code twin `audit-code.md` = the 5 grep commands of `audit.md`. `audit.md` keeps the sweep as a neutral list, made of the words of the grep comments. `SKILL.md`: "crate" -> "package", `_ =>` -> "catch-all arm", `anyhow` in `main` -> "`main` only prints error", "with `?`" dropped, `std::process::exit` -> "process exit", `let _ =` -> "swallowed error", `loop` -> loop. Router line added. Kept: the variant names `SyncError::ChecksumMismatch` and the like in the example rows of `failure-table.md`, because they are example data of a plan table, not a rule. "Other language: ..." -> "Each rule states intent. ...".
- Removed (harness or mod): none. `plan.md` in `failure-table.md` stays: it is the general name of a plan file, as in `code-validation-plan` and `code-design-sketch`. "Lead" and "Advisor" stay: each is a general role, as a reviewer is.
- Kept for one harness or model family: none
- Categorisation changes: files: + `audit-code.md` (role `code`, language `rust`, code twin of `audit.md`), reason: D7, the grep commands are Rust only; files: + `rust.md` (role `language`, language `rust`), reason: D7 language file. claims, scope, not_when, intents unchanged.

### code-folder-management

- Old name: rex-code-folder-management
- Kind / category: rule / coding-standards
- Language files: new `rust.md` = Rust form of Words (`.rs`, `mod.rs`, `lib.rs`, `main.rs`), tree rules (`mod.rs`, `name.rs` beside `name/`, `mod` lines, `use` lines), `mod foo;` per concept, `//!`, `super::` / `crate::`, the `pub(super)` / `pub(crate)` order, `#[allow(unused)]`; "Package = crate". New code twin `audit-code.md` = the AUDIT shell block and the `crate::` / `super::` graph check. New code twin `move-code.md` = the Rust hidden-behavior rows (`include_str!`, `env!("CARGO_MANIFEST_DIR")`, `///` with derive macro, `#[path]`, `build.rs`, `module_path!`, `type_name`) and clippy / fmt / doc / `mod` / `use`. `SKILL.md`, `audit.md`, `move.md` keep each rule in neutral words: package (for crate), root file (for `mod.rs`), entry file of package, child declarations, imports, relative path / path from package root, lint exception, lint / format check / doc build. Kept: the example row of the report form in `audit.md` (`src/figure/`, `refine.rs`), because it is example data of the form, not a rule. `description` "in a Rust crate" -> "in a package", `mod.rs` -> "root files"; `when_to_use` unchanged. Router line added.
- Removed (harness or mod): none
- Kept for one harness or model family: none
- Categorisation changes: files: + `audit-code.md` (role `code`, language `rust`, twin of `audit.md`), + `move-code.md` (role `code`, language `rust`, twin of `move.md`), + `rust.md` (role `language`, language `rust`), reason: D7. open_when: renamed only.

### code-improve-codebase-architecture

- Old name: rex-code-improve-codebase-architecture
- Kind / category: method / code-health
- Language files: `rust.md` (new): "clippy" of 1.2 Baseline and 4.3, `pub` items of 1.3 and 1.6, the Rust item-declaration grep of 1.3, "`mod` lines + `use` lines" of 4.3. Neutral wording: lint, public, module declaration lines + import lines. The Entry files line of 1.1 (Rust, Go, Python, JS manifests) stays: one lookup for each language, as in `code-priorities`. `LANGUAGE.md` keeps "TypeScript `interface` keyword": it names a rejected meaning of a word, not a TypeScript rule.
- Removed (harness or mod): `SKILL.md` Hard rules line "IF you work inside SuperRex job, THEN each subagent brief obeys template of `orchestration-builder/stages/3-orchestration/briefs.md`. Its first line = `Task:` line of your own brief." removed (SuperRex job, and `orchestration-builder` is not copied, D11). Header `open_when` item `{ skill: orchestration-builder, file: stages/3-orchestration/briefs.md, when: "inside a job" }` removed for the same reason; not pointed at `agent-prompting`, because its case "inside a job" has no meaning outside the mod and a new pointer would add a rule. `explore.md` 1.1: "ELSE IF `rex` is on PATH, THEN run `rex codebase --only code --with-context`" -> "ELSE IF a tool on PATH lists each code file with first sentence of its opening comment, THEN run it" (a `rex` command). `explore.md` 1.4: "Dispatch one agent (`subagent_type=Explore`)" -> "Dispatch one explore agent: sub-agent that reads code and edits nothing", and "the Explore agent" -> "the explore agent" (an agent type of Claude Code). `brief.md` 4.1: "IF `rex` is on PATH, THEN `rex smells` lists each `SMELL:` comment." removed (a `rex` command). `INTERFACE-DESIGN.md`: "via Agent tool" and "(Agent tool)" removed (a tool of Claude Code).
- Kept for one harness or model family: none
- Categorisation changes: open_when: `{ skill: orchestration-builder, file: stages/3-orchestration/briefs.md, when: "inside a job" }` removed (skill not copied, D11); files: + `{ path: rust.md, role: language, language: rust }` (D7). Others unchanged.

### code-latency

- Old name: rex-code-latency
- Kind / category: reference / performance
- Language files: new `rust.md` (role language, language rust) holds the Rust form of `SKILL.md` (Scope tools `tracing`, `tokio-console`; Rust words of 10 Router rows; Shared-files rows for `measure-code.md` and `crates.md`; hotpath rules `format!`, `log`, `tracing`, `rtrb`; release profile `lto`, `codegen-units`, `panic`), of `setup.md` (host step 4, Build steps 1-4, Rust calls of process-start steps 1, 3-5, 7-11, 13-14 and shutdown, Rust causes of 4 start-up failures) and of `glossary.md` (happens-before, load buffering, epoch pin, debt slot, sys crate, C shim). `crates.md` keeps its path and becomes a language file (rust); its tools for any language moved to `glossary.md`, new section Tools. New code twin `os/jitter-code.md` holds the Rust form of `os/jitter.md` (ban list as Rust names, `clippy.toml` and `[lints.clippy]` blocks, `Arc` lint note, `Instant::now()`, `quanta`, `cargo flamegraph`) and its Rust tools table. Each of the 14 existing code twins gets a new section Rust forms, before its first listing: the Rust form of each reworded rule of its topic, in topic order, and the topic's Rust tools section moved in whole as a subsection. Each topic file gets one router line under its intro: Rust: read `code-latency/<twin or rust.md>`, section `Rust forms` (or `Setup`, `Glossary`). Memory-order names in topics are now plain words (relaxed, acquire, release, acq_rel, seq_cst); their Rust spelling (`Ordering::Relaxed` etc.) is in `threads/atomics-code.md`, Rust forms. All 14 code twins keep every source line.
- Removed (harness or mod): none. The source held no harness or mod text. Renames only: `name: rex-code-latency` to `name: code-latency`, and 191 spans `rex-code-latency/<file>.md` to `code-latency/<file>.md`.
- Kept for one harness or model family: none
- Categorisation changes: scope: `{ writes_code: [true], languages: [rust], latency_scale: [ns_us] }` -> `{ writes_code: [true], latency_scale: [ns_us] }`, reason: owner's rule, a whole skill is for one language only when all of it is, and this one is not: host and kernel set-up (boot line, IRQs, sysctls, huge pages, NIC, sockets, kernel bypass), the measurement method, and the cache, branch, allocation, atomics and queue rules hold in any compiled language, with Rust only as the example form, so the skill is ubiquitous (neutral rules in `SKILL.md` and topics, Rust forms in code twins and `rust.md`); intents: "fix tail latency of a Rust hot path" -> "fix tail latency of a hot path", same reason; files: `crates.md` role topic -> language (language rust), because it holds only Rust crates; files: added `rust.md` (language, rust) and `os/jitter-code.md` (code, rust); description and when_to_use: the word "Rust" dropped, same reason. Unchanged: kind reference, category performance, claims `quality: [latency]`, placement full, not_when, max_topics 2, the `when` of `measure.md`, no requires, replaces or open_when.

### code-philosophy

- Old name: rex-code-philosophy
- Kind / category: rule / coding-standards
- Language files: none. It holds no Rust text: its code example is pseudo-code, its names are general.
- Removed (harness or mod): none. Renames only: `rex-code-tdd`, `rex-code-tests-*`, `rex-code-spike`.
- Kept for one harness or model family: none
- Categorisation changes: none. Its text names `code-tdd`, `code-tests-*` and `code-spike` with no `open_when` item, as the source does; none was added.

### code-priorities

- Old name: rex-code-priorities
- Kind / category: rule / design
- Language files: none. The Root file row (Rust, Go, Python, JavaScript, TypeScript) and section Shape (the block in Rust `//!` and in a Python docstring) stay in `SKILL.md`: they show one rule in each language, Python text cannot get a file (contract 3), and moving only the Rust half would leave "Same lines in other language" with nothing to compare.
- Removed (harness or mod): none
- Kept for one harness or model family: none
- Categorisation changes: none

### code-smells

- Old name: rex-code-smells
- Kind / category: method / code-health
- Language files: `rust.md` (new), one section per source part: Lens files (sister label "unwrap/Result law", "smells in Rust form, clippy sweep", the pointer to `sweep.md`, the unwrap/expect test-file line), Report format (the 2 Rust sample rows), Lens 1 (rows bool not a predicate, `get_` prefix, stuttering, conversion prefix lies, primitive obsession), Lens 2 (rows Long fn, Divergent change, Speculative generality, Dead code, Temporary field, and the clippy block), Lens 3 (rows unwrap/expect, ordering dependency, stringly-typed seam, float, wall clock, brittle tests), Lens 4 (rows stale comment guard, commented-out code, stub that shipped, suppression outlived cause, deprecated API, test that does not run, unused or stale dep, dead cfg, stale doc example, and the Rust BLOCK line). Rows `get_` prefix, conversion prefix lies and dead cfg are Rust conventions only, so they have no neutral row. `sweep.md` (all Rust commands) kept its path, role topic -> language, language rust. Lens files and `SKILL.md` hold neutral wording of each other row. `description`: "rot in Rust" -> "rot" (D7).
- Removed (harness or mod): `sweep.md`: line `rex codebase --only code --with-context   # IF rex on PATH` (a `rex` command). `rot.md` row stale file comment: "IF `rex` on PATH, THEN `rex codebase --only code --with-context`" -> "IF a tool on PATH lists each code file with first sentence of its opening comment, THEN run it" (a `rex` command, reworded to what it lists). `rot.md` row lying SMELL flag: "IF `rex` on PATH, THEN `rex smells`. ELSE" removed, `grep -rn 'SMELL'` kept (a `rex` command).
- Kept for one harness or model family: none
- Categorisation changes: files: smells.md when "you look for smells in Rust form" -> "you look for smells" (file is neutral now, D7); sweep.md role topic -> language, language rust (whole file is Rust commands and the twin of no topic file, D7); + `{ path: rust.md, role: language, language: rust }`. Others unchanged.

### code-spike

- Old name: rex-code-spike
- Kind / category: method / design
- Language files: `rust.md` (new): "`unwrap` OK" of Rules. `SKILL.md` says "crash on error OK".
- Removed (harness or mod): none
- Kept for one harness or model family: none
- Categorisation changes: files: none -> [`{ path: rust.md, role: language, language: rust }`] (D7). Others unchanged.

### code-tdd

- Old name: rex-code-tdd
- Kind / category: method / testing
- Language files: `rust.md` (new, role language): the sentence "In Rust: stand-in = coarse test adapter behind trait, in contract or integration test." of `mocking.md`. Code twins, language ts (new): `tests-code.md` (the 3 TypeScript blocks of `tests.md`), `mocking-code.md` (the 2 TypeScript blocks of `mocking.md`), `interface-design-code.md` (the 2 TypeScript blocks of `interface-design.md`). Contract 3 allows TypeScript files for TypeScript text that exists. Each topic file keeps every rule as text and names its twin. `SKILL.md` got the Rust router line.
- Removed (harness or mod): none
- Kept for one harness or model family: none
- Categorisation changes: files: + `{ path: interface-design-code.md, role: code, language: ts }`, + `{ path: mocking-code.md, role: code, language: ts }`, + `{ path: tests-code.md, role: code, language: ts }`, + `{ path: rust.md, role: language, language: rust }` (D7 language split). kind, category, claims, scope, not_when, placement, intents, other files: unchanged.

### code-tests-contract-seams

- Old name: rex-code-tests-contract-seams
- Kind / category: rule / testing
- Language files: `rust.md` (new): `tests/contract/` tree, Cargo gotcha, `tests/contract/main.rs` mod lines, `cargo test --test contract`, the E0761 checkbox, `mockall`, the pointer to `examples.md`, `Ok` / `Err` variants, the Rust checklist forms (`<seam_name>.rs` + `mod` line, `matches!` or destructure). `examples.md` (all Rust code) kept its path, role topic -> language, language rust. `SKILL.md`: title loses "Rust"; neutral wording: mock library, success / each error, `tests/contract/` with one file for each seam. `description`: "Hard rules for Rust contract seam tests" -> "Hard rules for contract seam tests" (D7: skill no longer all Rust).
- Removed (harness or mod): the name of the example crate: `rex` is `tradebot` in `examples.md` (2 lines). No other word changed.
- Kept for one harness or model family: none
- Categorisation changes: files: examples.md role topic -> language, language rust (whole file is Rust code and the twin of no topic file, D7); + `{ path: rust.md, role: language, language: rust }`. Others unchanged.

### code-tests-fitness-functions

- Old name: rex-code-tests-fitness-functions
- Kind / category: rule / testing
- Language files: `rust.md` (new): `tests/fitness/` tree, Cargo gotcha, mod lines, `cargo test --test fitness`, E0761 checkbox, section Tool: `proptest` with `Cargo.toml` block, section Example tests (pointer to `examples.md`), `#[cfg(test)] mod tests`, Rust promotion steps (`#[cfg(test)]`, `proptest!`, `tests/fitness/<name>.rs`), `#[ignore]`, the `ProptestConfig` CI block, Rust checklist forms. `examples.md` (all Rust code) kept its path, role topic -> language, language rust. `SKILL.md`: title loses "Rust"; heading "Tool: `proptest`" -> "Tool: property-based testing"; neutral wording: property test, inline unit test, skip mark. `description`: "Rust fitness functions" -> "fitness functions", "with proptest" -> "with property tests" (D7).
- Removed (harness or mod): the name of the example crate: `rex` is `tradebot` in `examples.md` (1 line). No other word changed.
- Kept for one harness or model family: none
- Categorisation changes: files: examples.md role topic -> language, language rust (whole file is Rust code and the twin of no topic file, D7); + `{ path: rust.md, role: language, language: rust }`. Others unchanged.

### code-tests-integration-testing

- Old name: rex-code-tests-integration-testing
- Kind / category: rule / testing
- Language files: `rust.md` (new): `tests/integration/` tree, Cargo gotcha, mod lines, `cargo test --test integration`, E0761 checkbox, "f64 vs Decimal", default `cargo test --test integration`, section Example (pointer to `examples.md`), Rust checklist form. `real-funds-code.md` (new code twin of `real-funds.md`, language rust): the three Rust/cargo code requirements, the runbook template with cargo commands, the `#[ignore = "real funds"]` and `require_real_funds_ack()` checklist items. `real-funds.md` keeps every rule in neutral wording; its template keeps every line, with the 3 cargo commands as `<integration test command>` and `<flag that runs ignored tests>`. `examples.md` (all Rust code) kept its path, role topic -> language, language rust. `SKILL.md`: title loses "Rust". `description`: "Rust integration tests" -> "integration tests" (D7).
- Removed (harness or mod): the product prefix of two environment variables: `REX_PROD_API` is `PROD_API` and `REX_REAL_FUNDS` is `REAL_FUNDS`, in `SKILL.md` (2 lines), `real-funds.md` (7) and `real-funds-code.md` (8). The example crate `rex` is `tradebot` in `examples.md` (1 line). No other word changed.
- Kept for one harness or model family: none
- Categorisation changes: files: examples.md role topic -> language, language rust (whole file is Rust code and the twin of no topic file, D7); + `{ path: real-funds-code.md, role: code, language: rust }`; + `{ path: rust.md, role: language, language: rust }`. Others unchanged.

### code-tests-unit-testing

- Old name: rex-code-tests-unit-testing
- Kind / category: rule / testing
- Language files: `rust.md` (new): `#[cfg(test)] mod tests` placement + its example, `tokio::time::sleep`, `mockall` / `mockito`, the mocked-DB vs pure-fn block, `tests/fitness/<name>.rs`, `proptest` candidate, `orderbook::apply_update` + its block, section End-to-end example (all Rust), Rust checklist forms, and the item "`unwrap()` only inside test bodies" (a rule about a Rust construct only, so it has no neutral form). `SKILL.md`: title loses "Rust"; neutral wording: sleep, mock library, property test, inline next to code. `description`: "Rust unit tests" -> "unit tests" (D7).
- Removed (harness or mod): none
- Kept for one harness or model family: none
- Categorisation changes: files: none -> [`{ path: rust.md, role: language, language: rust }`] (D7). Others unchanged.

### code-validation-plan

- Old name: rex-code-validation-plan
- Kind / category: rule / design
- Language files: `rust.md` (new): "Exact `assert_eq!`" of Trace rules, and the Rust test of trace V2 from `examples.md`. `SKILL.md` says "Exact equality assert"; `examples.md` keeps the trace and says what its test asserts. Example identifiers such as `SyncError::SequenceGap` stay: they name a plan row, not a rule.
- Removed (harness or mod): none
- Kept for one harness or model family: none
- Categorisation changes: files: + `{ path: rust.md, role: language, language: rust }` (D7). Others unchanged.

### codex-adversarial-review

- Old name: rex-codex-adversarial-review
- Kind / category: method / review
- Language files: none
- Removed (harness or mod): SKILL.md Words "Grid agent: One of 20 agent types of plugin `super-rex`. Name: `super-rex:model-<tier>-effort-<level>`. `rex oms` prints it with no `super-rex:` prefix." removed, and "Fallback agent: Grid agent that is challenger ..." becomes "Sub-agent that is challenger ... Step 1 gives its tier + level."; Output file "In job: `.rex/plans/<job ID>/<role>.md` (store folder, not in Git)." removed (mod folder); `SCRATCH` "Scratchpad folder of session" becomes "Temp folder that your session gives" (harness feature name); Step 1 block `rex oms --intelligence high --reliability high --consequence <consequence> --verification medium [--duration <v>] [--budget <v>] [--autonomy <v>]` replaced by the choice that command prints, written out: tier `high` at level `high`, consequence `high` gives tier `xhigh`, budget `low` gives tier `medium`, budget `medium` caps tier at `high`, autonomy `high` gives level `xhigh` when budget and duration are not `low` or `medium` (read from `rex oms` of rex 0.18.0, oms version 2, over all 192 cases of consequence x budget x autonomy x duration), and "ELSE leave flag out" goes with the command; "`rex oms` gives it only IF consequence = `high`" becomes "use it only IF consequence = `high`"; "Start fallback agent with Agent tool. `subagent_type` = `super-rex:` + grid agent of `agent=` line." becomes "Start fallback agent as sub-agent on model of that tier, at that level."; "IF you have no Agent tool" becomes "IF you cannot start sub-agent"; Step 3 block "IF you work inside SuperRex job, THEN: Brief obeys template of `orchestration-builder/stages/3-orchestration/briefs.md` ... Mod adds tag block, tier text, and a Return part ..." removed (mod, and `orchestration-builder` is not copied, D11); "Brief obeys `rex-agent-prompting/SKILL.md` + its tier file for that grid agent." becomes "Read `agent-prompting/SKILL.md` + its tier file for tier of fallback agent: brief obeys them."; Step 5 "with SendMessage" becomes "as message" (Claude Code tool), "same grid agent" becomes "agent of same tier + level"; Step 6 "name of grid agent" becomes "tier + level of fallback agent"; description "(Codex, ELSE grid agent)" moves to when_to_use as "Challenger: Codex CLI, ELSE sub-agent." (D6 and the 60-word limit).
- Kept for one harness or model family: SKILL.md, all Codex CLI text: item 1 of the step list at the top, the Words `Challenger` and `Fallback agent`, Rules on `--sandbox read-only` and `--full-auto`, Step 1 items 1 to 4 (`command -v codex`), the `codex exec` blocks of Step 3 and Step 5 with their checklists (`thread_id`, `model_reasoning_effort`, `--last`), and the `## Failure` table (`codex login`); when_to_use says "Challenger: Codex CLI, ELSE sub-agent."; the skill name keeps `codex` (old name less `rex-`).
- Categorisation changes: kind, category, claims, placement and intents same as source; open_when: `{ skill: rex-agent-prompting, when: "you write a fallback brief" }` -> `{ skill: agent-prompting, ... }`, reason rename; `{ skill: orchestration-builder, file: stages/3-orchestration/briefs.md, when: "inside a job" }` -> removed, reason D11 (skill not copied) and D6.

### communicate-clearly

- Old name: none. Written for this library. super-rex holds no original, so the tables `## Headings` and `## Spans kept` have no row for it.
- Kind / category: method / agent-instructions
- Language files: none. It holds no code and no text for one programming language.
- Removed (harness or mod): none. It names no agent tool, no vendor and no orchestrator.
- Kept for one harness or model family: none
- Categorisation changes: metadata written new: kind `method`, category `agent-instructions`, claims `activity: [document]`, placement `full`, not_when "Reader is an agent, or text is code, a skill, or a prompt.", intents "reword dense or garbled answer in plain sentences", "rephrase answer in plain words for person", "put answer in plain English for person", files `{ path: frameworks.md, role: topic, when: "before you choose a framework" }`, open_when `{ skill: simplify, when: "result must be short, or you cannot see what reader misses" }`. Kind, category and claim are those of `simplify`, its nearest neighbour: each of the two is a staged way of working that writes text for a person. The vocabulary has no category for such text and this skill adds no term, so `agent-instructions` is the nearest one. The first 30 words of the description and the intents avoid the words "write", "report", "result", "framework", "into", "explain" and "to", which the needs of code tasks and of briefs for agents often hold, because lookup C matches every word of a need and this skill must not enter the keyword answers of such a task. A review of the skill changed them once more, for the same reason: a word that only this skill holds makes it the one keyword answer of each need that holds that word and no better match. The first header held "say", "summary", "model", "named", "slots", "other" and "so", and needs such as "serialize the data model to JSON" and "named arguments for the constructor" found the skill. The header now holds the words of its purpose ("dense", "garbled", "answer", "plain", "person", "sentences", "jargon") and the verbs "reword" and "rephrase", which no other skill holds and few code needs hold. "clarify" was left out later (see below). The owner then asked that a need such as "say this in plain English" find the skill. `when_to_use` now holds the phrase "say this in plain English" (the keyword lookup does not read `when_to_use`, and `Use when text is dense or garbled` lost "for a person" to stay inside the 60 words of rule H9), and the third intent "clarify garbled answer for person" gives way to "put answer in plain English for person", a phrase without "say", because "say" drew the skill into needs such as "say hello from the command line". Measured over 28 needs that must find it and 140 that must not: 24 found and 14 false hits, against 24 and 15 before. Keeping "clarify" as a fourth intent also held 24 and 14, but it added the item `codex-adversarial-review` to the recorded answer of "a summary of the job in plain sentences for the user".

### code-bdd

- Old name: none. Written for this library. super-rex holds no original, so the tables `## Headings` and `## Spans kept` have no row for it. The owner asked for it to be written in the style of `skill-language`.
- Kind / category: method / testing
- Language files: `rust.md` and `ts.md`, the form of the scenario rules in each language. `SKILL.md` and `examples.md` hold no code; `examples.md` holds Gherkin, which is no programming language.
- Removed (harness or mod): none. It names no agent tool, no vendor and no orchestrator.
- Kept for one harness or model family: none
- Categorisation changes: metadata written new: kind `method`, category `testing`, claims `activity: [build, fix]`, placement `full`, scope `writes_code: [true]`, not_when "The task writes no code, or changes no behavior that a user or caller can see.", files `examples.md` (topic), `rust.md` and `ts.md` (language), open_when `{ skill: code-tdd, when: "a scenario fails and you build the code under it" }` and `{ skill: code-tests-integration-testing, when: "an acceptance test needs a real outside service" }`, because the body sends the reader to both. Kind, category and claims are those of `code-tdd`, its nearest neighbour, so a build or fix task finds both.

### agent-orchestration

- Old name: none. Written for this library from evidence: the Freehand paper (arXiv 2612.02442), 38 other studies and engineering reports, and the vendor prompt guides that the prompt research of super-code read. The owner asked for it to be written in the style of `skill-language`, with freehand as the default pattern, and for a sense-check by Fable 5.2; the 28 findings of that review are in this version. It takes the method menu, the load-per-agent rules and the challenger rule of super-rex `orchestration-builder`, `orchestration-master` and `rex-deliver`, without their mod tools, grid agents, brief lint or job stages.
- Kind / category: method / agent-instructions
- Language files: none.
- Removed (harness or mod): none. It names vendor venues and models on purpose: choosing them is its job.
- Kept for one harness or model family: `routing.md` holds one table for each venue (Claude Code, Codex, Antigravity).
- Categorisation changes: metadata written new: kind `method`, category `agent-instructions`, claims `touches: [sub-agent, trade-offs]`, placement `full`, files `patterns.md`, `routing.md` and `sources.md` (topic), open_when `agent-prompting`, `prompt-validation` and `codex-adversarial-review`. Verbatim quotes of its sources 1-39 are in `docs/research/orchestration-evidence.md`.
- Changes to other skills: `agent-prompting` maps its tiers to `frontier`, `mid` and `small`, and links to `agent-orchestration`. `codex-adversarial-review` uses Codex as challenger only when its model is of tier `frontier`, because a weak reviewer of another vendor finds no more than a fresh review by the same model (source 22). The last mod word of `codex-adversarial-review`, "plan job", is gone from its `when_to_use`, its intents and its Words.

### prompt-validation

- Old name: none. Written for this library. super-rex holds no original. The owner asked for it to be written in the style of `skill-language`.
- Kind / category: method / design
- Language files: none. It holds no code and no text for one programming language.
- Removed (harness or mod): none. It names no agent tool, no vendor and no orchestrator.
- Kept for one harness or model family: none
- Categorisation changes: metadata written new: kind `method`, category `design`, claims `activity: [design, review]` and `artefact: [plan]`, placement `full`, no scope (it applies to any prompt, code or not), files `examples.md` (topic), no open_when. The span `${TMPDIR:-/tmp}/validation-<task-slug>-<yyyymmdd-hhmm>.md` names the temporary file of the skill, outside every library and repo.

### gap-ts

- Old name: rex-gap-ts
- Kind / category: rule / coding-standards
- Language files: none. Decision by D7: a whole skill for one language (TypeScript), because all of it is. Each rule is a rule for TypeScript code. The Rust snippet beside each rule shows the protection that defines the gap. It is not a rule for Rust code, so it stays. The skill keeps `claims.facts: { writes_code: true, languages: [ts] }` and gets no language file. "Rust code rulebooks (`rex-code-*`)" -> "Code rulebooks (`code-*`)", "a Rust rulebook" -> "a code rulebook", `when_to_use` "a Rust code rulebook" -> "a code rulebook": the rulebooks are no longer Rust only (D7).
- Removed (harness or mod): none
- Kept for one harness or model family: none
- Categorisation changes: none. Decision: `gap-ts` stays a whole skill for one language, TypeScript, and keeps `claims.facts: { writes_code: true, languages: [ts] }` with no language file, because all of it is for TypeScript (D7): each rule is a rule for TypeScript code, and the Rust snippet beside each rule shows the protection that defines the gap, not a rule for Rust code.

### grill-me

- Old name: rex-grill-me
- Kind / category: method / design
- Language files: none
- Removed (harness or mod): none (the source header had no harness key and the body names no harness)
- Kept for one harness or model family: none
- Categorisation changes: metadata: none -> new map: kind `method`, category `design`, claims `activity: [design]` + `artefact: [plan]`, placement `full`, not_when "No person answers questions during the task.", intents "grill me on a plan or design", "stress-test a plan with the user", "resolve each decision of a design one at a time"; it follows `code-design-sketch` (method / design / activity design / artefact plan), without its scope `writes_code: [true]` because a plan or design to grill need not be code, and with a not_when because the skill interviews a person.

### mermaid-diagrams

- Old name: rex-mermaid-diagrams
- Kind / category: tool / diagrams
- Language files: none
- Removed (harness or mod): none (rename of the 7 spans `rex-mermaid-diagrams/references/<file>.md` to `mermaid-diagrams/references/<file>.md` only; the 7 reference files are byte-identical to the source)
- Kept for one harness or model family: none
- Categorisation changes: none (kind, category, claims, placement, intents and files identical to source)

### pr-review

- Old name: rex-pr-review
- Kind / category: method / review
- Language files: none
- Removed (harness or mod): header keys `disable-model-invocation: false` and `user-invocable: true` (D6); Stage 1 `rex job show "$JOB"   # request + class` removed (rex command; the request now comes from caller or pull request body, the rule of the old no-`rex` line); comment "full hash: rex worktree add takes no other" becomes "full hash"; "Make review dir with one plain command, its values written out: no `;`, `||`, `$(…)`, or variable in it. `rex worktree` checks its own arguments." becomes "Make review dir:" (the rule served the argument check of `rex worktree` only); `rex worktree add <ROOT> <DIR> <HEAD>` becomes `git worktree add --detach "$DIR" "$HEAD"` (the old no-`rex` command, now the only one); "`JOB` is optional. IF there is no `JOB`, THEN skip `rex job show`." becomes "`JOB` is optional."; "IF no `rex`, THEN skip `rex job show`. Take request from caller or from pull request body. Make review dir with `git worktree add ...`, and remove it with `git worktree remove "$DIR"`." becomes "Take request from caller or from pull request body." (its git commands are now the main path); Stage 5 step 3 "`rex worktree remove` never uses `--force`." becomes "Never use `--force`.", and `rex worktree remove <ROOT> <DIR>` becomes `git worktree remove "$DIR"`.
- Kept for one harness or model family: none
- Categorisation changes: none (kind, category, claims, placement and intents identical to source)

### simplify

- Old name: rex-simplify
- Kind / category: method / agent-instructions
- Language files: none
- Removed (harness or mod): header keys `argument-hint: "[file or text] [for <reader>]"`, `disable-model-invocation: false`, `user-invocable: true` (D6; the Inputs table keeps content and audience); SKILL.md lines "Read it with `rex_skill`: `name` = `rex-simplify`, `file` = `how-to.md`." and "IF you have no `rex_skill` tool, THEN read `how-to.md` in folder of this skill." removed (mod tool; the line before them says: read `simplify/how-to.md` IN FULL); how-to.md stage 2 "Start test reader with Agent tool. Give only these arguments:" and its table (`subagent_type` = `super-rex:model-low-effort-low`, `description` = `Cold read`, `prompt` = reader brief) become "Start test reader as sub-agent of low tier, at effort level `low`. Give it only reader brief below. Fill its 2 slots." (Claude Code tool fields and a grid agent; `description` is a label of that tool with no rule); "Other grid agent: your choice." becomes "Other tier or level: your choice."; "IF Agent tool has no such agent, THEN `subagent_type` = `general-purpose` + `model` = `haiku`." becomes "IF you cannot set effort level, THEN start general sub-agent on model of low tier."; "IF start fails with `rex brief check (1 of 1)`, THEN start agent again with same brief. Second start passes." removed (message of a SuperRex hook that does not exist outside the mod).
- Kept for one harness or model family: none
- Added with `communicate-clearly`: SKILL.md gains the section "This skill or `communicate-clearly`" (3 lines: when to use which skill, and that both can run in sequence), and the header gains open_when `{ skill: communicate-clearly, when: "content is dense or garbled, and its facts are all there" }`, because the new section sends the reader to that skill. The source has neither.
- Categorisation changes: metadata: none -> new map: kind `method`, category `agent-instructions`, claims `activity: [document]`, placement `full`, intents "simplify a report or explanation for a person", "make a document clear and short", "find where a reader gets lost in a text", files `{ path: how-to.md, role: topic, when: "before you start any stage" }`; it follows `skill-language` (category `agent-instructions`, the skill on how text is written, which also covers text for a person), with kind `method` as in `pr-review` because simplify is a staged way of working, not a set of standards; the vocabulary has no category for writing for a person, so `agent-instructions` is the nearest term.

### skill-language

- Old name: rex-skill-language
- Kind / category: rule / agent-instructions
- Language files: none
- Removed (harness or mod): METADATA "skill of `plugin/library/`, or repo skill of `.rex/skills/`" becomes "skill of skill library, or repo skill of skill folder of repo" (plugin folder and mod folder); "A person cannot call it by slash command." becomes "Person cannot call it as command." (harness feature); "Agents read it with `rex_skill`." becomes "Agents read it from library." (mod tool); new line "Library check: check that library runs on skill folder." defines the term one time (rule of STRUCTURE); "Each rule names the check of `rex skills check` that finds a breach." becomes "Each rule names the ID that library check prints for a breach."; "`plugin/vocab/terms.json`" becomes "vocabulary file `vocab/terms.json` of library"; "`rex skills check` prints the allowed terms" becomes "library check prints the allowed terms"; "run `rex skills check <skill folder>`" becomes "run library check on skill folder"; M14 row "Runs only with `rex skills check --pool <folder>`." becomes "Runs only when library check gets pool of other skills."; last rule "only with `--pool`" and "With no `--pool`" become "only with pool" and "With no pool". The reworded lines drop articles (CUT) to stay under the B5 limit of 1,500 words (1,489). Then, when `check` came to run M14 on every check with the embedded library as its pool: the M14 row "Runs only when library check gets pool of other skills." becomes "over checked skills + library skills", and the last rule drops "and only with pool: give a folder of other skills. With no pool, check prints a warning that it skipped M14. A search over less than 1,000 skills (checked skills + pool) also gives a warning." for "In that search, checked skill replaces library skill of same name.", because the check takes no pool and prints neither warning; the text gets shorter, so it stays under the B5 limit.
- Kept for one harness or model family: none
- Categorisation changes: none (kind, category, claims, placement and intents identical to source)

## Intent phrases

`super-skills check library` runs rule M14 on every skill: each phrase of `intents` must find its own skill in the top five of a keyword search among the checked skills and the embedded library, where each checked skill hides the embedded skill of its name. Each of the phrases of the 29 skills passes, so no phrase was changed for M14. A phrase changed for M14 later is listed here, with its old and new text.

## Headings

| Original file | Original heading | New file | New heading or reason |
| --- | --- | --- | --- |
| library/rex-code-commenting/examples.md | Comment examples | code-commenting/examples.md | Comment examples |
| library/rex-code-commenting/examples.md | Plain English (Iron law #3) | code-commenting/examples.md | Plain English (Iron law #3) |
| library/rex-code-commenting/examples.md | Quotables (carry these) | code-commenting/examples.md | Quotables (carry these) |
| library/rex-code-commenting/module-comments.md | Module comment: place for each language | code-commenting/module-comments.md | Module comment: place for each language |
| library/rex-code-commenting/SKILL.md | Code Commenting — Hard Rules | code-commenting/SKILL.md | Code Commenting — Hard Rules |
| library/rex-code-commenting/SKILL.md | Decision flow | code-commenting/SKILL.md | Decision flow |
| library/rex-code-commenting/SKILL.md | Ergonomics check | code-commenting/SKILL.md | Ergonomics check |
| library/rex-code-commenting/SKILL.md | Files of this skill | code-commenting/SKILL.md | Files of this skill |
| library/rex-code-commenting/SKILL.md | Forbidden — delete on sight | code-commenting/SKILL.md | Forbidden — delete on sight |
| library/rex-code-commenting/SKILL.md | Iron law #1 — best comment is no comment | code-commenting/SKILL.md | Iron law #1 — best comment is no comment |
| library/rex-code-commenting/SKILL.md | Iron law #2 — comment only WHY non-obvious, NEVER WHAT | code-commenting/SKILL.md | Iron law #2 — comment only WHY non-obvious, NEVER WHAT |
| library/rex-code-commenting/SKILL.md | Iron law #3 — plain English anyone can read | code-commenting/SKILL.md | Iron law #3 — plain English anyone can read |
| library/rex-code-commenting/SKILL.md | Maintenance discipline | code-commenting/SKILL.md | Maintenance discipline |
| library/rex-code-commenting/SKILL.md | Module comment: every file, every language | code-commenting/SKILL.md | Module comment: every file, every language |
| library/rex-code-commenting/SKILL.md | Permitted — narrow whitelist | code-commenting/SKILL.md | Permitted — narrow whitelist |
| library/rex-code-commenting/SKILL.md | Self-document first (try in order) | code-commenting/SKILL.md | Self-document first (try in order) |
| library/rex-code-ergonomics/examples.md | Comments | code-ergonomics/examples.md | Comments |
| library/rex-code-ergonomics/examples.md | Function signatures | code-ergonomics/examples.md | Function signatures |
| library/rex-code-ergonomics/examples.md | Iterators | code-ergonomics/examples.md | Iterators |
| library/rex-code-ergonomics/examples.md | Lifetimes — minimize | code-ergonomics/examples.md | Lifetimes — minimize |
| library/rex-code-ergonomics/examples.md | Names | code-ergonomics/examples.md | Names |
| library/rex-code-ergonomics/examples.md | Option / Result combinators | code-ergonomics/examples.md | Option / Result combinators |
| library/rex-code-ergonomics/examples.md | Rust ergonomics examples | code-ergonomics/examples.md | Rust ergonomics examples |
| library/rex-code-ergonomics/examples.md | Traits | code-ergonomics/examples.md | Traits |
| library/rex-code-ergonomics/examples.md | Types — newtype the domain | code-ergonomics/examples.md | Types — newtype the domain |
| library/rex-code-ergonomics/SKILL.md | Async traps | code-ergonomics/rust.md | Async traps |
| library/rex-code-ergonomics/SKILL.md | Checklist before commit | code-ergonomics/SKILL.md | Checklist before commit |
| library/rex-code-ergonomics/SKILL.md | Checklist before commit | code-ergonomics/rust.md | Checklist before commit |
| library/rex-code-ergonomics/SKILL.md | Comments | code-ergonomics/SKILL.md | Comments |
| library/rex-code-ergonomics/SKILL.md | Comments | code-ergonomics/rust.md | Comments |
| library/rex-code-ergonomics/SKILL.md | Derive everything safe | code-ergonomics/rust.md | Derive everything safe |
| library/rex-code-ergonomics/SKILL.md | Errors + panics | code-ergonomics/SKILL.md | Errors + panics |
| library/rex-code-ergonomics/SKILL.md | Errors + panics | code-ergonomics/rust.md | Errors + panics |
| library/rex-code-ergonomics/SKILL.md | Function signatures | code-ergonomics/SKILL.md | Function signatures |
| library/rex-code-ergonomics/SKILL.md | Function signatures | code-ergonomics/rust.md | Function signatures |
| library/rex-code-ergonomics/SKILL.md | Iterators | code-ergonomics/SKILL.md | Iterators |
| library/rex-code-ergonomics/SKILL.md | Iterators | code-ergonomics/rust.md | Iterators |
| library/rex-code-ergonomics/SKILL.md | Lifetimes — minimize | code-ergonomics/rust.md | Lifetimes — minimize |
| library/rex-code-ergonomics/SKILL.md | Methods on types (locality) | code-ergonomics/SKILL.md | Methods on types (locality) |
| library/rex-code-ergonomics/SKILL.md | Methods on types (locality) | code-ergonomics/rust.md | Methods on types (locality) |
| library/rex-code-ergonomics/SKILL.md | Module organization | code-ergonomics/SKILL.md | Module organization |
| library/rex-code-ergonomics/SKILL.md | Module organization | code-ergonomics/rust.md | Module organization |
| library/rex-code-ergonomics/SKILL.md | Names | code-ergonomics/SKILL.md | Names |
| library/rex-code-ergonomics/SKILL.md | Names | code-ergonomics/rust.md | Names |
| library/rex-code-ergonomics/SKILL.md | Option / Result combinators | code-ergonomics/rust.md | Option / Result combinators |
| library/rex-code-ergonomics/SKILL.md | Rust Ergonomics — Hard Rules | code-ergonomics/SKILL.md | Code Ergonomics — Hard Rules |
| library/rex-code-ergonomics/SKILL.md | Rust Ergonomics — Hard Rules | code-ergonomics/rust.md | Code Ergonomics: Rust |
| library/rex-code-ergonomics/SKILL.md | String types — pick right one | code-ergonomics/rust.md | String types — pick right one |
| library/rex-code-ergonomics/SKILL.md | Traits | code-ergonomics/SKILL.md | Traits |
| library/rex-code-ergonomics/SKILL.md | Traits | code-ergonomics/rust.md | Traits |
| library/rex-code-ergonomics/SKILL.md | Types — newtype the domain | code-ergonomics/SKILL.md | Types — newtype the domain |
| library/rex-code-ergonomics/SKILL.md | Types — newtype the domain | code-ergonomics/rust.md | Types — newtype the domain |
| library/rex-code-error-writing/examples.md | anyhow — bins + scripts only | code-error-writing/examples.md | anyhow — bins + scripts only |
| library/rex-code-error-writing/examples.md | Collect Results | code-error-writing/examples.md | Collect Results |
| library/rex-code-error-writing/examples.md | Common patterns | code-error-writing/examples.md | Common patterns |
| library/rex-code-error-writing/examples.md | Doc comments on errors | code-error-writing/examples.md | Doc comments on errors |
| library/rex-code-error-writing/examples.md | Free `?` via thiserror From | code-error-writing/examples.md | Free `?` via thiserror From |
| library/rex-code-error-writing/examples.md | Map external error to your variant | code-error-writing/examples.md | Map external error to your variant |
| library/rex-code-error-writing/examples.md | Multi-source error (no `#[from]`) | code-error-writing/examples.md | Multi-source error (no `#[from]`) |
| library/rex-code-error-writing/examples.md | Option → Result | code-error-writing/examples.md | Option → Result |
| library/rex-code-error-writing/examples.md | Pattern: enum per module/concept | code-error-writing/examples.md | Pattern: enum per module/concept |
| library/rex-code-error-writing/examples.md | Rust error examples | code-error-writing/examples.md | Rust error examples |
| library/rex-code-error-writing/examples.md | thiserror — default | code-error-writing/examples.md | thiserror — default |
| library/rex-code-error-writing/examples.md | Transparent wrap | code-error-writing/examples.md | Transparent wrap |
| library/rex-code-error-writing/SKILL.md | anyhow — bins + scripts only | code-error-writing/SKILL.md | Context errors — bins + scripts only |
| library/rex-code-error-writing/SKILL.md | anyhow — bins + scripts only | code-error-writing/rust.md | anyhow — bins + scripts only |
| library/rex-code-error-writing/SKILL.md | Checklist | code-error-writing/SKILL.md | Checklist |
| library/rex-code-error-writing/SKILL.md | Checklist | code-error-writing/rust.md | Checklist |
| library/rex-code-error-writing/SKILL.md | Common patterns | code-error-writing/rust.md | Common patterns |
| library/rex-code-error-writing/SKILL.md | Doc comments on errors | code-error-writing/SKILL.md | Doc comments on errors |
| library/rex-code-error-writing/SKILL.md | Doc comments on errors | code-error-writing/rust.md | Doc comments on errors |
| library/rex-code-error-writing/SKILL.md | Error chain reads top-down | code-error-writing/SKILL.md | Error chain reads top-down |
| library/rex-code-error-writing/SKILL.md | Error messages — habitability | code-error-writing/SKILL.md | Error messages — habitability |
| library/rex-code-error-writing/SKILL.md | Error messages — habitability | code-error-writing/rust.md | Error messages — habitability |
| library/rex-code-error-writing/SKILL.md | Forbidden — fix on sight | code-error-writing/SKILL.md | Forbidden — fix on sight |
| library/rex-code-error-writing/SKILL.md | Forbidden — fix on sight | code-error-writing/rust.md | Forbidden — fix on sight |
| library/rex-code-error-writing/SKILL.md | Free `?` via thiserror From | code-error-writing/rust.md | Free `?` via thiserror From |
| library/rex-code-error-writing/SKILL.md | Hard rules | code-error-writing/SKILL.md | Hard rules |
| library/rex-code-error-writing/SKILL.md | Iron rule | code-error-writing/SKILL.md | Iron rule |
| library/rex-code-error-writing/SKILL.md | Iron rule | code-error-writing/rust.md | Iron rule |
| library/rex-code-error-writing/SKILL.md | Migration: anyhow → thiserror | code-error-writing/SKILL.md | Migration: context errors → typed errors |
| library/rex-code-error-writing/SKILL.md | Migration: anyhow → thiserror | code-error-writing/rust.md | Migration: anyhow → thiserror |
| library/rex-code-error-writing/SKILL.md | panic vs Result — decision | code-error-writing/SKILL.md | Crash vs returned error — decision |
| library/rex-code-error-writing/SKILL.md | panic vs Result — decision | code-error-writing/rust.md | panic vs Result — decision |
| library/rex-code-error-writing/SKILL.md | Rules | code-error-writing/SKILL.md | Rules |
| library/rex-code-error-writing/SKILL.md | Rules | code-error-writing/rust.md | Rules |
| library/rex-code-error-writing/SKILL.md | Rust Error Writing — Hard Rules | code-error-writing/SKILL.md | Error Writing — Hard Rules |
| library/rex-code-error-writing/SKILL.md | Rust Error Writing — Hard Rules | code-error-writing/rust.md | Error Writing: Rust |
| library/rex-code-error-writing/SKILL.md | thiserror — default | code-error-writing/SKILL.md | Typed errors — default |
| library/rex-code-error-writing/SKILL.md | thiserror — default | code-error-writing/rust.md | thiserror — default |
| library/rex-code-error-writing/SKILL.md | Transparent wrap | code-error-writing/rust.md | Transparent wrap |
| library/rex-code-error-writing/SKILL.md | When OK | code-error-writing/SKILL.md | When OK |
| library/rex-code-essentials/SKILL.md | Code essentials | code-essentials/SKILL.md | Code essentials |
| library/rex-code-essentials/SKILL.md | Comments: `rex-code-commenting` | code-essentials/SKILL.md | Comments: `code-commenting` |
| library/rex-code-essentials/SKILL.md | Errors: `rex-code-error-writing` | code-essentials/SKILL.md | Errors: `code-error-writing` |
| library/rex-code-essentials/SKILL.md | Errors: `rex-code-error-writing` | code-essentials/rust.md | Errors: `code-error-writing` |
| library/rex-code-essentials/SKILL.md | Names and types: `rex-code-ergonomics` | code-essentials/SKILL.md | Names and types: `code-ergonomics` |
| library/rex-code-essentials/SKILL.md | Names and types: `rex-code-ergonomics` | code-essentials/rust.md | Names and types: `code-ergonomics` |
| library/rex-code-essentials/SKILL.md | Simplicity: `rex-code-philosophy` | code-essentials/SKILL.md | Simplicity: `code-philosophy` |
| library/rex-code-external-libraries/SKILL.md | Add command | code-external-libraries/rust.md | Add command |
| library/rex-code-external-libraries/SKILL.md | Anti-patterns | code-external-libraries/rust.md | Anti-patterns |
| library/rex-code-external-libraries/SKILL.md | Checklist before commit | code-external-libraries/SKILL.md | Checklist before commit |
| library/rex-code-external-libraries/SKILL.md | Checklist before commit | code-external-libraries/rust.md | Checklist before commit |
| library/rex-code-external-libraries/SKILL.md | Forbidden — fix on sight | code-external-libraries/SKILL.md | Forbidden — fix on sight |
| library/rex-code-external-libraries/SKILL.md | Forbidden — fix on sight | code-external-libraries/rust.md | Forbidden — fix on sight |
| library/rex-code-external-libraries/SKILL.md | Iron rule | code-external-libraries/SKILL.md | Iron rule |
| library/rex-code-external-libraries/SKILL.md | Iron rule | code-external-libraries/rust.md | Iron rule |
| library/rex-code-external-libraries/SKILL.md | Ordering | code-external-libraries/SKILL.md | Ordering |
| library/rex-code-external-libraries/SKILL.md | Ordering | code-external-libraries/rust.md | Ordering |
| library/rex-code-external-libraries/SKILL.md | Rust External Libraries — Hard Rules | code-external-libraries/SKILL.md | External Libraries — Hard Rules |
| library/rex-code-external-libraries/SKILL.md | Rust External Libraries — Hard Rules | code-external-libraries/rust.md | External Libraries: Rust |
| library/rex-code-external-libraries/SKILL.md | Step 1 — find latest stable | code-external-libraries/SKILL.md | Step 1 — find latest stable |
| library/rex-code-external-libraries/SKILL.md | Step 1 — find latest stable | code-external-libraries/rust.md | Step 1 — find latest stable |
| library/rex-code-external-libraries/SKILL.md | Step 2 — features | code-external-libraries/SKILL.md | Step 2 — features |
| library/rex-code-external-libraries/SKILL.md | Step 2 — features | code-external-libraries/rust.md | Step 2 — features |
| library/rex-code-external-libraries/SKILL.md | Step 3 — unfamiliar crate: make sure of API | code-external-libraries/SKILL.md | Step 3 — unfamiliar library: make sure of API |
| library/rex-code-external-libraries/SKILL.md | Step 3 — unfamiliar crate: make sure of API | code-external-libraries/rust.md | Step 3 — unfamiliar crate: make sure of API |
| library/rex-code-external-libraries/SKILL.md | Workspace inheritance | code-external-libraries/SKILL.md | Workspace inheritance |
| library/rex-code-external-libraries/SKILL.md | Workspace inheritance | code-external-libraries/rust.md | Workspace inheritance |
| library/rex-code-failure-policy/audit.md | Audit sweep | code-failure-policy/audit.md | Audit sweep |
| library/rex-code-failure-policy/audit.md | Audit sweep | code-failure-policy/audit-code.md | Audit sweep: Rust |
| library/rex-code-failure-policy/failure-table.md | Failure table in plan | code-failure-policy/failure-table.md | Failure table in plan |
| library/rex-code-failure-policy/SKILL.md | Checklist | code-failure-policy/SKILL.md | Checklist |
| library/rex-code-failure-policy/SKILL.md | Class lives on error type | code-failure-policy/SKILL.md | Class lives on error type |
| library/rex-code-failure-policy/SKILL.md | Class lives on error type | code-failure-policy/rust.md | Class lives on error type |
| library/rex-code-failure-policy/SKILL.md | Failure Policy — Hard Rules | code-failure-policy/SKILL.md | Failure Policy — Hard Rules |
| library/rex-code-failure-policy/SKILL.md | Files of this skill | code-failure-policy/SKILL.md | Files of this skill |
| library/rex-code-failure-policy/SKILL.md | HALT | code-failure-policy/SKILL.md | HALT |
| library/rex-code-failure-policy/SKILL.md | One supervisor | code-failure-policy/SKILL.md | One supervisor |
| library/rex-code-failure-policy/SKILL.md | One supervisor | code-failure-policy/rust.md | One supervisor |
| library/rex-code-failure-policy/SKILL.md | Pick class | code-failure-policy/SKILL.md | Pick class |
| library/rex-code-failure-policy/SKILL.md | REJECT | code-failure-policy/SKILL.md | REJECT |
| library/rex-code-failure-policy/SKILL.md | RESET | code-failure-policy/SKILL.md | RESET |
| library/rex-code-failure-policy/SKILL.md | RETRY | code-failure-policy/SKILL.md | RETRY |
| library/rex-code-failure-policy/SKILL.md | RETRY | code-failure-policy/rust.md | RETRY |
| library/rex-code-failure-policy/SKILL.md | Words | code-failure-policy/SKILL.md | Words |
| library/rex-code-folder-management/audit.md | AUDIT | code-folder-management/audit.md | AUDIT |
| library/rex-code-folder-management/audit.md | AUDIT | code-folder-management/audit-code.md | AUDIT: Rust |
| library/rex-code-folder-management/audit.md | Report | code-folder-management/audit.md | Report |
| library/rex-code-folder-management/move.md | MOVE | code-folder-management/move.md | MOVE |
| library/rex-code-folder-management/move.md | MOVE | code-folder-management/move-code.md | MOVE: Rust |
| library/rex-code-folder-management/SKILL.md | Ergonomics check | code-folder-management/SKILL.md | Ergonomics check |
| library/rex-code-folder-management/SKILL.md | Files of this skill | code-folder-management/SKILL.md | Files of this skill |
| library/rex-code-folder-management/SKILL.md | Folder Management — Hard Rules | code-folder-management/SKILL.md | Folder Management — Hard Rules |
| library/rex-code-folder-management/SKILL.md | ONE-CHILD FIX | code-folder-management/SKILL.md | ONE-CHILD FIX |
| library/rex-code-folder-management/SKILL.md | RULES: imports + visibility | code-folder-management/SKILL.md | RULES: imports + visibility |
| library/rex-code-folder-management/SKILL.md | RULES: imports + visibility | code-folder-management/rust.md | RULES: imports + visibility |
| library/rex-code-folder-management/SKILL.md | RULES: names | code-folder-management/SKILL.md | RULES: names |
| library/rex-code-folder-management/SKILL.md | RULES: names | code-folder-management/rust.md | RULES: names |
| library/rex-code-folder-management/SKILL.md | RULES: placement | code-folder-management/SKILL.md | RULES: placement |
| library/rex-code-folder-management/SKILL.md | RULES: tree | code-folder-management/SKILL.md | RULES: tree |
| library/rex-code-folder-management/SKILL.md | RULES: tree | code-folder-management/rust.md | RULES: tree |
| library/rex-code-folder-management/SKILL.md | SPLIT | code-folder-management/SKILL.md | SPLIT |
| library/rex-code-folder-management/SKILL.md | Words | code-folder-management/SKILL.md | Words |
| library/rex-code-folder-management/SKILL.md | Words | code-folder-management/rust.md | Words |
| library/rex-code-philosophy/SKILL.md | APIs + parsing | code-philosophy/SKILL.md | APIs + parsing |
| library/rex-code-philosophy/SKILL.md | Code Philosophy — Grug + Gabriel | code-philosophy/SKILL.md | Code Philosophy — Grug + Gabriel |
| library/rex-code-philosophy/SKILL.md | Complexity rules | code-philosophy/SKILL.md | Complexity rules |
| library/rex-code-philosophy/SKILL.md | Concurrency | code-philosophy/SKILL.md | Concurrency |
| library/rex-code-philosophy/SKILL.md | Debugging + logging | code-philosophy/SKILL.md | Debugging + logging |
| library/rex-code-philosophy/SKILL.md | Ergonomics + habitability (read this twice) | code-philosophy/SKILL.md | Ergonomics + habitability (read this twice) |
| library/rex-code-philosophy/SKILL.md | Four dimensions (Gabriel) | code-philosophy/SKILL.md | Four dimensions (Gabriel) |
| library/rex-code-philosophy/SKILL.md | Mindset | code-philosophy/SKILL.md | Mindset |
| library/rex-code-philosophy/SKILL.md | Optimization | code-philosophy/SKILL.md | Optimization |
| library/rex-code-philosophy/SKILL.md | Prime directive | code-philosophy/SKILL.md | Prime directive |
| library/rex-code-philosophy/SKILL.md | Refactoring + piecemeal growth | code-philosophy/SKILL.md | Refactoring + piecemeal growth |
| library/rex-code-philosophy/SKILL.md | Testing | code-philosophy/SKILL.md | Testing |
| library/rex-code-philosophy/SKILL.md | When in doubt | code-philosophy/SKILL.md | When in doubt |
| library/rex-gap-ts/setup.md | Compiler | gap-ts/setup.md | Compiler |
| library/rex-gap-ts/setup.md | Gate | gap-ts/setup.md | Gate |
| library/rex-gap-ts/setup.md | Lint | gap-ts/setup.md | Lint |
| library/rex-gap-ts/setup.md | TypeScript Gap — Setup | gap-ts/setup.md | TypeScript Gap — Setup |
| library/rex-gap-ts/SKILL.md | 1. Strict compiler | gap-ts/SKILL.md | 1. Strict compiler |
| library/rex-gap-ts/SKILL.md | 2. No `any`, no unchecked cast | gap-ts/SKILL.md | 2. No `any`, no unchecked cast |
| library/rex-gap-ts/SKILL.md | 3. `null` and `undefined` by type | gap-ts/SKILL.md | 3. `null` and `undefined` by type |
| library/rex-gap-ts/SKILL.md | 4. Exhaustive `switch` | gap-ts/SKILL.md | 4. Exhaustive `switch` |
| library/rex-gap-ts/SKILL.md | 5. Errors as typed values | gap-ts/SKILL.md | 5. Errors as typed values |
| library/rex-gap-ts/SKILL.md | 6. No loose promise | gap-ts/SKILL.md | 6. No loose promise |
| library/rex-gap-ts/SKILL.md | 7. `readonly` by default | gap-ts/SKILL.md | 7. `readonly` by default |
| library/rex-gap-ts/SKILL.md | 8. No implicit coercion | gap-ts/SKILL.md | 8. No implicit coercion |
| library/rex-gap-ts/SKILL.md | 9. Large integers | gap-ts/SKILL.md | 9. Large integers |
| library/rex-gap-ts/SKILL.md | Files of this skill | gap-ts/SKILL.md | Files of this skill |
| library/rex-gap-ts/SKILL.md | Review gate | gap-ts/SKILL.md | Review gate |
| library/rex-gap-ts/SKILL.md | Rules | gap-ts/SKILL.md | Rules |
| library/rex-gap-ts/SKILL.md | TypeScript Gap — Hard Rules | gap-ts/SKILL.md | TypeScript Gap — Hard Rules |
| library/rex-gap-ts/SKILL.md | Words | gap-ts/SKILL.md | Words |
| library/rex-code-latency/cpu/branching-code.md | Branching and dispatch: code | code-latency/cpu/branching-code.md | Branching and dispatch: code |
| library/rex-code-latency/cpu/branching-code.md | Generic gateway with a build-time version check | code-latency/cpu/branching-code.md | Generic gateway with a build-time version check |
| library/rex-code-latency/cpu/branching-code.md | Packet validator with a cold error path | code-latency/cpu/branching-code.md | Packet validator with a cold error path |
| library/rex-code-latency/cpu/branching-code.md | Route by a data-dependent condition with no branch | code-latency/cpu/branching-code.md | Route by a data-dependent condition with no branch |
| library/rex-code-latency/cpu/branching.md | Branching and dispatch | code-latency/cpu/branching.md | Branching and dispatch |
| library/rex-code-latency/cpu/branching.md | Code | code-latency/cpu/branching.md | Code (Rust items moved to `code-latency/cpu/branching-code.md`, Rust forms) |
| library/rex-code-latency/cpu/branching.md | Confirm | code-latency/cpu/branching.md | Confirm (Rust items moved to `code-latency/cpu/branching-code.md`, Rust forms) |
| library/rex-code-latency/cpu/branching.md | Numbers | code-latency/cpu/branching.md | Numbers |
| library/rex-code-latency/cpu/branching.md | Rules | code-latency/cpu/branching.md | Rules (Rust items moved to `code-latency/cpu/branching-code.md`, Rust forms) |
| library/rex-code-latency/cpu/branching.md | Rust tools | code-latency/cpu/branching-code.md | Rust tools (moved, now a subsection of Rust forms) |
| library/rex-code-latency/cpu/branching.md | See also | code-latency/cpu/branching.md | See also |
| library/rex-code-latency/cpu/branching.md | Symptom | code-latency/cpu/branching.md | Symptom (Rust items moved to `code-latency/cpu/branching-code.md`, Rust forms) |
| library/rex-code-latency/cpu/branching.md | Traps | code-latency/cpu/branching.md | Traps (Rust items moved to `code-latency/cpu/branching-code.md`, Rust forms) |
| library/rex-code-latency/cpu/cache-hierarchy-code.md | Cache hierarchy: code | code-latency/cpu/cache-hierarchy-code.md | Cache hierarchy: code |
| library/rex-code-latency/cpu/cache-hierarchy-code.md | Software prefetch before a random lookup | code-latency/cpu/cache-hierarchy-code.md | Software prefetch before a random lookup |
| library/rex-code-latency/cpu/cache-hierarchy.md | Cache hierarchy | code-latency/cpu/cache-hierarchy.md | Cache hierarchy |
| library/rex-code-latency/cpu/cache-hierarchy.md | Code | code-latency/cpu/cache-hierarchy.md | Code |
| library/rex-code-latency/cpu/cache-hierarchy.md | Confirm | code-latency/cpu/cache-hierarchy.md | Confirm (Rust items moved to `code-latency/cpu/cache-hierarchy-code.md`, Rust forms) |
| library/rex-code-latency/cpu/cache-hierarchy.md | Numbers | code-latency/cpu/cache-hierarchy.md | Numbers |
| library/rex-code-latency/cpu/cache-hierarchy.md | Rules | code-latency/cpu/cache-hierarchy.md | Rules (Rust items moved to `code-latency/cpu/cache-hierarchy-code.md`, Rust forms) |
| library/rex-code-latency/cpu/cache-hierarchy.md | Rust tools | code-latency/cpu/cache-hierarchy-code.md | Rust tools (moved, now a subsection of Rust forms) |
| library/rex-code-latency/cpu/cache-hierarchy.md | See also | code-latency/cpu/cache-hierarchy.md | See also (Rust items moved to `code-latency/cpu/cache-hierarchy-code.md`, Rust forms) |
| library/rex-code-latency/cpu/cache-hierarchy.md | Symptom | code-latency/cpu/cache-hierarchy.md | Symptom (Rust items moved to `code-latency/cpu/cache-hierarchy-code.md`, Rust forms) |
| library/rex-code-latency/cpu/cache-hierarchy.md | Traps | code-latency/cpu/cache-hierarchy.md | Traps (Rust items moved to `code-latency/cpu/cache-hierarchy-code.md`, Rust forms) |
| library/rex-code-latency/cpu/cache-line-layout-code.md | Cache line layout: code | code-latency/cpu/cache-line-layout-code.md | Cache line layout: code |
| library/rex-code-latency/cpu/cache-line-layout-code.md | Hot state packed into one aligned line | code-latency/cpu/cache-line-layout-code.md | Hot state packed into one aligned line |
| library/rex-code-latency/cpu/cache-line-layout-code.md | Padded counters for two writer cores | code-latency/cpu/cache-line-layout-code.md | Padded counters for two writer cores |
| library/rex-code-latency/cpu/cache-line-layout.md | Cache line layout | code-latency/cpu/cache-line-layout.md | Cache line layout |
| library/rex-code-latency/cpu/cache-line-layout.md | Code | code-latency/cpu/cache-line-layout.md | Code (Rust items moved to `code-latency/cpu/cache-line-layout-code.md`, Rust forms) |
| library/rex-code-latency/cpu/cache-line-layout.md | Confirm | code-latency/cpu/cache-line-layout.md | Confirm (Rust items moved to `code-latency/cpu/cache-line-layout-code.md`, Rust forms) |
| library/rex-code-latency/cpu/cache-line-layout.md | Numbers | code-latency/cpu/cache-line-layout.md | Numbers (Rust items moved to `code-latency/cpu/cache-line-layout-code.md`, Rust forms) |
| library/rex-code-latency/cpu/cache-line-layout.md | Rules | code-latency/cpu/cache-line-layout.md | Rules (Rust items moved to `code-latency/cpu/cache-line-layout-code.md`, Rust forms) |
| library/rex-code-latency/cpu/cache-line-layout.md | Rust tools | code-latency/cpu/cache-line-layout-code.md | Rust tools (moved, now a subsection of Rust forms) |
| library/rex-code-latency/cpu/cache-line-layout.md | See also | code-latency/cpu/cache-line-layout.md | See also |
| library/rex-code-latency/cpu/cache-line-layout.md | Symptom | code-latency/cpu/cache-line-layout.md | Symptom |
| library/rex-code-latency/cpu/cache-line-layout.md | Traps | code-latency/cpu/cache-line-layout.md | Traps (Rust items moved to `code-latency/cpu/cache-line-layout-code.md`, Rust forms) |
| library/rex-code-latency/crates.md | Crates | code-latency/crates.md | Crates (file role topic -> language, language rust) |
| library/rex-code-latency/crates.md | Tools, not crates | code-latency/crates.md | Tools, not crates (Rust tools stay; tools for any language moved to `code-latency/glossary.md`, Tools) |
| library/rex-code-latency/glossary.md | CPU | code-latency/glossary.md | CPU |
| library/rex-code-latency/glossary.md | General | code-latency/glossary.md | General |
| library/rex-code-latency/glossary.md | Glossary | code-latency/glossary.md | Glossary |
| library/rex-code-latency/glossary.md | Measurement | code-latency/glossary.md | Measurement |
| library/rex-code-latency/glossary.md | Memory | code-latency/glossary.md | Memory (Rust items moved to `code-latency/rust.md`, Glossary) |
| library/rex-code-latency/glossary.md | Network | code-latency/glossary.md | Network (Rust items moved to `code-latency/rust.md`, Glossary) |
| library/rex-code-latency/glossary.md | OS and pages | code-latency/glossary.md | OS and pages |
| library/rex-code-latency/glossary.md | Threads | code-latency/glossary.md | Threads (Rust items moved to `code-latency/rust.md`, Glossary) |
| library/rex-code-latency/measure-code.md | Linux x86_64 calls | code-latency/measure-code.md | Linux x86_64 calls |
| library/rex-code-latency/measure-code.md | Measure: code | code-latency/measure-code.md | Measure: code |
| library/rex-code-latency/measure-code.md | Method | code-latency/measure-code.md | Method |
| library/rex-code-latency/measure-code.md | Other platforms | code-latency/measure-code.md | Other platforms |
| library/rex-code-latency/measure-code.md | Where the Rust is | code-latency/measure-code.md | Where the Rust is |
| library/rex-code-latency/measure.md | Benchmark faster, production p99 same | code-latency/measure.md | Benchmark faster, production p99 same (Rust items moved to `code-latency/measure-code.md`, Rust forms) |
| library/rex-code-latency/measure.md | Check measurement itself | code-latency/measure.md | Check measurement itself (Rust items moved to `code-latency/measure-code.md`, Rust forms) |
| library/rex-code-latency/measure.md | Code | code-latency/measure.md | Code |
| library/rex-code-latency/measure.md | Measure | code-latency/measure.md | Measure |
| library/rex-code-latency/measure.md | Not on measured path | code-latency/measure.md | Not on measured path (Rust items moved to `code-latency/measure-code.md`, Rust forms) |
| library/rex-code-latency/measure.md | Rule | code-latency/measure.md | Rule |
| library/rex-code-latency/measure.md | Which counter answers which question | code-latency/measure.md | Which counter answers which question |
| library/rex-code-latency/measurement/counters-code.md | Bounded and unfenced TSC probe, x86_64 | code-latency/measurement/counters-code.md | Bounded and unfenced TSC probe, x86_64 |
| library/rex-code-latency/measurement/counters-code.md | Counter snapshot for IPC and L1D misses, Linux x86_64 | code-latency/measurement/counters-code.md | Counter snapshot for IPC and L1D misses, Linux x86_64 |
| library/rex-code-latency/measurement/counters-code.md | Counters code | code-latency/measurement/counters-code.md | Counters code |
| library/rex-code-latency/measurement/counters-code.md | Ordered `CNTVCT_EL0` read, aarch64 | code-latency/measurement/counters-code.md | Ordered `CNTVCT_EL0` read, aarch64 |
| library/rex-code-latency/measurement/counters.md | Code | code-latency/measurement/counters.md | Code |
| library/rex-code-latency/measurement/counters.md | Confirm | code-latency/measurement/counters.md | Confirm (Rust items moved to `code-latency/measurement/counters-code.md`, Rust forms) |
| library/rex-code-latency/measurement/counters.md | Counters | code-latency/measurement/counters.md | Counters |
| library/rex-code-latency/measurement/counters.md | Numbers | code-latency/measurement/counters.md | Numbers (Rust items moved to `code-latency/measurement/counters-code.md`, Rust forms) |
| library/rex-code-latency/measurement/counters.md | Rules | code-latency/measurement/counters.md | Rules (Rust items moved to `code-latency/measurement/counters-code.md`, Rust forms) |
| library/rex-code-latency/measurement/counters.md | Rust tools | code-latency/measurement/counters-code.md | Rust tools (moved, now a subsection of Rust forms) |
| library/rex-code-latency/measurement/counters.md | See also | code-latency/measurement/counters.md | See also |
| library/rex-code-latency/measurement/counters.md | Symptom | code-latency/measurement/counters.md | Symptom (Rust items moved to `code-latency/measurement/counters-code.md`, Rust forms) |
| library/rex-code-latency/measurement/counters.md | Traps | code-latency/measurement/counters.md | Traps (Rust items moved to `code-latency/measurement/counters-code.md`, Rust forms) |
| library/rex-code-latency/measurement/logging-code.md | Event block and hand-off to a pinned slow path | code-latency/measurement/logging-code.md | Event block and hand-off to a pinned slow path |
| library/rex-code-latency/measurement/logging-code.md | Logging code | code-latency/measurement/logging-code.md | Logging code |
| library/rex-code-latency/measurement/logging-code.md | Percentiles from tick pairs | code-latency/measurement/logging-code.md | Percentiles from tick pairs |
| library/rex-code-latency/measurement/logging.md | Code | code-latency/measurement/logging.md | Code |
| library/rex-code-latency/measurement/logging.md | Confirm | code-latency/measurement/logging.md | Confirm (Rust items moved to `code-latency/measurement/logging-code.md`, Rust forms) |
| library/rex-code-latency/measurement/logging.md | Logging | code-latency/measurement/logging.md | Logging |
| library/rex-code-latency/measurement/logging.md | Numbers | code-latency/measurement/logging.md | Numbers |
| library/rex-code-latency/measurement/logging.md | Rules | code-latency/measurement/logging.md | Rules (Rust items moved to `code-latency/measurement/logging-code.md`, Rust forms) |
| library/rex-code-latency/measurement/logging.md | Rust tools | code-latency/measurement/logging-code.md | Rust tools (moved, now a subsection of Rust forms) |
| library/rex-code-latency/measurement/logging.md | See also | code-latency/measurement/logging.md | See also |
| library/rex-code-latency/measurement/logging.md | Symptom | code-latency/measurement/logging.md | Symptom (Rust items moved to `code-latency/measurement/logging-code.md`, Rust forms) |
| library/rex-code-latency/measurement/logging.md | Traps | code-latency/measurement/logging.md | Traps (Rust items moved to `code-latency/measurement/logging-code.md`, Rust forms) |
| library/rex-code-latency/memory/reclamation-code.md | Hazard domain over pool indices | code-latency/memory/reclamation-code.md | Hazard domain over pool indices |
| library/rex-code-latency/memory/reclamation-code.md | Memory reclamation: code | code-latency/memory/reclamation-code.md | Memory reclamation: code |
| library/rex-code-latency/memory/reclamation-code.md | Read-mostly config with `arc-swap` and a writer-owned retired list | code-latency/memory/reclamation-code.md | Read-mostly config with `arc-swap` and a writer-owned retired list |
| library/rex-code-latency/memory/reclamation.md | Code | code-latency/memory/reclamation.md | Code (Rust items moved to `code-latency/memory/reclamation-code.md`, Rust forms) |
| library/rex-code-latency/memory/reclamation.md | Confirm | code-latency/memory/reclamation.md | Confirm (Rust items moved to `code-latency/memory/reclamation-code.md`, Rust forms) |
| library/rex-code-latency/memory/reclamation.md | Memory reclamation | code-latency/memory/reclamation.md | Memory reclamation |
| library/rex-code-latency/memory/reclamation.md | Numbers | code-latency/memory/reclamation.md | Numbers (Rust items moved to `code-latency/memory/reclamation-code.md`, Rust forms) |
| library/rex-code-latency/memory/reclamation.md | Rules | code-latency/memory/reclamation.md | Rules (Rust items moved to `code-latency/memory/reclamation-code.md`, Rust forms) |
| library/rex-code-latency/memory/reclamation.md | Rust tools | code-latency/memory/reclamation-code.md | Rust tools (moved, now a subsection of Rust forms) |
| library/rex-code-latency/memory/reclamation.md | See also | code-latency/memory/reclamation.md | See also |
| library/rex-code-latency/memory/reclamation.md | Symptom | code-latency/memory/reclamation.md | Symptom |
| library/rex-code-latency/memory/reclamation.md | Traps | code-latency/memory/reclamation.md | Traps (Rust items moved to `code-latency/memory/reclamation-code.md`, Rust forms) |
| library/rex-code-latency/memory/zero-alloc-code.md | Count heap calls on the hotpath thread | code-latency/memory/zero-alloc-code.md | Count heap calls on the hotpath thread |
| library/rex-code-latency/memory/zero-alloc-code.md | Fixed-block pool behind the `Allocator` trait | code-latency/memory/zero-alloc-code.md | Fixed-block pool behind the `Allocator` trait |
| library/rex-code-latency/memory/zero-alloc-code.md | Zero allocation: code | code-latency/memory/zero-alloc-code.md | Zero allocation: code |
| library/rex-code-latency/memory/zero-alloc.md | Code | code-latency/memory/zero-alloc.md | Code (Rust items moved to `code-latency/memory/zero-alloc-code.md`, Rust forms) |
| library/rex-code-latency/memory/zero-alloc.md | Confirm | code-latency/memory/zero-alloc.md | Confirm (Rust items moved to `code-latency/memory/zero-alloc-code.md`, Rust forms) |
| library/rex-code-latency/memory/zero-alloc.md | Numbers | code-latency/memory/zero-alloc.md | Numbers (Rust items moved to `code-latency/memory/zero-alloc-code.md`, Rust forms) |
| library/rex-code-latency/memory/zero-alloc.md | Rules | code-latency/memory/zero-alloc.md | Rules (Rust items moved to `code-latency/memory/zero-alloc-code.md`, Rust forms) |
| library/rex-code-latency/memory/zero-alloc.md | Rust tools | code-latency/memory/zero-alloc-code.md | Rust tools (moved, now a subsection of Rust forms) |
| library/rex-code-latency/memory/zero-alloc.md | See also | code-latency/memory/zero-alloc.md | See also |
| library/rex-code-latency/memory/zero-alloc.md | Symptom | code-latency/memory/zero-alloc.md | Symptom (Rust items moved to `code-latency/memory/zero-alloc-code.md`, Rust forms) |
| library/rex-code-latency/memory/zero-alloc.md | Traps | code-latency/memory/zero-alloc.md | Traps (Rust items moved to `code-latency/memory/zero-alloc-code.md`, Rust forms) |
| library/rex-code-latency/memory/zero-alloc.md | Zero allocation | code-latency/memory/zero-alloc.md | Zero allocation |
| library/rex-code-latency/network/kernel-bypass-code.md | `ef_vi` shim notes | code-latency/network/kernel-bypass-code.md | `ef_vi` shim notes |
| library/rex-code-latency/network/kernel-bypass-code.md | AF_XDP Run to Completion loop with `xsk-rs` | code-latency/network/kernel-bypass-code.md | AF_XDP Run to Completion loop with `xsk-rs` |
| library/rex-code-latency/network/kernel-bypass-code.md | Doorbell write notes | code-latency/network/kernel-bypass-code.md | Doorbell write notes |
| library/rex-code-latency/network/kernel-bypass-code.md | DPDK owner types | code-latency/network/kernel-bypass-code.md | DPDK owner types |
| library/rex-code-latency/network/kernel-bypass-code.md | In-place header patch with `zerocopy` | code-latency/network/kernel-bypass-code.md | In-place header patch with `zerocopy` |
| library/rex-code-latency/network/kernel-bypass-code.md | Kernel bypass code | code-latency/network/kernel-bypass-code.md | Kernel bypass code |
| library/rex-code-latency/network/kernel-bypass.md | Code | code-latency/network/kernel-bypass.md | Code |
| library/rex-code-latency/network/kernel-bypass.md | Confirm | code-latency/network/kernel-bypass.md | Confirm (Rust items moved to `code-latency/network/kernel-bypass-code.md`, Rust forms) |
| library/rex-code-latency/network/kernel-bypass.md | Kernel bypass | code-latency/network/kernel-bypass.md | Kernel bypass |
| library/rex-code-latency/network/kernel-bypass.md | Numbers | code-latency/network/kernel-bypass.md | Numbers |
| library/rex-code-latency/network/kernel-bypass.md | Rules | code-latency/network/kernel-bypass.md | Rules (Rust items moved to `code-latency/network/kernel-bypass-code.md`, Rust forms) |
| library/rex-code-latency/network/kernel-bypass.md | Rust tools | code-latency/network/kernel-bypass-code.md | Rust tools (moved, now a subsection of Rust forms) |
| library/rex-code-latency/network/kernel-bypass.md | See also | code-latency/network/kernel-bypass.md | See also |
| library/rex-code-latency/network/kernel-bypass.md | Symptom | code-latency/network/kernel-bypass.md | Symptom (Rust items moved to `code-latency/network/kernel-bypass-code.md`, Rust forms) |
| library/rex-code-latency/network/kernel-bypass.md | Traps | code-latency/network/kernel-bypass.md | Traps (Rust items moved to `code-latency/network/kernel-bypass-code.md`, Rust forms) |
| library/rex-code-latency/network/sockets-code.md | Busy-poll UDP socket with `SO_BUSY_POLL` | code-latency/network/sockets-code.md | Busy-poll UDP socket with `SO_BUSY_POLL` |
| library/rex-code-latency/network/sockets-code.md | Kernel socket code | code-latency/network/sockets-code.md | Kernel socket code |
| library/rex-code-latency/network/sockets-code.md | Receive with `io_uring` SQPOLL | code-latency/network/sockets-code.md | Receive with `io_uring` SQPOLL |
| library/rex-code-latency/network/sockets.md | Code | code-latency/network/sockets.md | Code |
| library/rex-code-latency/network/sockets.md | Confirm | code-latency/network/sockets.md | Confirm (Rust items moved to `code-latency/network/sockets-code.md`, Rust forms) |
| library/rex-code-latency/network/sockets.md | Kernel sockets | code-latency/network/sockets.md | Kernel sockets |
| library/rex-code-latency/network/sockets.md | Numbers | code-latency/network/sockets.md | Numbers (Rust items moved to `code-latency/network/sockets-code.md`, Rust forms) |
| library/rex-code-latency/network/sockets.md | Rules | code-latency/network/sockets.md | Rules (Rust items moved to `code-latency/network/sockets-code.md`, Rust forms) |
| library/rex-code-latency/network/sockets.md | Rust tools | code-latency/network/sockets-code.md | Rust tools (moved, now a subsection of Rust forms) |
| library/rex-code-latency/network/sockets.md | See also | code-latency/network/sockets.md | See also |
| library/rex-code-latency/network/sockets.md | Symptom | code-latency/network/sockets.md | Symptom (Rust items moved to `code-latency/network/sockets-code.md`, Rust forms) |
| library/rex-code-latency/network/sockets.md | Traps | code-latency/network/sockets.md | Traps (Rust items moved to `code-latency/network/sockets-code.md`, Rust forms) |
| library/rex-code-latency/os/cpu-isolation-code.md | CPU isolation code | code-latency/os/cpu-isolation-code.md | CPU isolation code |
| library/rex-code-latency/os/cpu-isolation-code.md | Gap scan: start gate | code-latency/os/cpu-isolation-code.md | Gap scan: start gate |
| library/rex-code-latency/os/cpu-isolation-code.md | Jitter detector: probe floor and quick check | code-latency/os/cpu-isolation-code.md | Jitter detector: probe floor and quick check |
| library/rex-code-latency/os/cpu-isolation-code.md | Kernel audit | code-latency/os/cpu-isolation-code.md | Kernel audit |
| library/rex-code-latency/os/cpu-isolation.md | Code | code-latency/os/cpu-isolation.md | Code |
| library/rex-code-latency/os/cpu-isolation.md | Confirm | code-latency/os/cpu-isolation.md | Confirm (Rust items moved to `code-latency/os/cpu-isolation-code.md`, Rust forms) |
| library/rex-code-latency/os/cpu-isolation.md | CPU isolation | code-latency/os/cpu-isolation.md | CPU isolation |
| library/rex-code-latency/os/cpu-isolation.md | Numbers | code-latency/os/cpu-isolation.md | Numbers (Rust items moved to `code-latency/os/cpu-isolation-code.md`, Rust forms) |
| library/rex-code-latency/os/cpu-isolation.md | Rules | code-latency/os/cpu-isolation.md | Rules (Rust items moved to `code-latency/os/cpu-isolation-code.md`, Rust forms) |
| library/rex-code-latency/os/cpu-isolation.md | Rust tools | code-latency/os/cpu-isolation-code.md | Rust tools (moved, now a subsection of Rust forms) |
| library/rex-code-latency/os/cpu-isolation.md | See also | code-latency/os/cpu-isolation.md | See also |
| library/rex-code-latency/os/cpu-isolation.md | Symptom | code-latency/os/cpu-isolation.md | Symptom |
| library/rex-code-latency/os/cpu-isolation.md | Traps | code-latency/os/cpu-isolation.md | Traps (Rust items moved to `code-latency/os/cpu-isolation-code.md`, Rust forms) |
| library/rex-code-latency/os/huge-pages-code.md | Carve the arena into struct-of-arrays slices | code-latency/os/huge-pages-code.md | Carve the arena into struct-of-arrays slices |
| library/rex-code-latency/os/huge-pages-code.md | Huge pages code | code-latency/os/huge-pages-code.md | Huge pages code |
| library/rex-code-latency/os/huge-pages-code.md | Map, lock and pre-fault a 1 GB huge page arena | code-latency/os/huge-pages-code.md | Map, lock and pre-fault a 1 GB huge page arena |
| library/rex-code-latency/os/huge-pages.md | Code | code-latency/os/huge-pages.md | Code (Rust items moved to `code-latency/os/huge-pages-code.md`, Rust forms) |
| library/rex-code-latency/os/huge-pages.md | Confirm | code-latency/os/huge-pages.md | Confirm (Rust items moved to `code-latency/os/huge-pages-code.md`, Rust forms) |
| library/rex-code-latency/os/huge-pages.md | Huge pages | code-latency/os/huge-pages.md | Huge pages |
| library/rex-code-latency/os/huge-pages.md | Numbers | code-latency/os/huge-pages.md | Numbers |
| library/rex-code-latency/os/huge-pages.md | Rules | code-latency/os/huge-pages.md | Rules (Rust items moved to `code-latency/os/huge-pages-code.md`, Rust forms) |
| library/rex-code-latency/os/huge-pages.md | Rust tools | code-latency/os/huge-pages-code.md | Rust tools (moved, now a subsection of Rust forms) |
| library/rex-code-latency/os/huge-pages.md | See also | code-latency/os/huge-pages.md | See also |
| library/rex-code-latency/os/huge-pages.md | Symptom | code-latency/os/huge-pages.md | Symptom (Rust items moved to `code-latency/os/huge-pages-code.md`, Rust forms) |
| library/rex-code-latency/os/huge-pages.md | Traps | code-latency/os/huge-pages.md | Traps (Rust items moved to `code-latency/os/huge-pages-code.md`, Rust forms) |
| library/rex-code-latency/os/jitter.md | Confirm | code-latency/os/jitter.md | Confirm (Rust items moved to `code-latency/os/jitter-code.md`, Rust forms) |
| library/rex-code-latency/os/jitter.md | Jitter | code-latency/os/jitter.md | Jitter |
| library/rex-code-latency/os/jitter.md | Numbers | code-latency/os/jitter.md | Numbers |
| library/rex-code-latency/os/jitter.md | Rules | code-latency/os/jitter.md | Rules (Rust items moved to `code-latency/os/jitter-code.md`, Rust forms) |
| library/rex-code-latency/os/jitter.md | Rust tools | code-latency/os/jitter-code.md | Rust tools (moved, now a subsection of Rust forms) |
| library/rex-code-latency/os/jitter.md | See also | code-latency/os/jitter.md | See also |
| library/rex-code-latency/os/jitter.md | Symptom | code-latency/os/jitter.md | Symptom |
| library/rex-code-latency/os/jitter.md | Traps | code-latency/os/jitter.md | Traps (Rust items moved to `code-latency/os/jitter-code.md`, Rust forms) |
| library/rex-code-latency/setup.md | Host | code-latency/setup.md | Host (Rust items moved to `code-latency/rust.md`, Setup) |
| library/rex-code-latency/setup.md | Process start | code-latency/setup.md | Process start (Rust items moved to `code-latency/rust.md`, Setup) |
| library/rex-code-latency/setup.md | Setup | code-latency/setup.md | Setup |
| library/rex-code-latency/setup.md | Start-up failures | code-latency/setup.md | Start-up failures (Rust items moved to `code-latency/rust.md`, Setup) |
| library/rex-code-latency/SKILL.md | Code latency | code-latency/SKILL.md | Code latency |
| library/rex-code-latency/SKILL.md | Router | code-latency/SKILL.md | Router (Rust items moved to `code-latency/rust.md`, Router) |
| library/rex-code-latency/SKILL.md | Rules for hotpath and measurement | code-latency/SKILL.md | Rules for hotpath and measurement (Rust items moved to `code-latency/rust.md`, Rules for hotpath and measurement) |
| library/rex-code-latency/SKILL.md | Scope | code-latency/SKILL.md | Scope (Rust items moved to `code-latency/rust.md`, Scope) |
| library/rex-code-latency/SKILL.md | Shared files | code-latency/SKILL.md | Shared files (Rust items moved to `code-latency/rust.md`, Shared files) |
| library/rex-code-latency/SKILL.md | Use | code-latency/SKILL.md | Use |
| library/rex-code-latency/threads/atomics-code.md | Atomics code | code-latency/threads/atomics-code.md | Atomics code |
| library/rex-code-latency/threads/atomics-code.md | Lock-free stack over a node pool: CAS loop with backoff | code-latency/threads/atomics-code.md | Lock-free stack over a node pool: CAS loop with backoff |
| library/rex-code-latency/threads/atomics-code.md | Loom model test shape | code-latency/threads/atomics-code.md | Loom model test shape |
| library/rex-code-latency/threads/atomics-code.md | Loom shim: one import point for atomics | code-latency/threads/atomics-code.md | Loom shim: one import point for atomics |
| library/rex-code-latency/threads/atomics.md | Atomics | code-latency/threads/atomics.md | Atomics |
| library/rex-code-latency/threads/atomics.md | Code | code-latency/threads/atomics.md | Code (Rust items moved to `code-latency/threads/atomics-code.md`, Rust forms) |
| library/rex-code-latency/threads/atomics.md | Confirm | code-latency/threads/atomics.md | Confirm (Rust items moved to `code-latency/threads/atomics-code.md`, Rust forms) |
| library/rex-code-latency/threads/atomics.md | Numbers | code-latency/threads/atomics.md | Numbers (Rust items moved to `code-latency/threads/atomics-code.md`, Rust forms) |
| library/rex-code-latency/threads/atomics.md | Rules | code-latency/threads/atomics.md | Rules (Rust items moved to `code-latency/threads/atomics-code.md`, Rust forms) |
| library/rex-code-latency/threads/atomics.md | Rust tools | code-latency/threads/atomics-code.md | Rust tools (moved, now a subsection of Rust forms) |
| library/rex-code-latency/threads/atomics.md | See also | code-latency/threads/atomics.md | See also |
| library/rex-code-latency/threads/atomics.md | Symptom | code-latency/threads/atomics.md | Symptom (Rust items moved to `code-latency/threads/atomics-code.md`, Rust forms) |
| library/rex-code-latency/threads/atomics.md | Traps | code-latency/threads/atomics.md | Traps (Rust items moved to `code-latency/threads/atomics-code.md`, Rust forms) |
| library/rex-code-latency/threads/ring-buffers-code.md | Hand-written SPSC ring: layout and orderings | code-latency/threads/ring-buffers-code.md | Hand-written SPSC ring: layout and orderings |
| library/rex-code-latency/threads/ring-buffers-code.md | Ring buffers code | code-latency/threads/ring-buffers-code.md | Ring buffers code |
| library/rex-code-latency/threads/ring-buffers-code.md | Sequence lock with atomic payload words | code-latency/threads/ring-buffers-code.md | Sequence lock with atomic payload words |
| library/rex-code-latency/threads/ring-buffers.md | Code | code-latency/threads/ring-buffers.md | Code |
| library/rex-code-latency/threads/ring-buffers.md | Confirm | code-latency/threads/ring-buffers.md | Confirm |
| library/rex-code-latency/threads/ring-buffers.md | Numbers | code-latency/threads/ring-buffers.md | Numbers |
| library/rex-code-latency/threads/ring-buffers.md | Ring buffers | code-latency/threads/ring-buffers.md | Ring buffers |
| library/rex-code-latency/threads/ring-buffers.md | Rules | code-latency/threads/ring-buffers.md | Rules (Rust items moved to `code-latency/threads/ring-buffers-code.md`, Rust forms) |
| library/rex-code-latency/threads/ring-buffers.md | Rust tools | code-latency/threads/ring-buffers-code.md | Rust tools (moved, now a subsection of Rust forms) |
| library/rex-code-latency/threads/ring-buffers.md | See also | code-latency/threads/ring-buffers.md | See also |
| library/rex-code-latency/threads/ring-buffers.md | Symptom | code-latency/threads/ring-buffers.md | Symptom (Rust items moved to `code-latency/threads/ring-buffers-code.md`, Rust forms) |
| library/rex-code-latency/threads/ring-buffers.md | Traps | code-latency/threads/ring-buffers.md | Traps (Rust items moved to `code-latency/threads/ring-buffers-code.md`, Rust forms) |
| library/rex-code-tdd/deep-modules.md | Deep Modules | code-tdd/deep-modules.md | Deep Modules |
| library/rex-code-tdd/interface-design.md | Interface Design for Testability | code-tdd/interface-design.md | Interface Design for Testability. TypeScript examples in code-tdd/interface-design-code.md. |
| library/rex-code-tdd/mocking.md | Design for Mockability | code-tdd/mocking.md | Design for Mockability. TypeScript examples under the same heading in code-tdd/mocking-code.md. |
| library/rex-code-tdd/mocking.md | When to Mock | code-tdd/mocking.md | When to Mock. Rust form under the same heading in code-tdd/rust.md. TypeScript examples in code-tdd/mocking-code.md. |
| library/rex-code-tdd/refactoring.md | Refactor Candidates | code-tdd/refactoring.md | Refactor Candidates |
| library/rex-code-tdd/SKILL.md | 1. Planning | code-tdd/SKILL.md | 1. Planning |
| library/rex-code-tdd/SKILL.md | 2. Tracer Bullet | code-tdd/SKILL.md | 2. Tracer Bullet |
| library/rex-code-tdd/SKILL.md | 3. Incremental Loop | code-tdd/SKILL.md | 3. Incremental Loop |
| library/rex-code-tdd/SKILL.md | 4. Refactor | code-tdd/SKILL.md | 4. Refactor |
| library/rex-code-tdd/SKILL.md | Anti-Pattern: Horizontal Slices | code-tdd/SKILL.md | Anti-Pattern: Horizontal Slices |
| library/rex-code-tdd/SKILL.md | Checklist Per Cycle | code-tdd/SKILL.md | Checklist Per Cycle |
| library/rex-code-tdd/SKILL.md | Files of this skill | code-tdd/SKILL.md | Files of this skill |
| library/rex-code-tdd/SKILL.md | Philosophy | code-tdd/SKILL.md | Philosophy |
| library/rex-code-tdd/SKILL.md | Test-Driven Development | code-tdd/SKILL.md | Test-Driven Development |
| library/rex-code-tdd/SKILL.md | Workflow | code-tdd/SKILL.md | Workflow |
| library/rex-code-tdd/tests.md | Bad Tests | code-tdd/tests.md | Bad Tests. TypeScript examples under the same heading in code-tdd/tests-code.md. |
| library/rex-code-tdd/tests.md | Good and Bad Tests | code-tdd/tests.md | Good and Bad Tests |
| library/rex-code-tdd/tests.md | Good Tests | code-tdd/tests.md | Good Tests. TypeScript examples under the same heading in code-tdd/tests-code.md. |
| library/rex-code-tests-contract-seams/examples.md | Contract seam test examples | code-tests-contract-seams/examples.md | Contract seam test examples (file role: language, language: rust) |
| library/rex-code-tests-contract-seams/examples.md | End-to-end example | code-tests-contract-seams/examples.md | End-to-end example |
| library/rex-code-tests-contract-seams/examples.md | Real impls / mocked impl | code-tests-contract-seams/examples.md | Real impls / mocked impl |
| library/rex-code-tests-contract-seams/SKILL.md | Checklist | code-tests-contract-seams/SKILL.md | Checklist. Rust form under the same heading in code-tests-contract-seams/rust.md. |
| library/rex-code-tests-contract-seams/SKILL.md | Distinct from siblings | code-tests-contract-seams/SKILL.md | Distinct from siblings |
| library/rex-code-tests-contract-seams/SKILL.md | Iron rule | code-tests-contract-seams/SKILL.md | Iron rule |
| library/rex-code-tests-contract-seams/SKILL.md | Pattern: one test per outcome shape | code-tests-contract-seams/SKILL.md | Pattern: one test per outcome shape. Rust form under the same heading in code-tests-contract-seams/rust.md. |
| library/rex-code-tests-contract-seams/SKILL.md | Rust Contract Seam Tests — Hard Rules | code-tests-contract-seams/SKILL.md | Contract Seam Tests — Hard Rules (Rust left the title: D7) |
| library/rex-code-tests-contract-seams/SKILL.md | Use real impls. Stub only outside. | code-tests-contract-seams/SKILL.md | Use real impls. Stub only outside. Rust form under the same heading in code-tests-contract-seams/rust.md. |
| library/rex-code-tests-contract-seams/SKILL.md | What contract tests catch | code-tests-contract-seams/SKILL.md | What contract tests catch |
| library/rex-code-tests-contract-seams/SKILL.md | What is a seam | code-tests-contract-seams/SKILL.md | What is a seam |
| library/rex-code-tests-contract-seams/SKILL.md | Where contract tests live | code-tests-contract-seams/SKILL.md | Where contract tests live. Rust form under the same heading in code-tests-contract-seams/rust.md. |
| library/rex-code-tests-fitness-functions/examples.md | Anchor example — orderbook reconstruction | code-tests-fitness-functions/examples.md | Anchor example — orderbook reconstruction |
| library/rex-code-tests-fitness-functions/examples.md | Fitness function examples | code-tests-fitness-functions/examples.md | Fitness function examples (file role: language, language: rust) |
| library/rex-code-tests-fitness-functions/examples.md | Wrong place / right place | code-tests-fitness-functions/examples.md | Wrong place / right place |
| library/rex-code-tests-fitness-functions/SKILL.md | Checklist | code-tests-fitness-functions/SKILL.md | Checklist. Rust form under the same heading in code-tests-fitness-functions/rust.md. |
| library/rex-code-tests-fitness-functions/SKILL.md | CI requirement | code-tests-fitness-functions/SKILL.md | CI requirement. Rust form under the same heading in code-tests-fitness-functions/rust.md. |
| library/rex-code-tests-fitness-functions/SKILL.md | Distinct from siblings | code-tests-fitness-functions/SKILL.md | Distinct from siblings |
| library/rex-code-tests-fitness-functions/SKILL.md | Example tests | code-tests-fitness-functions/rust.md | Example tests (moved: examples.md holds only Rust code) |
| library/rex-code-tests-fitness-functions/SKILL.md | Examples for this domain | code-tests-fitness-functions/SKILL.md | Examples for this domain |
| library/rex-code-tests-fitness-functions/SKILL.md | Iron rule | code-tests-fitness-functions/SKILL.md | Iron rule |
| library/rex-code-tests-fitness-functions/SKILL.md | Promotion path — from unit to fitness | code-tests-fitness-functions/SKILL.md | Promotion path — from unit to fitness. Rust form under the same heading in code-tests-fitness-functions/rust.md. |
| library/rex-code-tests-fitness-functions/SKILL.md | Rust Fitness Function Tests — Hard Rules | code-tests-fitness-functions/SKILL.md | Fitness Function Tests — Hard Rules (Rust left the title: D7) |
| library/rex-code-tests-fitness-functions/SKILL.md | Tool: `proptest` | code-tests-fitness-functions/SKILL.md | Tool: property-based testing. Rust form under Tool: `proptest` in code-tests-fitness-functions/rust.md. |
| library/rex-code-tests-fitness-functions/SKILL.md | What NOT to put in fitness | code-tests-fitness-functions/SKILL.md | What NOT to put in fitness. Rust form under the same heading in code-tests-fitness-functions/rust.md. |
| library/rex-code-tests-fitness-functions/SKILL.md | What qualifies as a fitness function | code-tests-fitness-functions/SKILL.md | What qualifies as a fitness function |
| library/rex-code-tests-fitness-functions/SKILL.md | Where fitness tests live | code-tests-fitness-functions/SKILL.md | Where fitness tests live. Rust form under the same heading in code-tests-fitness-functions/rust.md. |
| library/rex-code-tests-integration-testing/examples.md | Integration test example (sandbox, not real funds) | code-tests-integration-testing/examples.md | Integration test example (sandbox, not real funds) (file role: language, language: rust) |
| library/rex-code-tests-integration-testing/real-funds.md | Agent + human collaboration protocol | code-tests-integration-testing/real-funds.md | Agent + human collaboration protocol |
| library/rex-code-tests-integration-testing/real-funds.md | Code requirements | code-tests-integration-testing/real-funds.md | Code requirements. Rust form under the same heading in code-tests-integration-testing/real-funds-code.md. |
| library/rex-code-tests-integration-testing/real-funds.md | Real funds protocol | code-tests-integration-testing/real-funds.md | Real funds protocol |
| library/rex-code-tests-integration-testing/real-funds.md | Real-funds checklist | code-tests-integration-testing/real-funds.md | Real-funds checklist. Rust form under the same heading in code-tests-integration-testing/real-funds-code.md. |
| library/rex-code-tests-integration-testing/real-funds.md | Runbook requirement (`tests/integration/README.md`) | code-tests-integration-testing/real-funds.md | Runbook requirement (`tests/integration/README.md`). Rust form under the same heading in code-tests-integration-testing/real-funds-code.md. |
| library/rex-code-tests-integration-testing/SKILL.md | Checklist | code-tests-integration-testing/SKILL.md | Checklist. Rust form under the same heading in code-tests-integration-testing/rust.md. |
| library/rex-code-tests-integration-testing/SKILL.md | Example | code-tests-integration-testing/rust.md | Example (moved: examples.md holds only Rust code) |
| library/rex-code-tests-integration-testing/SKILL.md | In scope — what you MUST test | code-tests-integration-testing/SKILL.md | In scope — what you MUST test. Rust form under the same heading in code-tests-integration-testing/rust.md. |
| library/rex-code-tests-integration-testing/SKILL.md | Iron rule | code-tests-integration-testing/SKILL.md | Iron rule |
| library/rex-code-tests-integration-testing/SKILL.md | REAL FUNDS PROTOCOL — hard rule | code-tests-integration-testing/SKILL.md | REAL FUNDS PROTOCOL — hard rule |
| library/rex-code-tests-integration-testing/SKILL.md | Rust Integration Tests — Hard Rules | code-tests-integration-testing/SKILL.md | Integration Tests — Hard Rules (Rust left the title: D7) |
| library/rex-code-tests-integration-testing/SKILL.md | Sandbox by default. Prod = explicit gate. | code-tests-integration-testing/SKILL.md | Sandbox by default. Prod = explicit gate. Rust form under the same heading in code-tests-integration-testing/rust.md. |
| library/rex-code-tests-integration-testing/SKILL.md | Where integration tests live | code-tests-integration-testing/SKILL.md | Where integration tests live. Rust form under the same heading in code-tests-integration-testing/rust.md. |
| library/rex-code-tests-unit-testing/SKILL.md | Checklist | code-tests-unit-testing/SKILL.md | Checklist. Rust form under the same heading in code-tests-unit-testing/rust.md. |
| library/rex-code-tests-unit-testing/SKILL.md | Distinct from siblings | code-tests-unit-testing/SKILL.md | Distinct from siblings |
| library/rex-code-tests-unit-testing/SKILL.md | End-to-end example | code-tests-unit-testing/rust.md | End-to-end example (moved: whole section is Rust code) |
| library/rex-code-tests-unit-testing/SKILL.md | Iron rule | code-tests-unit-testing/SKILL.md | Iron rule |
| library/rex-code-tests-unit-testing/SKILL.md | No mocks | code-tests-unit-testing/SKILL.md | No mocks. Rust form under the same heading in code-tests-unit-testing/rust.md. |
| library/rex-code-tests-unit-testing/SKILL.md | Promotion criteria — to fitness function | code-tests-unit-testing/SKILL.md | Promotion criteria — to fitness function. Rust form under the same heading in code-tests-unit-testing/rust.md. |
| library/rex-code-tests-unit-testing/SKILL.md | Removal criteria — delete when ALL true | code-tests-unit-testing/SKILL.md | Removal criteria — delete when ALL true |
| library/rex-code-tests-unit-testing/SKILL.md | Rust Unit Tests — Hard Rules | code-tests-unit-testing/SKILL.md | Unit Tests — Hard Rules (Rust left the title: D7) |
| library/rex-code-tests-unit-testing/SKILL.md | TDD workflow | code-tests-unit-testing/SKILL.md | TDD workflow |
| library/rex-code-tests-unit-testing/SKILL.md | What to unit test | code-tests-unit-testing/SKILL.md | What to unit test. Rust form under the same heading in code-tests-unit-testing/rust.md. |
| library/rex-code-tests-unit-testing/SKILL.md | Where unit tests live | code-tests-unit-testing/SKILL.md | Where unit tests live. Rust form under the same heading in code-tests-unit-testing/rust.md. |
| library/rex-code-validation-plan/examples.md | Bad trace / good trace | code-validation-plan/examples.md | Bad trace / good trace. Rust test under the same heading in code-validation-plan/rust.md. |
| library/rex-code-validation-plan/SKILL.md | Checklist | code-validation-plan/SKILL.md | Checklist |
| library/rex-code-validation-plan/SKILL.md | Failure scenarios | code-validation-plan/SKILL.md | Failure scenarios |
| library/rex-code-validation-plan/SKILL.md | Flows where order or time matters | code-validation-plan/SKILL.md | Flows where order or time matters |
| library/rex-code-validation-plan/SKILL.md | Pick lane | code-validation-plan/SKILL.md | Pick lane |
| library/rex-code-validation-plan/SKILL.md | Procedure | code-validation-plan/SKILL.md | Procedure |
| library/rex-code-validation-plan/SKILL.md | Report | code-validation-plan/SKILL.md | Report |
| library/rex-code-validation-plan/SKILL.md | Scenario list | code-validation-plan/SKILL.md | Scenario list |
| library/rex-code-validation-plan/SKILL.md | Trace rules | code-validation-plan/SKILL.md | Trace rules. Rust form under the same heading in code-validation-plan/rust.md. |
| library/rex-code-validation-plan/SKILL.md | Validation Plan — Hard Rules | code-validation-plan/SKILL.md | Validation Plan — Hard Rules |
| library/rex-code-validation-plan/SKILL.md | When | code-validation-plan/SKILL.md | When |
| library/rex-code-validation-plan/SKILL.md | Where plan lives | code-validation-plan/SKILL.md | Where plan lives |
| library/rex-code-validation-plan/SKILL.md | Words | code-validation-plan/SKILL.md | Words |
| library/rex-code-design-sketch/SKILL.md | 1. Module table | code-design-sketch/SKILL.md | 1. Module table |
| library/rex-code-design-sketch/SKILL.md | 2. Diagram | code-design-sketch/SKILL.md | 2. Diagram |
| library/rex-code-design-sketch/SKILL.md | 3. Pattern | code-design-sketch/SKILL.md | 3. Pattern |
| library/rex-code-design-sketch/SKILL.md | 4. Extension point | code-design-sketch/SKILL.md | 4. Extension point |
| library/rex-code-design-sketch/SKILL.md | 5. Fit (feature in existing code only) | code-design-sketch/SKILL.md | 5. Fit (feature in existing code only) |
| library/rex-code-design-sketch/SKILL.md | 6. Unknowns | code-design-sketch/SKILL.md | 6. Unknowns |
| library/rex-code-design-sketch/SKILL.md | Before sketch | code-design-sketch/SKILL.md | Before sketch |
| library/rex-code-design-sketch/SKILL.md | Checklist | code-design-sketch/SKILL.md | Checklist |
| library/rex-code-design-sketch/SKILL.md | Design Sketch — Hard Rules | code-design-sketch/SKILL.md | Design Sketch — Hard Rules |
| library/rex-code-design-sketch/SKILL.md | Do not | code-design-sketch/SKILL.md | Do not |
| library/rex-code-design-sketch/SKILL.md | GATE: is sketch simple | code-design-sketch/SKILL.md | GATE: is sketch simple |
| library/rex-code-design-sketch/SKILL.md | SKETCH | code-design-sketch/SKILL.md | SKETCH |
| library/rex-code-design-sketch/SKILL.md | Words | code-design-sketch/SKILL.md | Words |
| library/rex-code-priorities/SKILL.md | Checklist | code-priorities/SKILL.md | Checklist |
| library/rex-code-priorities/SKILL.md | Never lines become guards | code-priorities/SKILL.md | Never lines become guards |
| library/rex-code-priorities/SKILL.md | READ: all other agents | code-priorities/SKILL.md | READ: all other agents |
| library/rex-code-priorities/SKILL.md | Repo Priorities — Hard Rules | code-priorities/SKILL.md | Repo Priorities — Hard Rules |
| library/rex-code-priorities/SKILL.md | Shape | code-priorities/SKILL.md | Shape |
| library/rex-code-priorities/SKILL.md | USE: break ties | code-priorities/SKILL.md | USE: break ties |
| library/rex-code-priorities/SKILL.md | Words | code-priorities/SKILL.md | Words |
| library/rex-code-priorities/SKILL.md | WRITE: orchestrator only | code-priorities/SKILL.md | WRITE: orchestrator only |
| library/rex-code-priorities/write.md | WRITE: orchestrator only | code-priorities/write.md | WRITE: orchestrator only |
| library/rex-code-spike/SKILL.md | Checklist | code-spike/SKILL.md | Checklist |
| library/rex-code-spike/SKILL.md | Good question / bad question | code-spike/SKILL.md | Good question / bad question |
| library/rex-code-spike/SKILL.md | Never promote spike | code-spike/SKILL.md | Never promote spike |
| library/rex-code-spike/SKILL.md | Procedure | code-spike/SKILL.md | Procedure |
| library/rex-code-spike/SKILL.md | Report | code-spike/SKILL.md | Report |
| library/rex-code-spike/SKILL.md | Rules | code-spike/SKILL.md | Rules. Rust form under the same heading in code-spike/rust.md. |
| library/rex-code-spike/SKILL.md | Spike — Hard Rules | code-spike/SKILL.md | Spike — Hard Rules |
| library/rex-code-spike/SKILL.md | When | code-spike/SKILL.md | When |
| library/rex-code-spike/SKILL.md | Words | code-spike/SKILL.md | Words |
| library/rex-code-smells/brittleness.md | Lens 3 — Brittleness signals | code-smells/brittleness.md | Lens 3 — Brittleness signals. Rust form under the same heading in code-smells/rust.md. |
| library/rex-code-smells/naming.md | Lens 1 — Naming | code-smells/naming.md | Lens 1 — Naming. Rust form under the same heading in code-smells/rust.md. |
| library/rex-code-smells/rot.md | Lens 4 — Rot | code-smells/rot.md | Lens 4 — Rot. Rust form under the same heading in code-smells/rust.md. |
| library/rex-code-smells/SKILL.md | Lens files | code-smells/SKILL.md | Lens files. Rust form under the same heading in code-smells/rust.md. |
| library/rex-code-smells/SKILL.md | Method | code-smells/SKILL.md | Method |
| library/rex-code-smells/SKILL.md | Report format | code-smells/SKILL.md | Report format. Rust sample rows under the same heading in code-smells/rust.md. |
| library/rex-code-smells/SKILL.md | Scaling | code-smells/SKILL.md | Scaling |
| library/rex-code-smells/SKILL.md | Smell, Brittleness + Rot Detection | code-smells/SKILL.md | Smell, Brittleness + Rot Detection |
| library/rex-code-smells/smells.md | Lens 2 — Smell catalog (Rust translation) | code-smells/smells.md | Lens 2 — Smell catalog. Rust form under Lens 2 — Smell catalog (Rust translation) in code-smells/rust.md. |
| library/rex-code-smells/sweep.md | Mechanical sweep block | code-smells/sweep.md | Mechanical sweep block (file role: language, language: rust) |
| library/rex-code-improve-codebase-architecture/brief.md | 4. Brief | code-improve-codebase-architecture/brief.md | 4. Brief |
| library/rex-code-improve-codebase-architecture/brief.md | 4.1 Proof before brief | code-improve-codebase-architecture/brief.md | 4.1 Proof before brief (its `rex smells` sentence removed: D6) |
| library/rex-code-improve-codebase-architecture/brief.md | 4.2 Write brief | code-improve-codebase-architecture/brief.md | 4.2 Write brief |
| library/rex-code-improve-codebase-architecture/brief.md | 4.3 Checks for builder | code-improve-codebase-architecture/brief.md | 4.3 Checks for builder. Rust form under the same heading in code-improve-codebase-architecture/rust.md. |
| library/rex-code-improve-codebase-architecture/DEEPENING.md | 1. In-process | code-improve-codebase-architecture/DEEPENING.md | 1. In-process |
| library/rex-code-improve-codebase-architecture/DEEPENING.md | 2. Local-substitutable | code-improve-codebase-architecture/DEEPENING.md | 2. Local-substitutable |
| library/rex-code-improve-codebase-architecture/DEEPENING.md | 3. Remote but owned (Ports & Adapters) | code-improve-codebase-architecture/DEEPENING.md | 3. Remote but owned (Ports & Adapters) |
| library/rex-code-improve-codebase-architecture/DEEPENING.md | 4. True external (Mock) | code-improve-codebase-architecture/DEEPENING.md | 4. True external (Mock) |
| library/rex-code-improve-codebase-architecture/DEEPENING.md | Deepening | code-improve-codebase-architecture/DEEPENING.md | Deepening |
| library/rex-code-improve-codebase-architecture/DEEPENING.md | Dependency categories | code-improve-codebase-architecture/DEEPENING.md | Dependency categories |
| library/rex-code-improve-codebase-architecture/DEEPENING.md | Seam discipline | code-improve-codebase-architecture/DEEPENING.md | Seam discipline |
| library/rex-code-improve-codebase-architecture/DEEPENING.md | Testing strategy: replace, do not layer | code-improve-codebase-architecture/DEEPENING.md | Testing strategy: replace, do not layer |
| library/rex-code-improve-codebase-architecture/explore.md | 1. Explore | code-improve-codebase-architecture/explore.md | 1. Explore |
| library/rex-code-improve-codebase-architecture/explore.md | 1.1 Read | code-improve-codebase-architecture/explore.md | 1.1 Read (`rex codebase` reworded: D6) |
| library/rex-code-improve-codebase-architecture/explore.md | 1.2 Baseline | code-improve-codebase-architecture/explore.md | 1.2 Baseline. Rust form under the same heading in code-improve-codebase-architecture/rust.md. |
| library/rex-code-improve-codebase-architecture/explore.md | 1.3 Map | code-improve-codebase-architecture/explore.md | 1.3 Map. Rust form under the same heading in code-improve-codebase-architecture/rust.md. |
| library/rex-code-improve-codebase-architecture/explore.md | 1.4 Explore agent | code-improve-codebase-architecture/explore.md | 1.4 Explore agent (`subagent_type=Explore` reworded: D6) |
| library/rex-code-improve-codebase-architecture/explore.md | 1.5 Shape | code-improve-codebase-architecture/explore.md | 1.5 Shape |
| library/rex-code-improve-codebase-architecture/explore.md | 1.6 Friction signals | code-improve-codebase-architecture/explore.md | 1.6 Friction signals. Rust form under the same heading in code-improve-codebase-architecture/rust.md. |
| library/rex-code-improve-codebase-architecture/grill-self.md | 3. Grill self | code-improve-codebase-architecture/grill-self.md | 3. Grill self |
| library/rex-code-improve-codebase-architecture/INTERFACE-DESIGN.md | 1. Frame problem space | code-improve-codebase-architecture/INTERFACE-DESIGN.md | 1. Frame problem space |
| library/rex-code-improve-codebase-architecture/INTERFACE-DESIGN.md | 2. Spawn sub-agents | code-improve-codebase-architecture/INTERFACE-DESIGN.md | 2. Spawn sub-agents ("via Agent tool" removed: D6) |
| library/rex-code-improve-codebase-architecture/INTERFACE-DESIGN.md | 3. Compare + decide | code-improve-codebase-architecture/INTERFACE-DESIGN.md | 3. Compare + decide ("(Agent tool)" removed: D6) |
| library/rex-code-improve-codebase-architecture/INTERFACE-DESIGN.md | Interface Design | code-improve-codebase-architecture/INTERFACE-DESIGN.md | Interface Design |
| library/rex-code-improve-codebase-architecture/INTERFACE-DESIGN.md | Process | code-improve-codebase-architecture/INTERFACE-DESIGN.md | Process |
| library/rex-code-improve-codebase-architecture/LANGUAGE.md | Language | code-improve-codebase-architecture/LANGUAGE.md | Language |
| library/rex-code-improve-codebase-architecture/LANGUAGE.md | Principles | code-improve-codebase-architecture/LANGUAGE.md | Principles |
| library/rex-code-improve-codebase-architecture/LANGUAGE.md | Rejected framings | code-improve-codebase-architecture/LANGUAGE.md | Rejected framings |
| library/rex-code-improve-codebase-architecture/LANGUAGE.md | Relationships | code-improve-codebase-architecture/LANGUAGE.md | Relationships |
| library/rex-code-improve-codebase-architecture/LANGUAGE.md | Terms | code-improve-codebase-architecture/LANGUAGE.md | Terms |
| library/rex-code-improve-codebase-architecture/rank.md | 2. Rank | code-improve-codebase-architecture/rank.md | 2. Rank |
| library/rex-code-improve-codebase-architecture/rank.md | ERGONOMICS CHECK | code-improve-codebase-architecture/rank.md | ERGONOMICS CHECK |
| library/rex-code-improve-codebase-architecture/SKILL.md | Hard rules | code-improve-codebase-architecture/SKILL.md | Hard rules (its SuperRex-job line removed: D6, D11) |
| library/rex-code-improve-codebase-architecture/SKILL.md | Improve Codebase Architecture | code-improve-codebase-architecture/SKILL.md | Improve Codebase Architecture |
| library/rex-code-improve-codebase-architecture/SKILL.md | Lens mode | code-improve-codebase-architecture/SKILL.md | Lens mode |
| library/rex-code-improve-codebase-architecture/SKILL.md | Report | code-improve-codebase-architecture/SKILL.md | Report |
| library/rex-code-improve-codebase-architecture/SKILL.md | RULES: no questions | code-improve-codebase-architecture/SKILL.md | RULES: no questions |
| library/rex-code-improve-codebase-architecture/SKILL.md | SIZE CHECK | code-improve-codebase-architecture/SKILL.md | SIZE CHECK |
| library/rex-code-improve-codebase-architecture/SKILL.md | Skills + files that this skill loads | code-improve-codebase-architecture/SKILL.md | Skills + files that this skill loads |
| library/rex-code-improve-codebase-architecture/SKILL.md | Stop conditions | code-improve-codebase-architecture/SKILL.md | Stop conditions |
| library/rex-code-improve-codebase-architecture/SKILL.md | Words | code-improve-codebase-architecture/SKILL.md | Words |
| library/rex-agent-prompting/SKILL.md | Agent Prompting | agent-prompting/SKILL.md | Agent Prompting |
| library/rex-agent-prompting/SKILL.md | Words | agent-prompting/SKILL.md | Words |
| library/rex-agent-prompting/SKILL.md | Tiers | agent-prompting/SKILL.md | Tiers |
| library/rex-agent-prompting/SKILL.md | Procedure | agent-prompting/SKILL.md | Procedure |
| library/rex-agent-prompting/SKILL.md | Each brief | agent-prompting/SKILL.md | Each brief |
| library/rex-agent-prompting/SKILL.md | Levels | agent-prompting/SKILL.md | Levels |
| library/rex-agent-prompting/SKILL.md | Refusal | agent-prompting/SKILL.md | Refusal |
| library/rex-agent-prompting/fable.md | Tier `xhigh` — Fable 5.2 | agent-prompting/fable.md | Tier `xhigh` — Fable 5.2 |
| library/rex-agent-prompting/fable.md | By level | agent-prompting/fable.md | By level |
| library/rex-agent-prompting/fable.md | Brief text | agent-prompting/fable.md | Brief text |
| library/rex-agent-prompting/fable.md | Rules | agent-prompting/fable.md | Rules |
| library/rex-agent-prompting/fable.md | Do not | agent-prompting/fable.md | Do not |
| library/rex-agent-prompting/haiku.md | Tier `low` — Haiku 5.5 | agent-prompting/haiku.md | Tier `low` — Haiku 5.5 |
| library/rex-agent-prompting/haiku.md | By level | agent-prompting/haiku.md | By level |
| library/rex-agent-prompting/haiku.md | Brief text | agent-prompting/haiku.md | Brief text |
| library/rex-agent-prompting/haiku.md | Rules | agent-prompting/haiku.md | Rules |
| library/rex-agent-prompting/haiku.md | Do not | agent-prompting/haiku.md | Do not |
| library/rex-agent-prompting/opus.md | Tier `high` — Opus 5.5 | agent-prompting/opus.md | Tier `high` — Opus 5.5 |
| library/rex-agent-prompting/opus.md | By level | agent-prompting/opus.md | By level |
| library/rex-agent-prompting/opus.md | Brief text | agent-prompting/opus.md | Brief text |
| library/rex-agent-prompting/opus.md | Rules | agent-prompting/opus.md | Rules |
| library/rex-agent-prompting/opus.md | Do not | agent-prompting/opus.md | Do not |
| library/rex-agent-prompting/sonnet.md | Tier `medium` — Sonnet 5.5 | agent-prompting/sonnet.md | Tier `medium` — Sonnet 5.5 |
| library/rex-agent-prompting/sonnet.md | By level | agent-prompting/sonnet.md | By level |
| library/rex-agent-prompting/sonnet.md | Brief text | agent-prompting/sonnet.md | Brief text |
| library/rex-agent-prompting/sonnet.md | Rules | agent-prompting/sonnet.md | Rules |
| library/rex-agent-prompting/sonnet.md | Do not | agent-prompting/sonnet.md | Do not |
| library/rex-codex-adversarial-review/SKILL.md | Adversarial Review | codex-adversarial-review/SKILL.md | Adversarial Review |
| library/rex-codex-adversarial-review/SKILL.md | Words | codex-adversarial-review/SKILL.md | Words |
| library/rex-codex-adversarial-review/SKILL.md | Rules | codex-adversarial-review/SKILL.md | Rules |
| library/rex-codex-adversarial-review/SKILL.md | Step 1 — Preflight | codex-adversarial-review/SKILL.md | Step 1 — Preflight |
| library/rex-codex-adversarial-review/SKILL.md | Step 2 — Target | codex-adversarial-review/SKILL.md | Step 2 — Target |
| library/rex-codex-adversarial-review/SKILL.md | Step 3 — Round 1 | codex-adversarial-review/SKILL.md | Step 3 — Round 1 |
| library/rex-codex-adversarial-review/SKILL.md | Step 4 — Cross-examine | codex-adversarial-review/SKILL.md | Step 4 — Cross-examine |
| library/rex-codex-adversarial-review/SKILL.md | Step 5 — Round 2 | codex-adversarial-review/SKILL.md | Step 5 — Round 2 |
| library/rex-codex-adversarial-review/SKILL.md | Step 6 — Report | codex-adversarial-review/SKILL.md | Step 6 — Report |
| library/rex-codex-adversarial-review/SKILL.md | Failure | codex-adversarial-review/SKILL.md | Failure |
| library/rex-mermaid-diagrams/SKILL.md | Mermaid Diagramming | mermaid-diagrams/SKILL.md | Mermaid Diagramming |
| library/rex-mermaid-diagrams/SKILL.md | Core Syntax Structure | mermaid-diagrams/SKILL.md | Core Syntax Structure |
| library/rex-mermaid-diagrams/SKILL.md | Diagram Type Selection Guide | mermaid-diagrams/SKILL.md | Diagram Type Selection Guide |
| library/rex-mermaid-diagrams/SKILL.md | Quick Start Examples | mermaid-diagrams/SKILL.md | Quick Start Examples |
| library/rex-mermaid-diagrams/SKILL.md | Class Diagram (Domain Model) | mermaid-diagrams/SKILL.md | Class Diagram (Domain Model) |
| library/rex-mermaid-diagrams/SKILL.md | Sequence Diagram (API Flow) | mermaid-diagrams/SKILL.md | Sequence Diagram (API Flow) |
| library/rex-mermaid-diagrams/SKILL.md | Flowchart (User Journey) | mermaid-diagrams/SKILL.md | Flowchart (User Journey) |
| library/rex-mermaid-diagrams/SKILL.md | ERD (Database Schema) | mermaid-diagrams/SKILL.md | ERD (Database Schema) |
| library/rex-mermaid-diagrams/SKILL.md | Detailed References | mermaid-diagrams/SKILL.md | Detailed References |
| library/rex-mermaid-diagrams/SKILL.md | Best Practices | mermaid-diagrams/SKILL.md | Best Practices |
| library/rex-mermaid-diagrams/SKILL.md | Configuration and Theming | mermaid-diagrams/SKILL.md | Configuration and Theming |
| library/rex-mermaid-diagrams/SKILL.md | Exporting and Rendering | mermaid-diagrams/SKILL.md | Exporting and Rendering |
| library/rex-mermaid-diagrams/SKILL.md | Common Pitfalls | mermaid-diagrams/SKILL.md | Common Pitfalls |
| library/rex-mermaid-diagrams/SKILL.md | When to Create Diagrams | mermaid-diagrams/SKILL.md | When to Create Diagrams |
| library/rex-mermaid-diagrams/references/advanced-features.md | Advanced Mermaid Features | mermaid-diagrams/references/advanced-features.md | Advanced Mermaid Features |
| library/rex-mermaid-diagrams/references/advanced-features.md | Frontmatter Configuration | mermaid-diagrams/references/advanced-features.md | Frontmatter Configuration |
| library/rex-mermaid-diagrams/references/advanced-features.md | Themes | mermaid-diagrams/references/advanced-features.md | Themes |
| library/rex-mermaid-diagrams/references/advanced-features.md | Built-in Themes | mermaid-diagrams/references/advanced-features.md | Built-in Themes |
| library/rex-mermaid-diagrams/references/advanced-features.md | Theme Examples | mermaid-diagrams/references/advanced-features.md | Theme Examples |
| library/rex-mermaid-diagrams/references/advanced-features.md | Custom Theme Variables | mermaid-diagrams/references/advanced-features.md | Custom Theme Variables |
| library/rex-mermaid-diagrams/references/advanced-features.md | Layout Options | mermaid-diagrams/references/advanced-features.md | Layout Options |
| library/rex-mermaid-diagrams/references/advanced-features.md | Dagre Layout (Default) | mermaid-diagrams/references/advanced-features.md | Dagre Layout (Default) |
| library/rex-mermaid-diagrams/references/advanced-features.md | ELK Layout (Advanced) | mermaid-diagrams/references/advanced-features.md | ELK Layout (Advanced) |
| library/rex-mermaid-diagrams/references/advanced-features.md | Look Options | mermaid-diagrams/references/advanced-features.md | Look Options |
| library/rex-mermaid-diagrams/references/advanced-features.md | Classic Look | mermaid-diagrams/references/advanced-features.md | Classic Look |
| library/rex-mermaid-diagrams/references/advanced-features.md | Hand-Drawn Look | mermaid-diagrams/references/advanced-features.md | Hand-Drawn Look |
| library/rex-mermaid-diagrams/references/advanced-features.md | Complete Configuration Example | mermaid-diagrams/references/advanced-features.md | Complete Configuration Example |
| library/rex-mermaid-diagrams/references/advanced-features.md | Diagram-Specific Styling | mermaid-diagrams/references/advanced-features.md | Diagram-Specific Styling |
| library/rex-mermaid-diagrams/references/advanced-features.md | Flowchart Styling | mermaid-diagrams/references/advanced-features.md | Flowchart Styling |
| library/rex-mermaid-diagrams/references/advanced-features.md | Sequence Diagram Styling | mermaid-diagrams/references/advanced-features.md | Sequence Diagram Styling |
| library/rex-mermaid-diagrams/references/advanced-features.md | Class Diagram Styling | mermaid-diagrams/references/advanced-features.md | Class Diagram Styling |
| library/rex-mermaid-diagrams/references/advanced-features.md | Directional Hints | mermaid-diagrams/references/advanced-features.md | Directional Hints |
| library/rex-mermaid-diagrams/references/advanced-features.md | Click Events and Links | mermaid-diagrams/references/advanced-features.md | Click Events and Links |
| library/rex-mermaid-diagrams/references/advanced-features.md | Tooltips | mermaid-diagrams/references/advanced-features.md | Tooltips |
| library/rex-mermaid-diagrams/references/advanced-features.md | Subgraph Styling | mermaid-diagrams/references/advanced-features.md | Subgraph Styling |
| library/rex-mermaid-diagrams/references/advanced-features.md | Comments and Documentation | mermaid-diagrams/references/advanced-features.md | Comments and Documentation |
| library/rex-mermaid-diagrams/references/advanced-features.md | Complex Styling Example | mermaid-diagrams/references/advanced-features.md | Complex Styling Example |
| library/rex-mermaid-diagrams/references/advanced-features.md | Responsive Sizing | mermaid-diagrams/references/advanced-features.md | Responsive Sizing |
| library/rex-mermaid-diagrams/references/advanced-features.md | SVG Export Options | mermaid-diagrams/references/advanced-features.md | SVG Export Options |
| library/rex-mermaid-diagrams/references/advanced-features.md | Best Practices for Advanced Features | mermaid-diagrams/references/advanced-features.md | Best Practices for Advanced Features |
| library/rex-mermaid-diagrams/references/advanced-features.md | Accessibility Considerations | mermaid-diagrams/references/advanced-features.md | Accessibility Considerations |
| library/rex-mermaid-diagrams/references/advanced-features.md | Performance Considerations | mermaid-diagrams/references/advanced-features.md | Performance Considerations |
| library/rex-mermaid-diagrams/references/advanced-features.md | Integration Examples | mermaid-diagrams/references/advanced-features.md | Integration Examples |
| library/rex-mermaid-diagrams/references/advanced-features.md | Markdown Files | mermaid-diagrams/references/advanced-features.md | Markdown Files |
| library/rex-mermaid-diagrams/references/advanced-features.md | HTML Files | mermaid-diagrams/references/advanced-features.md | HTML Files |
| library/rex-mermaid-diagrams/references/advanced-features.md | React Components | mermaid-diagrams/references/advanced-features.md | React Components |
| library/rex-mermaid-diagrams/references/architecture-diagrams.md | Architecture Diagrams Reference | mermaid-diagrams/references/architecture-diagrams.md | Architecture Diagrams Reference |
| library/rex-mermaid-diagrams/references/architecture-diagrams.md | Basic Syntax | mermaid-diagrams/references/architecture-diagrams.md | Basic Syntax |
| library/rex-mermaid-diagrams/references/architecture-diagrams.md | Building Blocks | mermaid-diagrams/references/architecture-diagrams.md | Building Blocks |
| library/rex-mermaid-diagrams/references/architecture-diagrams.md | Groups | mermaid-diagrams/references/architecture-diagrams.md | Groups |
| library/rex-mermaid-diagrams/references/architecture-diagrams.md | Services | mermaid-diagrams/references/architecture-diagrams.md | Services |
| library/rex-mermaid-diagrams/references/architecture-diagrams.md | Edges | mermaid-diagrams/references/architecture-diagrams.md | Edges |
| library/rex-mermaid-diagrams/references/architecture-diagrams.md | Junctions | mermaid-diagrams/references/architecture-diagrams.md | Junctions |
| library/rex-mermaid-diagrams/references/architecture-diagrams.md | Icons | mermaid-diagrams/references/architecture-diagrams.md | Icons |
| library/rex-mermaid-diagrams/references/architecture-diagrams.md | @iconify-json Icon Packs | mermaid-diagrams/references/architecture-diagrams.md | @iconify-json Icon Packs |
| library/rex-mermaid-diagrams/references/architecture-diagrams.md | Complex Example | mermaid-diagrams/references/architecture-diagrams.md | Complex Example |
| library/rex-mermaid-diagrams/references/architecture-diagrams.md | Edge Patterns | mermaid-diagrams/references/architecture-diagrams.md | Edge Patterns |
| library/rex-mermaid-diagrams/references/architecture-diagrams.md | Group Edges | mermaid-diagrams/references/architecture-diagrams.md | Group Edges |
| library/rex-mermaid-diagrams/references/architecture-diagrams.md | Best Practices | mermaid-diagrams/references/architecture-diagrams.md | Best Practices |
| library/rex-mermaid-diagrams/references/architecture-diagrams.md | Reference | mermaid-diagrams/references/architecture-diagrams.md | Reference |
| library/rex-mermaid-diagrams/references/c4-diagrams.md | C4 Model Diagrams | mermaid-diagrams/references/c4-diagrams.md | C4 Model Diagrams |
| library/rex-mermaid-diagrams/references/c4-diagrams.md | C4 Model Levels | mermaid-diagrams/references/c4-diagrams.md | C4 Model Levels |
| library/rex-mermaid-diagrams/references/c4-diagrams.md | C4 Context Diagram | mermaid-diagrams/references/c4-diagrams.md | C4 Context Diagram |
| library/rex-mermaid-diagrams/references/c4-diagrams.md | Basic Syntax | mermaid-diagrams/references/c4-diagrams.md | Basic Syntax |
| library/rex-mermaid-diagrams/references/c4-diagrams.md | Elements | mermaid-diagrams/references/c4-diagrams.md | Elements |
| library/rex-mermaid-diagrams/references/c4-diagrams.md | Comprehensive Context Example | mermaid-diagrams/references/c4-diagrams.md | Comprehensive Context Example |
| library/rex-mermaid-diagrams/references/c4-diagrams.md | C4 Container Diagram | mermaid-diagrams/references/c4-diagrams.md | C4 Container Diagram |
| library/rex-mermaid-diagrams/references/c4-diagrams.md | Container Elements | mermaid-diagrams/references/c4-diagrams.md | Container Elements |
| library/rex-mermaid-diagrams/references/c4-diagrams.md | Container Boundaries | mermaid-diagrams/references/c4-diagrams.md | Container Boundaries |
| library/rex-mermaid-diagrams/references/c4-diagrams.md | Comprehensive Container Example | mermaid-diagrams/references/c4-diagrams.md | Comprehensive Container Example |
| library/rex-mermaid-diagrams/references/c4-diagrams.md | C4 Component Diagram | mermaid-diagrams/references/c4-diagrams.md | C4 Component Diagram |
| library/rex-mermaid-diagrams/references/c4-diagrams.md | Comprehensive Component Example | mermaid-diagrams/references/c4-diagrams.md | Comprehensive Component Example |
| library/rex-mermaid-diagrams/references/c4-diagrams.md | Microservices Architecture Example | mermaid-diagrams/references/c4-diagrams.md | Microservices Architecture Example |
| library/rex-mermaid-diagrams/references/c4-diagrams.md | Best Practices | mermaid-diagrams/references/c4-diagrams.md | Best Practices |
| library/rex-mermaid-diagrams/references/c4-diagrams.md | Common Architecture Patterns | mermaid-diagrams/references/c4-diagrams.md | Common Architecture Patterns |
| library/rex-mermaid-diagrams/references/c4-diagrams.md | Monolithic Application | mermaid-diagrams/references/c4-diagrams.md | Monolithic Application |
| library/rex-mermaid-diagrams/references/c4-diagrams.md | Three-Tier Architecture | mermaid-diagrams/references/c4-diagrams.md | Three-Tier Architecture |
| library/rex-mermaid-diagrams/references/c4-diagrams.md | Event-Driven Architecture | mermaid-diagrams/references/c4-diagrams.md | Event-Driven Architecture |
| library/rex-mermaid-diagrams/references/class-diagrams.md | Class Diagrams | mermaid-diagrams/references/class-diagrams.md | Class Diagrams |
| library/rex-mermaid-diagrams/references/class-diagrams.md | Basic Syntax | mermaid-diagrams/references/class-diagrams.md | Basic Syntax |
| library/rex-mermaid-diagrams/references/class-diagrams.md | Define Classes with Members | mermaid-diagrams/references/class-diagrams.md | Define Classes with Members |
| library/rex-mermaid-diagrams/references/class-diagrams.md | Relationships | mermaid-diagrams/references/class-diagrams.md | Relationships |
| library/rex-mermaid-diagrams/references/class-diagrams.md | Association (`--`) | mermaid-diagrams/references/class-diagrams.md | Association (`--`) |
| library/rex-mermaid-diagrams/references/class-diagrams.md | Composition (`*--`) | mermaid-diagrams/references/class-diagrams.md | Composition (`*--`) |
| library/rex-mermaid-diagrams/references/class-diagrams.md | Aggregation (`o--`) | mermaid-diagrams/references/class-diagrams.md | Aggregation (`o--`) |
| library/rex-mermaid-diagrams/references/class-diagrams.md | Inheritance (`<\|--`) | mermaid-diagrams/references/class-diagrams.md | Inheritance (`<\|--`) |
| library/rex-mermaid-diagrams/references/class-diagrams.md | Dependency (`<..`) | mermaid-diagrams/references/class-diagrams.md | Dependency (`<..`) |
| library/rex-mermaid-diagrams/references/class-diagrams.md | Realization/Implementation (`<\|..`) | mermaid-diagrams/references/class-diagrams.md | Realization/Implementation (`<\|..`) |
| library/rex-mermaid-diagrams/references/class-diagrams.md | Multiplicity | mermaid-diagrams/references/class-diagrams.md | Multiplicity |
| library/rex-mermaid-diagrams/references/class-diagrams.md | Relationship Labels | mermaid-diagrams/references/class-diagrams.md | Relationship Labels |
| library/rex-mermaid-diagrams/references/class-diagrams.md | Class Stereotypes | mermaid-diagrams/references/class-diagrams.md | Class Stereotypes |
| library/rex-mermaid-diagrams/references/class-diagrams.md | Abstract Classes and Methods | mermaid-diagrams/references/class-diagrams.md | Abstract Classes and Methods |
| library/rex-mermaid-diagrams/references/class-diagrams.md | Generic Classes | mermaid-diagrams/references/class-diagrams.md | Generic Classes |
| library/rex-mermaid-diagrams/references/class-diagrams.md | Comprehensive Example: E-Commerce Domain | mermaid-diagrams/references/class-diagrams.md | Comprehensive Example: E-Commerce Domain |
| library/rex-mermaid-diagrams/references/class-diagrams.md | Domain-Driven Design Patterns | mermaid-diagrams/references/class-diagrams.md | Domain-Driven Design Patterns |
| library/rex-mermaid-diagrams/references/class-diagrams.md | Entities | mermaid-diagrams/references/class-diagrams.md | Entities |
| library/rex-mermaid-diagrams/references/class-diagrams.md | Value Objects | mermaid-diagrams/references/class-diagrams.md | Value Objects |
| library/rex-mermaid-diagrams/references/class-diagrams.md | Aggregates | mermaid-diagrams/references/class-diagrams.md | Aggregates |
| library/rex-mermaid-diagrams/references/class-diagrams.md | Tips for Effective Class Diagrams | mermaid-diagrams/references/class-diagrams.md | Tips for Effective Class Diagrams |
| library/rex-mermaid-diagrams/references/class-diagrams.md | Common Patterns | mermaid-diagrams/references/class-diagrams.md | Common Patterns |
| library/rex-mermaid-diagrams/references/class-diagrams.md | Repository Pattern | mermaid-diagrams/references/class-diagrams.md | Repository Pattern |
| library/rex-mermaid-diagrams/references/class-diagrams.md | Factory Pattern | mermaid-diagrams/references/class-diagrams.md | Factory Pattern |
| library/rex-mermaid-diagrams/references/class-diagrams.md | Strategy Pattern | mermaid-diagrams/references/class-diagrams.md | Strategy Pattern |
| library/rex-mermaid-diagrams/references/erd-diagrams.md | Entity Relationship Diagrams (ERD) | mermaid-diagrams/references/erd-diagrams.md | Entity Relationship Diagrams (ERD) |
| library/rex-mermaid-diagrams/references/erd-diagrams.md | Basic Syntax | mermaid-diagrams/references/erd-diagrams.md | Basic Syntax |
| library/rex-mermaid-diagrams/references/erd-diagrams.md | Define Entities | mermaid-diagrams/references/erd-diagrams.md | Define Entities |
| library/rex-mermaid-diagrams/references/erd-diagrams.md | Entity Attributes | mermaid-diagrams/references/erd-diagrams.md | Entity Attributes |
| library/rex-mermaid-diagrams/references/erd-diagrams.md | Relationships | mermaid-diagrams/references/erd-diagrams.md | Relationships |
| library/rex-mermaid-diagrams/references/erd-diagrams.md | Relationship Symbols | mermaid-diagrams/references/erd-diagrams.md | Relationship Symbols |
| library/rex-mermaid-diagrams/references/erd-diagrams.md | Common Relationships | mermaid-diagrams/references/erd-diagrams.md | Common Relationships |
| library/rex-mermaid-diagrams/references/erd-diagrams.md | Relationship with Labels | mermaid-diagrams/references/erd-diagrams.md | Relationship with Labels |
| library/rex-mermaid-diagrams/references/erd-diagrams.md | Data Types | mermaid-diagrams/references/erd-diagrams.md | Data Types |
| library/rex-mermaid-diagrams/references/erd-diagrams.md | Comprehensive Example: E-Commerce Database | mermaid-diagrams/references/erd-diagrams.md | Comprehensive Example: E-Commerce Database |
| library/rex-mermaid-diagrams/references/erd-diagrams.md | Blog Platform Schema | mermaid-diagrams/references/erd-diagrams.md | Blog Platform Schema |
| library/rex-mermaid-diagrams/references/erd-diagrams.md | Social Media Schema | mermaid-diagrams/references/erd-diagrams.md | Social Media Schema |
| library/rex-mermaid-diagrams/references/erd-diagrams.md | Best Practices | mermaid-diagrams/references/erd-diagrams.md | Best Practices |
| library/rex-mermaid-diagrams/references/erd-diagrams.md | Common Patterns | mermaid-diagrams/references/erd-diagrams.md | Common Patterns |
| library/rex-mermaid-diagrams/references/erd-diagrams.md | Self-Referencing (Hierarchical) | mermaid-diagrams/references/erd-diagrams.md | Self-Referencing (Hierarchical) |
| library/rex-mermaid-diagrams/references/erd-diagrams.md | Junction Table (Many-to-Many) | mermaid-diagrams/references/erd-diagrams.md | Junction Table (Many-to-Many) |
| library/rex-mermaid-diagrams/references/erd-diagrams.md | Polymorphic Relationship | mermaid-diagrams/references/erd-diagrams.md | Polymorphic Relationship |
| library/rex-mermaid-diagrams/references/erd-diagrams.md | Soft Deletes | mermaid-diagrams/references/erd-diagrams.md | Soft Deletes |
| library/rex-mermaid-diagrams/references/erd-diagrams.md | Audit Trail | mermaid-diagrams/references/erd-diagrams.md | Audit Trail |
| library/rex-mermaid-diagrams/references/erd-diagrams.md | Tips for Database Design | mermaid-diagrams/references/erd-diagrams.md | Tips for Database Design |
| library/rex-mermaid-diagrams/references/flowcharts.md | Flowcharts | mermaid-diagrams/references/flowcharts.md | Flowcharts |
| library/rex-mermaid-diagrams/references/flowcharts.md | Basic Syntax | mermaid-diagrams/references/flowcharts.md | Basic Syntax |
| library/rex-mermaid-diagrams/references/flowcharts.md | Node Shapes | mermaid-diagrams/references/flowcharts.md | Node Shapes |
| library/rex-mermaid-diagrams/references/flowcharts.md | Rectangle (default) | mermaid-diagrams/references/flowcharts.md | Rectangle (default) |
| library/rex-mermaid-diagrams/references/flowcharts.md | Rounded Rectangle | mermaid-diagrams/references/flowcharts.md | Rounded Rectangle |
| library/rex-mermaid-diagrams/references/flowcharts.md | Stadium/Pill Shape | mermaid-diagrams/references/flowcharts.md | Stadium/Pill Shape |
| library/rex-mermaid-diagrams/references/flowcharts.md | Subroutine (Double Border) | mermaid-diagrams/references/flowcharts.md | Subroutine (Double Border) |
| library/rex-mermaid-diagrams/references/flowcharts.md | Cylindrical (Database) | mermaid-diagrams/references/flowcharts.md | Cylindrical (Database) |
| library/rex-mermaid-diagrams/references/flowcharts.md | Circle | mermaid-diagrams/references/flowcharts.md | Circle |
| library/rex-mermaid-diagrams/references/flowcharts.md | Asymmetric/Flag | mermaid-diagrams/references/flowcharts.md | Asymmetric/Flag |
| library/rex-mermaid-diagrams/references/flowcharts.md | Rhombus (Decision) | mermaid-diagrams/references/flowcharts.md | Rhombus (Decision) |
| library/rex-mermaid-diagrams/references/flowcharts.md | Hexagon | mermaid-diagrams/references/flowcharts.md | Hexagon |
| library/rex-mermaid-diagrams/references/flowcharts.md | Parallelogram (Input/Output) | mermaid-diagrams/references/flowcharts.md | Parallelogram (Input/Output) |
| library/rex-mermaid-diagrams/references/flowcharts.md | Trapezoid | mermaid-diagrams/references/flowcharts.md | Trapezoid |
| library/rex-mermaid-diagrams/references/flowcharts.md | Connections | mermaid-diagrams/references/flowcharts.md | Connections |
| library/rex-mermaid-diagrams/references/flowcharts.md | Basic Arrow | mermaid-diagrams/references/flowcharts.md | Basic Arrow |
| library/rex-mermaid-diagrams/references/flowcharts.md | Open Link (No Arrow) | mermaid-diagrams/references/flowcharts.md | Open Link (No Arrow) |
| library/rex-mermaid-diagrams/references/flowcharts.md | Text on Links | mermaid-diagrams/references/flowcharts.md | Text on Links |
| library/rex-mermaid-diagrams/references/flowcharts.md | Dotted Links | mermaid-diagrams/references/flowcharts.md | Dotted Links |
| library/rex-mermaid-diagrams/references/flowcharts.md | Thick Links | mermaid-diagrams/references/flowcharts.md | Thick Links |
| library/rex-mermaid-diagrams/references/flowcharts.md | Chaining | mermaid-diagrams/references/flowcharts.md | Chaining |
| library/rex-mermaid-diagrams/references/flowcharts.md | Multi-directional | mermaid-diagrams/references/flowcharts.md | Multi-directional |
| library/rex-mermaid-diagrams/references/flowcharts.md | Subgraphs | mermaid-diagrams/references/flowcharts.md | Subgraphs |
| library/rex-mermaid-diagrams/references/flowcharts.md | Nested Subgraphs | mermaid-diagrams/references/flowcharts.md | Nested Subgraphs |
| library/rex-mermaid-diagrams/references/flowcharts.md | Subgraph Direction | mermaid-diagrams/references/flowcharts.md | Subgraph Direction |
| library/rex-mermaid-diagrams/references/flowcharts.md | Styling | mermaid-diagrams/references/flowcharts.md | Styling |
| library/rex-mermaid-diagrams/references/flowcharts.md | Individual Node Styling | mermaid-diagrams/references/flowcharts.md | Individual Node Styling |
| library/rex-mermaid-diagrams/references/flowcharts.md | Class-based Styling | mermaid-diagrams/references/flowcharts.md | Class-based Styling |
| library/rex-mermaid-diagrams/references/flowcharts.md | Link Styling | mermaid-diagrams/references/flowcharts.md | Link Styling |
| library/rex-mermaid-diagrams/references/flowcharts.md | Comprehensive Example: User Registration Flow | mermaid-diagrams/references/flowcharts.md | Comprehensive Example: User Registration Flow |
| library/rex-mermaid-diagrams/references/flowcharts.md | Algorithm Example: Binary Search | mermaid-diagrams/references/flowcharts.md | Algorithm Example: Binary Search |
| library/rex-mermaid-diagrams/references/flowcharts.md | CI/CD Pipeline | mermaid-diagrams/references/flowcharts.md | CI/CD Pipeline |
| library/rex-mermaid-diagrams/references/flowcharts.md | E-Commerce Checkout Flow | mermaid-diagrams/references/flowcharts.md | E-Commerce Checkout Flow |
| library/rex-mermaid-diagrams/references/flowcharts.md | Decision Matrix Example | mermaid-diagrams/references/flowcharts.md | Decision Matrix Example |
| library/rex-mermaid-diagrams/references/flowcharts.md | Best Practices | mermaid-diagrams/references/flowcharts.md | Best Practices |
| library/rex-mermaid-diagrams/references/flowcharts.md | Common Patterns | mermaid-diagrams/references/flowcharts.md | Common Patterns |
| library/rex-mermaid-diagrams/references/flowcharts.md | Simple Linear Flow | mermaid-diagrams/references/flowcharts.md | Simple Linear Flow |
| library/rex-mermaid-diagrams/references/flowcharts.md | Branching Decision | mermaid-diagrams/references/flowcharts.md | Branching Decision |
| library/rex-mermaid-diagrams/references/flowcharts.md | Loop Pattern | mermaid-diagrams/references/flowcharts.md | Loop Pattern |
| library/rex-mermaid-diagrams/references/flowcharts.md | Error Handling | mermaid-diagrams/references/flowcharts.md | Error Handling |
| library/rex-mermaid-diagrams/references/sequence-diagrams.md | Sequence Diagrams | mermaid-diagrams/references/sequence-diagrams.md | Sequence Diagrams |
| library/rex-mermaid-diagrams/references/sequence-diagrams.md | Basic Syntax | mermaid-diagrams/references/sequence-diagrams.md | Basic Syntax |
| library/rex-mermaid-diagrams/references/sequence-diagrams.md | Participants and Actors | mermaid-diagrams/references/sequence-diagrams.md | Participants and Actors |
| library/rex-mermaid-diagrams/references/sequence-diagrams.md | Message Types | mermaid-diagrams/references/sequence-diagrams.md | Message Types |
| library/rex-mermaid-diagrams/references/sequence-diagrams.md | Solid Arrow (Synchronous) | mermaid-diagrams/references/sequence-diagrams.md | Solid Arrow (Synchronous) |
| library/rex-mermaid-diagrams/references/sequence-diagrams.md | Open Arrow (Asynchronous) | mermaid-diagrams/references/sequence-diagrams.md | Open Arrow (Asynchronous) |
| library/rex-mermaid-diagrams/references/sequence-diagrams.md | Cross/X (Delete) | mermaid-diagrams/references/sequence-diagrams.md | Cross/X (Delete) |
| library/rex-mermaid-diagrams/references/sequence-diagrams.md | Activations | mermaid-diagrams/references/sequence-diagrams.md | Activations |
| library/rex-mermaid-diagrams/references/sequence-diagrams.md | Alt/Else (Conditional Logic) | mermaid-diagrams/references/sequence-diagrams.md | Alt/Else (Conditional Logic) |
| library/rex-mermaid-diagrams/references/sequence-diagrams.md | Opt (Optional) | mermaid-diagrams/references/sequence-diagrams.md | Opt (Optional) |
| library/rex-mermaid-diagrams/references/sequence-diagrams.md | Par (Parallel) | mermaid-diagrams/references/sequence-diagrams.md | Par (Parallel) |
| library/rex-mermaid-diagrams/references/sequence-diagrams.md | Loop | mermaid-diagrams/references/sequence-diagrams.md | Loop |
| library/rex-mermaid-diagrams/references/sequence-diagrams.md | Break (Early Exit) | mermaid-diagrams/references/sequence-diagrams.md | Break (Early Exit) |
| library/rex-mermaid-diagrams/references/sequence-diagrams.md | Notes | mermaid-diagrams/references/sequence-diagrams.md | Notes |
| library/rex-mermaid-diagrams/references/sequence-diagrams.md | Note over single participant | mermaid-diagrams/references/sequence-diagrams.md | Note over single participant |
| library/rex-mermaid-diagrams/references/sequence-diagrams.md | Note across participants | mermaid-diagrams/references/sequence-diagrams.md | Note across participants |
| library/rex-mermaid-diagrams/references/sequence-diagrams.md | Right/Left notes | mermaid-diagrams/references/sequence-diagrams.md | Right/Left notes |
| library/rex-mermaid-diagrams/references/sequence-diagrams.md | Sequence Numbers | mermaid-diagrams/references/sequence-diagrams.md | Sequence Numbers |
| library/rex-mermaid-diagrams/references/sequence-diagrams.md | Links and Tooltips | mermaid-diagrams/references/sequence-diagrams.md | Links and Tooltips |
| library/rex-mermaid-diagrams/references/sequence-diagrams.md | Comprehensive Example: User Authentication Flow | mermaid-diagrams/references/sequence-diagrams.md | Comprehensive Example: User Authentication Flow |
| library/rex-mermaid-diagrams/references/sequence-diagrams.md | API Request/Response Example | mermaid-diagrams/references/sequence-diagrams.md | API Request/Response Example |
| library/rex-mermaid-diagrams/references/sequence-diagrams.md | Microservices Communication | mermaid-diagrams/references/sequence-diagrams.md | Microservices Communication |
| library/rex-mermaid-diagrams/references/sequence-diagrams.md | Best Practices | mermaid-diagrams/references/sequence-diagrams.md | Best Practices |
| library/rex-mermaid-diagrams/references/sequence-diagrams.md | Common Use Cases | mermaid-diagrams/references/sequence-diagrams.md | Common Use Cases |
| library/rex-mermaid-diagrams/references/sequence-diagrams.md | Authentication | mermaid-diagrams/references/sequence-diagrams.md | Authentication |
| library/rex-mermaid-diagrams/references/sequence-diagrams.md | API Operations | mermaid-diagrams/references/sequence-diagrams.md | API Operations |
| library/rex-mermaid-diagrams/references/sequence-diagrams.md | System Integration | mermaid-diagrams/references/sequence-diagrams.md | System Integration |
| library/rex-mermaid-diagrams/references/sequence-diagrams.md | Business Processes | mermaid-diagrams/references/sequence-diagrams.md | Business Processes |
| library/rex-skill-language/SKILL.md | Skill Language | skill-language/SKILL.md | Skill Language |
| library/rex-skill-language/SKILL.md | Procedure | skill-language/SKILL.md | Procedure |
| library/rex-skill-language/SKILL.md | STRUCTURE | skill-language/SKILL.md | STRUCTURE |
| library/rex-skill-language/SKILL.md | CUT | skill-language/SKILL.md | CUT |
| library/rex-skill-language/SKILL.md | KEEP FULL | skill-language/SKILL.md | KEEP FULL |
| library/rex-skill-language/SKILL.md | SAFETY | skill-language/SKILL.md | SAFETY |
| library/rex-skill-language/SKILL.md | VERBS | skill-language/SKILL.md | VERBS |
| library/rex-skill-language/SKILL.md | WORDS | skill-language/SKILL.md | WORDS |
| library/rex-skill-language/SKILL.md | METADATA | skill-language/SKILL.md | METADATA |
| skills/rex-pr-review/SKILL.md | Pull Request Review | pr-review/SKILL.md | Pull Request Review |
| skills/rex-pr-review/SKILL.md | Words | pr-review/SKILL.md | Words |
| skills/rex-pr-review/SKILL.md | Rules | pr-review/SKILL.md | Rules |
| skills/rex-pr-review/SKILL.md | Stage 1 — Inputs | pr-review/SKILL.md | Stage 1 — Inputs |
| skills/rex-pr-review/SKILL.md | Stage 2 — Read | pr-review/SKILL.md | Stage 2 — Read |
| skills/rex-pr-review/SKILL.md | Stage 3 — Questions | pr-review/SKILL.md | Stage 3 — Questions |
| skills/rex-pr-review/SKILL.md | Stage 4 — Proof | pr-review/SKILL.md | Stage 4 — Proof |
| skills/rex-pr-review/SKILL.md | Stage 5 — Verdict + report | pr-review/SKILL.md | Stage 5 — Verdict + report |
| skills/rex-simplify/SKILL.md | Simplify | simplify/SKILL.md | Simplify |
| skills/rex-simplify/SKILL.md | Words | simplify/SKILL.md | Words |
| skills/rex-simplify/SKILL.md | Inputs | simplify/SKILL.md | Inputs |
| skills/rex-simplify/SKILL.md | Rules | simplify/SKILL.md | Rules |
| skills/rex-simplify/how-to.md | How to simplify | simplify/how-to.md | How to simplify |
| skills/rex-simplify/how-to.md | Why content fails | simplify/how-to.md | Why content fails |
| skills/rex-simplify/how-to.md | Stage 1 — Message | simplify/how-to.md | Stage 1 — Message |
| skills/rex-simplify/how-to.md | Stage 2 — Read | simplify/how-to.md | Stage 2 — Read |
| skills/rex-simplify/how-to.md | Stage 3 — Rebuild | simplify/how-to.md | Stage 3 — Rebuild |
| skills/rex-simplify/how-to.md | Stage 4 — Cut | simplify/how-to.md | Stage 4 — Cut |
| skills/rex-simplify/how-to.md | Form by kind | simplify/how-to.md | Form by kind |
| skills/rex-simplify/how-to.md | Stage 5 — Check | simplify/how-to.md | Stage 5 — Check |
| skills/rex-simplify/how-to.md | Result | simplify/how-to.md | Result |

## Spans kept

| Span | File | Reason |
| --- | --- | --- |
| tests/integration/README.md | code-tests-integration-testing/SKILL.md | Path of the runbook file in the repo under test, not a library file. The source holds it in the tree of this section. |
| tests/integration/README.md | code-tests-integration-testing/real-funds.md | Same path, as in the source heading Runbook requirement and its checklist. |
| tests/integration/README.md | code-tests-integration-testing/real-funds-code.md | Same path, in the Rust form of the same heading. |
| docs/tests.md | simplify/how-to.md | Example sentence inside stage 4 ("The full test list is in `docs/tests.md`."), a file of the reader's repo, not a file of the library. Carried unchanged. |
| ${TMPDIR:-/tmp}/validation-<task-slug>-<yyyymmdd-hhmm>.md | prompt-validation/SKILL.md | Path of the temporary validation file, outside every library and repo. Written for this library. |

## Harness text kept

The acceptance grep (`rex[-_]`, SuperRex, super-rex, Claude Code, `.claude/`, `.rex/`) prints no line in `library/`, so this table has no row. Text kept for one harness or model family that the grep does not catch is named on the "Kept for one harness or model family" line of its skill: the Codex CLI text of `codex-adversarial-review` and the Claude-model tier files of `agent-prompting`.

| Line | Text | Reason |
| --- | --- | --- |

## Not copied

Each of these five skills is an operating instruction of SuperRex's own mod and means nothing outside it (D11). Each sits in `skills/` of the plugin.

- `orchestration-builder`: the SuperRex entry skill. It classifies a request, opens a job with the mod's tools, records the plan, and runs, delivers and closes the job.
- `orchestration-master`: the SuperRex master skill. It cuts a goal into jobs, starts one builder for each job with `rex_build`, and checks each delivered job.
- `rex-deliver`: Git delivery of one SuperRex job: job branch in its job worktree, one squash commit merged through `rex_merge`, guarded clean-up.
- `rex-feedback`: root cause analysis of one SuperRex job, which ends in one `rex feedback` call.
- `rex-rules`: a router to the SuperRex skill library, which Claude Code does not list. It finds the skills of a task by search and reads each one with `rex_skill`.
