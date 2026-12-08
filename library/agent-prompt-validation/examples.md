# Prompt Validation: example

Example for rules of `agent-prompt-validation/SKILL.md`. Prompt for a Rust CLI repo.

## Validation file, before work

```markdown
# Validation: JSON output for the report command

## Prompt
> Add a --json flag to the report command so scripts can read it.
> Keep the text output exactly as it is.

## Situation
- Rust binary `ledger`. Command `report` prints a text table of accounts.
- Tests in `tests/report.rs` compare text output byte for byte.
- Crate already depends on `serde` and `serde_json`.
- `AGENTS.md`: each source file opens with a 1-2 line comment.
- Before work: `cargo test --locked`, clippy, and fmt pass.

## Good looks like
A script runs `ledger report --json` and gets one JSON document with the same
accounts and numbers as the text table. People who run `ledger report` see no change.

## MUST (not negotiable)
| ID | Check | Proof |
| --- | --- | --- |
| M1 | `report --json` prints valid JSON | `ledger report --json \| jq .` exits 0 |
| M2 | JSON holds each account + balance of text table | test compares JSON with text rows of fixture ledger |
| M3 | Text output does not change | `tests/report.rs` passes with no change to its expected text |
| M4 | `--json` is in `report --help` | `ledger report --help` prints `--json` |
| M5 | All tests, clippy, fmt pass | `cargo test --locked`, `cargo clippy --all-targets -- -D warnings`, `cargo fmt --check` |
| M6 | Changed source files open with 1-2 line comment | read first lines of each changed file |

## NEGOTIABLE (waive only for a real blocker)
| ID | Check | Proof | Waive only if |
| --- | --- | --- | --- |
| N1 | Empty ledger gives `{"accounts": []}` | test with empty fixture | `ledger` cannot load an empty file today |
| N2 | README shows one `--json` example | read README | repo has no README |
| N3 | JSON field names are snake_case | read output of M1 | existing JSON output of repo uses other case |

## Out of scope
- JSON output for other commands.
- New dependencies.

## Open questions and assumptions
- Assumed: numbers stay as strings with 2 decimals, as in text table, to keep exact values.

## Verdict
| ID | Result | Evidence |
| --- | --- | --- |
Waivers:
Overall:
```

## Verdict, after work (part)

```markdown
| ID | Result | Evidence |
| --- | --- | --- |
| M1 | PASS | `ledger report --json \| jq .` → exit 0 |
| M3 | PASS | `cargo test --test report` → 4 passed, expected text unchanged in diff |
| N2 | PASS | README "Report" section has `ledger report --json` |
Waivers: none
Overall: PASS
```

## Bad checks and good checks

| Not | Yes | Why |
| --- | --- | --- |
| "Code is clean" | "`cargo clippy -- -D warnings` exits 0" | One fact, one proof. |
| "Add JSON support" | "`ledger report --json \| jq .` exits 0" | End state, not step. |
| "Handle errors well" | "`report --json` on missing file exits 1 + prints path" | Concrete outcome. |
| MUST: "Add `--csv` too" | (nothing) | Prompt does not ask for it. Out of scope. |
