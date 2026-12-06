---
name: code-smells
description: >
  Detection playbook: bad naming, smells, brittle code, rot.
when_to_use: >
  Use when you refactor unfamiliar or old code, run an audit, or user says
  "find code smells", "smell sweep", "audit naming", "what's brittle here",
  "code rot", "bit rot", "stale code", "what has gone stale", "old TODOs",
  "code quality audit", "review for smells", "is this maintainable",
  "refactor opportunities in X".
metadata:
  kind: method
  category: code-health
  claims:
    activity: [audit]
  placement: full
  scope: { writes_code: [true] }
  not_when: "The task writes no code."
  intents:
    - find code smells
    - audit names in a module
    - find stale code and old TODOs
    - refactor unfamiliar code
  files:
    - { path: brittleness.md, role: topic, when: "you look for code that breaks on a small change" }
    - { path: naming.md, role: topic, when: "you check names" }
    - { path: rot.md, role: topic, when: "you look for code that has gone stale" }
    - { path: smells.md, role: topic, when: "you look for smells" }
    - { path: sweep.md, role: language, language: rust, when: "the scope is a module or a crate" }
    - { path: rust.md, role: language, language: rust }
  open_when:
    - { skill: code-folder-management, file: audit.md, when: "you audit code" }
    - { skill: code-failure-policy, file: audit.md, when: "you audit code" }
    - { skill: code-improve-codebase-architecture, when: "you apply the deletion test" }
---

# Smell, Brittleness + Rot Detection

Rust: read `code-smells/rust.md`.

Language other than Rust: apply intent of each rule in idiom of that language. IF language lacks Rust feature that a rule relies on, THEN obey gap skill of that language: skill for what Rust gives by default and that language does not.

This skill FINDS problems. Never fixes them. Output = findings report, file:line + evidence.
Fix rules live in sisters:

- `code-ergonomics` — naming/type/signature law (fix for most Lens 1 findings)
- `code-commenting` — comment law (fix for most Lens 4 comment findings)
- `code-error-writing` — error law
- `code-external-libraries` — dependency law (fix for Lens 4 dependency findings)
- `code-philosophy` — complexity rules
- `code-improve-codebase-architecture` — deletion test (`code-improve-codebase-architecture/SKILL.md`, Three tests)

## Method

1. **Scope.** One file → read it whole, no sweep needed. Module/crate → mechanical sweep first, read hits after.
2. **Sweep finds CANDIDATES, reading confirms.** Never report from grep output alone. Grep hit that you did not read in context = not a finding. One false positive poisons whole report.
3. **Clean is a valid verdict.** "No findings above NIT" = success, not failure. Never invent findings to look useful. Fabricated nitpick costs more trust than empty report.
4. **Every finding = evidence + cost.** file:line, what it is, concrete way it bites (bug it invites, edit it taxes), one-line fix direction. No "consider maybe possibly".

Severity, three only:

| Level | Meaning |
|---|---|
| BLOCK | bug factory — invites wrong-value/wrong-order/panic defect |
| REFACTOR | taxes every future edit or reader |
| NIT | real but cheap — batch-fix or ignore |

## Lens files

IF request asks only for naming, only for brittleness, or only for rot, THEN read that one lens file. ELSE read all four lens files.

| Lens | Read | Holds |
|---|---|---|
| 1 Naming | `code-smells/naming.md` | checks for names, with sweep + confirm |
| 2 Smell catalog | `code-smells/smells.md` | smells: form + detect |
| 3 Brittleness | `code-smells/brittleness.md` | signals that break on small change |
| 4 Rot | `code-smells/rot.md` | rot rules, signals with guard, rot severity |

IF scope = module or crate, THEN run mechanical sweep before you read hits. Rust sweep block: read `code-smells/sweep.md`.

Test files: crash-on-error shortcuts are LEGAL there. Exclude tests from Lens 3 sweep for them. Include tests only for brittle-test signal. Rot applies to tests too: ignored tests, stale TODOs, dead suppressions.

## Report format

ALWAYS this shape:

```markdown
## Smell audit: <scope>

| # | Where | Lens | Smell | Sev | Evidence | Fix direction |
|---|-------|------|-------|-----|----------|---------------|

**Clean:** <what was checked and passed — one line, so a clean verdict is visible work>
**Not checked:** <anything out of scope, e.g. tests/, generated code>
```

Sort BLOCK first. Counts in closing line: `N findings: X BLOCK / Y REFACTOR / Z NIT`.

Rust sample rows: read `code-smells/rust.md`.

## Scaling

- One file → read + report inline.
- One module → sweep block + read hits + report.
- Whole crate → one subagent per top-level module that runs this skill, merge tables, dedup by file:line.
- Crate-scope rot sweep → orchestrator runs it one time. Subagents skip it.
