# Smell, Brittleness + Rot Detection: Rust

Rust form of rules in `audit-smells-kit/SKILL.md` and its lens files. Each table holds only rows whose Rust form differs from the lens file.

## Lens files

- Panic on bug, `Result` on bad input. `unwrap` outside tests = finding unless boundary says why it cannot fail.
- Lens 2 holds smells in Rust form + clippy sweep (section Lens 2 below).
- IF scope = module or crate, THEN read `audit-smells-kit/sweep.md`. Run its sweep before you read hits.

Test files: unwrap/expect are LEGAL there. Exclude `tests/` from Lens 3 unwrap sweep. Include it only for brittle-test signal. Rot applies to tests too: ignored tests, stale TODOs, dead `allow`.

## Report format

Sample rows of report shape in `audit-smells-kit/SKILL.md`:

```markdown
| # | Where | Lens | Smell | Sev | Evidence | Fix direction |
|---|-------|------|-------|-----|----------|---------------|
| 1 | src/foo.rs:42 | naming | bool param pair | BLOCK | `copy(a, b, true, false)` at 3 call sites | CopyOpts enum |
| 2 | src/bar.rs:10 | rot | suppression outlived cause | NIT | `#[allow(dead_code)]` on fn with 2 callers | remove attribute. Guard: `clippy::allow_attributes` |
```

## Lens 1 — Naming

Lens file: `audit-smells-kit/naming.md`.

| Check | Candidate sweep | Confirm by |
|---|---|---|
| bool not a predicate | `grep -n ': bool' src/` minus `is_\|has_\|can_\|should_` | field/param read as yes/no question? |
| `get_` prefix | `grep -rn 'fn get_'` | plain getter → field name. `get` only for indexed access |
| stuttering | `module::ModuleThing` — grep module name inside its own files | path already carries context |
| conversion prefix lies | `fn as_` that allocates, `fn to_` that is free, `fn into_` taking `&self` | `as_`=free view, `to_`=work, `into_`=consumes. Callers infer COST from prefix |
| primitive obsession | pub fns taking 2+ bare `u64`/`i64`/`String` | swap-safe? `transfer(from: u64, to: u64)` compiles wrong — newtype |

## Lens 2 — Smell catalog (Rust translation)

Lens file: `audit-smells-kit/smells.md`.

| Smell | Rust form | Detect |
|---|---|---|
| Long fn | >50 production lines, does N jobs | `awk` sweep in `audit-smells-kit/sweep.md`. Confirm it is N jobs, not 1 long match |
| Divergent change / shotgun surgery | same enum matched exhaustively in 3+ files | `grep -rln 'match .*<EnumName>'` — change = N edits |
| Speculative generality | trait w/ 1 impl, generic w/ 1 instantiation, `pub` w/ no external caller | deletion test: remove it. IF only ceremony vanishes, THEN it failed rent |
| Dead code | uncalled item hidden by `pub` | downgrade declaration to private → compiler `dead_code` audits it for free |
| Temporary field | `Option<T>` field that is `Some` only in one phase | phases = enum states, not nullable fields |

Clippy does part of this sweep mechanically. Run on scoped path. Findings are candidates:

```bash
cargo clippy --all-targets -- -W clippy::too_many_arguments -W clippy::too_many_lines \
  -W clippy::cognitive_complexity -W clippy::fn_params_excessive_bools \
  -W clippy::struct_excessive_bools -W clippy::option_option \
  -W clippy::module_name_repetitions 2>&1 | grep -A2 'warning'
```

## Lens 3 — Brittleness signals

Lens file: `audit-smells-kit/brittleness.md`.

| Signal | Detect | Why it bites |
|---|---|---|
| `.unwrap()`/`.expect` on external input | `grep -rn '\.unwrap()\|\.expect(' src/` — anything downstream of network/file/env/args | first unusual input = panic in prod |
| ordering dependency | `init` flags, `assert!(ready)`, "call X before Y" in docs | types do not enforce sequence — one reorder away from breakage |
| stringly-typed seam | `&str` params matched against literals deep inside | typo compiles. Enum/newtype at boundary does not |
| float in state logic | `f64` key, `==` on floats, float money accumulator | rounding error drifts state — use integers or decimal type for money and counts |
| wall clock in state transition | `now()`/`Instant::now` decides state, not only stamps time | replay or test gives different result — give time as parameter |
| brittle tests | assert on `Debug` format, exact multi-line strings, HashMap iteration order, `sleep` | harmless refactor turns suite red → people ignore red |

## Lens 4 — Rot

Lens file: `audit-smells-kit/rot.md`.

| Signal | Detect | Confirm by | Guard |
|---|---|---|---|
| stale comment | comment names fn/type/field → `grep -rn '<name>'` finds no item | read comment against code below it. Says X, code does Y? | edit comment in same commit as code. doc links like ``[`Name`]`` + `-D rustdoc::broken_intra_doc_links` |
| commented-out code | `grep -rnE '^\s*//\s*(let\|fn\|use\|if\|match\|pub\|impl\|return)\b'` | real code, not prose example | delete. Git keeps history |
| stub that shipped | `grep -rnE '\b(todo\|unimplemented)!\('` outside tests | reachable from prod path? | `-D clippy::todo -D clippy::unimplemented` |
| suppression outlived cause | `grep -rnE '#!?\[allow\('` | remove attribute, build. No warning = dead weight. Warning = read what it hid | `#[expect(lint, reason = "…")]` — compiler warns when expectation is no longer met. `clippy::allow_attributes` bans bare `allow` |
| deprecated API | build warnings with `deprecated`, `grep -rn 'allow(deprecated)'` | replacement exists? removal in next major? | `-D deprecated` in hook |
| test that does not run | `grep -rn '#\[ignore'` | reason still holds? `cargo test -- --ignored` still passes? | `#[ignore = "reason"]`. Ignored test with no reason = finding |
| unused or stale dep | `cargo machete`, `cargo tree -d`, `cargo outdated` IF installed | dep still used? major versions behind? | remove or bump dep |
| dead cfg | `#[cfg(feature = "x")]`, x not in `[features]` | rustc `unexpected_cfgs` warning | keep `unexpected_cfgs` at warn or deny |
| stale doc example or path | commands, flags, paths in README + doc comments | `cargo test --doc` passes? command in `--help`? each path → `test -e` | doc tests run in hook. Prefer doc test to prose example |

Rot severity, Rust form:

- [ ] BLOCK: comment or doc states wrong invariant, unit, order, or `SAFETY:` rule. Reader trusts it → bug. Reachable `todo!()`. Ignored test of invariant that now fails.
