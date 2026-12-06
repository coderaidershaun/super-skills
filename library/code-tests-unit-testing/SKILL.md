---
name: code-tests-unit-testing
description: >
  Hard rules for unit tests: inline TDD scaffolds. Delete when contract or
  integration coverage is green. Promote invariants to fitness.
when_to_use: >
  Use when you write unit tests, do TDD, or decide to keep or delete a unit
  test, or user asks "should I unit test this", "TDD this fn", "should I delete
  this test", "promote to fitness".
metadata:
  kind: rule
  category: testing
  claims:
    artefact: [unit-test]
  placement: full
  scope: { writes_code: [true] }
  not_when: "The task writes no code."
  intents:
    - write a unit test of a pure function
    - decide whether to keep or delete a unit test
    - promote a unit test to a fitness function
  files:
    - { path: rust.md, role: language, language: rust }
  open_when:
    - { skill: code-tdd, file: mocking.md, when: "a test crosses to an outside API or database, depends on time or randomness, or crosses the file system" }
    - { skill: code-tdd, when: "you run the red-green loop" }
---

# Unit Tests — Hard Rules

Rust: read `code-tests-unit-testing/rust.md`.

Language other than Rust: apply intent of each rule in idiom of that language. IF language lacks Rust feature that a rule relies on, THEN obey gap skill of that language: skill for what Rust gives by default and that language does not.

These rules HARD. No compromise.

Sister skills:
- `code-tests-contract-seams` — module-to-module
- `code-tests-integration-testing` — outside world
- `code-tests-fitness-functions` — immortal invariants (promotion target)
- `code-philosophy` — integration > unit, no mock of own code
- `code-ergonomics`, `code-error-writing`, `code-commenting`

## Iron rule

**Unit test = TDD scaffold. Delete when done. Or promote to fitness.**

Job: drive small fn into existence + catch immediate regression during TDD. IF module stable + contract or integration test covers it, THEN DELETE. Codebase hygiene > false safety.

Heterodox vs classical pyramid. This repo: integration + contract carry load. Unit = scaffold.

## Where unit tests live

**Inline. Next to code.** Rust form: read `code-tests-unit-testing/rust.md`.

NEVER `tests/unit/`. That folder convention = only for contract/integration/fitness. Unit lives with code → delete with code.

## What to unit test

Yes:
- Pure fns (no I/O, no clock, no network, no DB)
- Deterministic transforms (parse, format, compute)
- Single-struct invariants expressible in 3 lines
- Edge cases of pure logic (empty, max, min, off-by-one)

No:
- Anything that touches I/O → contract or integration
- Anything that mocks collaborator → contract (real impls) or integration (real outside)
- Anything with sleep or wall clock → integration
- Cross-module call chain → contract seam

## No mocks

Mock = wrong layer. IF you use mock library or hand-rolled fake, THEN you unit-test what belongs in contract or integration test.

Rust example (mocked DB vs pure fn): read `code-tests-unit-testing/rust.md`.

## TDD workflow

- Red → green → refactor loop: obey only steps 2 Tracer Bullet, 3 Incremental Loop, and 4 Refactor of `code-tdd/SKILL.md`.
- Then **Decide** — keep inline, promote to fitness, or delete. This step = discipline. You delete most tests.

## Removal criteria — delete when ALL true

- [ ] Module covered by contract test (seam tested) OR integration test (outside-world path tested)
- [ ] Logic stable (>2 weeks unchanged)
- [ ] Test was scaffolding for TDD. It does not assert load-bearing invariant
- [ ] Removal does not reduce signal — other tests still detect refactor

IF all 4 true, THEN delete. Do not grieve. Git remembers.

## Promotion criteria — to fitness function

IF ALL true, THEN move to `tests/fitness/`:

- Tests invariant with large input space (good property test candidate)
- Failure = silent corruption, not loud crash
- Critical to product trust
- Refactor-proof (outlives any specific impl)

Canonical example: TDD for `apply_update` of orderbook. Single-input unit served TDD. Invariant — *orderbook from snapshot + N updates = state after streaming N updates from snapshot* — is fitness material. Promote.

See `code-tests-fitness-functions` for promotion target shape.

## Distinct from siblings

| Test type | Scope | Mocks? | Outside world? | Lifespan |
|-----------|-------|--------|----------------|----------|
| **unit** | single fn, pure | no | no | scaffold — delete after green |
| contract | module ↔ module | no | no (stub outside) | as long as seam exists |
| integration | outside world | no | yes | as long as feature exists |
| fitness | architectural invariant | no | depends | until invariant dies |

## Checklist

- [ ] Test lives inline, next to code, NOT `tests/unit/`
- [ ] No mocks, no fakes, no spies
- [ ] No I/O, clock, network, DB
- [ ] Tests pure fn or single-struct invariant
- [ ] After TDD green: revisit. Delete or promote.
- [ ] IF module gained contract or integration coverage, THEN consider delete
- [ ] IF invariant load-bearing forever, THEN promote to fitness

IF any fail, THEN fix before push.
