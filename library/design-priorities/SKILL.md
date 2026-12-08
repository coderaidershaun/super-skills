---
name: design-priorities
description: >
  Hard rules for a repo's priority block: ranked qualities and Never lines in
  the root file's opening comment. Agents use it to break ties.
when_to_use: >
  Use when you start work on a repo, a plan or architecture decision has a
  tie, the priority block is missing, or the user says "repo priorities",
  "what matters most here", "rank the priorities", "constitution".
metadata:
  kind: rule
  category: design
  claims:
    touches: [trade-offs]
  placement: full
  intents:
    - break a tie between design options
    - rank the qualities of a repo
    - write the priority block of a repo
  files:
    - { path: write.md, role: topic, when: "the repo has no priority block and a person answers your questions" }
---

# Repo Priorities — Hard Rules

No best design. Only best design for this repo's ranking.
Ranking lives in code. One place. Each agent opens that file.

## Words

| Term | Meaning |
| --- | --- |
| Priority block | Lines in module comment of root file that hold Priority line + Never lines. |
| Module comment | Comment that opens file. Rust: `//!` lines. Python: module docstring. Go: `//` lines just above `package`. TypeScript, JavaScript: `/** ... */` block at top of file. |
| Priority line | Ranked list of qualities. First = most important. |
| Never line | One thing system must never do. |
| Quality | Property of system: correctness, time to ship, extensibility, latency, throughput, cost, ease of operation. |
| Root file | Root file of each package or program. Rust: `lib.rs`, ELSE `main.rs`. Go: `doc.go` of package, ELSE file of package that holds package comment (`main` package for a program). Python: `__init__.py` of top package, ELSE main module. JavaScript, TypeScript: entry file named in `package.json` (`main` or `exports`), ELSE `src/index.ts`. Other language: entry file. |
| Caller | Agent or person that started you. |

## Shape

```rust
//! Sends invoices and collects payments for small shops.
//!
//! Priorities, in order: correctness, time to ship, extensibility (new payment providers).
//! Never: charge a customer twice.
//! Never: lose a saved invoice.
```

Same lines in other language, in form of its module comment. Python:

```python
"""Sends invoices and collects payments for small shops.

Priorities, in order: correctness, time to ship, extensibility (new payment providers).
Never: charge a customer twice.
"""
```

- [ ] First line: why package or program exists. Plain English.
- [ ] Priority line starts with `Priorities, in order:`. Exact words. Agents grep for them.
- [ ] Each Never line starts with `Never:`.
- [ ] 2 to 4 qualities. Ranked. No ties. No "all equal".
- [ ] IF quality has a subject, THEN name it in brackets: `extensibility (new exchanges)`.
- [ ] IF lower quality has a floor, THEN give number: `latency (under 5 ms per message)`.
- [ ] 0 to 3 Never lines. Each one = fact that a test can prove.
- [ ] Priority block: max 8 lines. More = style guide. Skills already hold style.
- [ ] Repo with many packages (Rust workspace, monorepo): one priority block in root file of each package that has different ranking. ELSE one block in root file of main program.

## WRITE: when repo has no block

- [ ] IF repo already has priority block, THEN ask nothing. Use it.
- [ ] ELSE IF a person answers your questions, THEN read `design-priorities/write.md`. It gives questions for the person + steps to write block.
- [ ] ELSE stop and report the missing ranking to your caller.

CAUTION: Do not change a priority block without an instruction from the user. A changed ranking changes each later design decision, and no test reports it.

## READ

```
git grep -n 'Priorities, in order:'
```

- [ ] IF no priority block AND decision depends on ranking, THEN: IF a person answers questions, ask (WRITE); ELSE stop and report the missing ranking. Never guess ranking.
- [ ] IF no priority block AND decision is small + local, THEN correctness first, simplicity second. Continue.
- [ ] Put Priority line + Never lines in each brief for a subagent that designs or reviews.

## USE: break ties

```
IF two options are close, THEN pick option that serves highest quality where they differ.
IF option breaks a Never line, THEN reject option. No trade.
IF ranking does not divide options, THEN pick simpler option.
```

- [ ] State in plan or report: which quality decided, in one line.
- [ ] Reviewer: finding that names no quality and no Never line = opinion. Mark it NIT or drop it. Exception: wrong result, security fault, or loss of data is never opinion.
- [ ] Quality that priority line does not name gets no special work. No cache, no pool, no generic "for later".

## Never lines become guards

- [ ] Each Never line: one fitness function, or one reason in plan why not yet.
- [ ] Each Never line: error that breaks it gets HALT class (stop intake, keep state, alert).
- [ ] Settled decision that is not ranking does not go here. It goes at place it matters: fitness function or permanent warning comment.

## Checklist

- [ ] Priority block in root file, max 8 lines
- [ ] `Priorities, in order:` with 2 to 4 ranked qualities, no ties
- [ ] Each Never line is testable
- [ ] No CONTEXT.md, no docs folder, no ADR made for this
- [ ] Missing block + ranking decision → asked person or reported to caller, did not guess
- [ ] Plan names quality that decided each trade-off
