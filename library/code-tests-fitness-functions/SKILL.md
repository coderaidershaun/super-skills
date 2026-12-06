---
name: code-tests-fitness-functions
description: >
  Hard rules for fitness functions: few, immortal architectural invariants
  in tests/fitness/, with property tests for large input spaces, run on every CI.
when_to_use: >
  Use when you test critical invariants (orderbook reconstruction, money
  conservation, schema backward-compat), or user asks "make sure X never
  breaks", "invariant must always hold", "property test", "promote to fitness".
metadata:
  kind: rule
  category: testing
  claims:
    artefact: [fitness-test]
  placement: full
  scope: { writes_code: [true] }
  not_when: "The task writes no code."
  intents:
    - test an invariant that must always hold
    - write a property test
    - promote a test to a fitness function
  files:
    - { path: examples.md, role: language, language: rust, when: "you write a proptest fitness test, or are not sure that a test belongs in fitness" }
    - { path: rust.md, role: language, language: rust }
  open_when:
    - { skill: code-tdd, file: mocking.md, when: "a test crosses to an outside API or database, depends on time or randomness, or crosses the file system" }
    - { skill: code-tests-unit-testing, when: "you compare the test lanes" }
---

# Fitness Function Tests — Hard Rules

Rust: read `code-tests-fitness-functions/rust.md`.

Language other than Rust: apply intent of each rule in idiom of that language. IF language lacks Rust feature that a rule relies on, THEN obey gap skill of that language: skill for what Rust gives by default and that language does not.

These rules HARD. No compromise.

Sister skills:
- `code-tests-unit-testing` — TDD scaffold (promotion source)
- `code-tests-contract-seams` — module boundary
- `code-tests-integration-testing` — outside world
- `code-philosophy` — bug found → regression test → fix
- `code-ergonomics`, `code-error-writing`, `code-commenting`

## Iron rule

**Few. Immortal. Run every CI. Architectural invariants only.**

Fitness function = test of property that system MUST satisfy regardless of impl. Survives refactor. Outlives whoever wrote it. Failure = silent corruption avoided.

Different from regression test (one-shot for fixed bug). Fitness = continuous architectural validation.

## Where fitness tests live

Fitness tests live in `tests/fitness/`. One file for each invariant, named after it: `orderbook_reconstruction`, `money_conservation`, `api_backward_compat`.

Rust folder layout, run command and build trap: read `code-tests-fitness-functions/rust.md`.

## What qualifies as a fitness function

ALL must be true:

1. **Architectural invariant** — property over input space, not single-input edge case
2. **Deterministic** — given inputs, output same (property test needs determinism)
3. **Failure = silent corruption** — not loud crash (loud crash → unit catches it)
4. **Critical to product trust** — "we'd lose customers if this broke" tier
5. **Refactor-proof** — invariant survives any reasonable impl change

IF any fail, THEN not fitness. Can be contract or integration.

## Examples for this domain

- **Orderbook reconstruction:** snapshot + N updates = state after streaming N updates from snapshot. Any input order. Any update set.
- **Money conservation:** sum(account_balances_after) == sum(account_balances_before) for any internal transfer.
- **API backward compat:** v1 API request shape never breaks (regression-protect public surface).
- **Order monotonic seq:** seq numbers never go backwards in any feed under any reorder.
- **Idempotency:** same external order_id submitted twice → exactly one fill.

## Tool: property-based testing

IF input space large, THEN use property-based testing. Tool generates inputs. Shrinks failures to minimum reproducer.

Rust tool (`proptest`): read `code-tests-fitness-functions/rust.md`.

## What NOT to put in fitness

- Single-input regression test → keep inline unit test near code, OR delete after other coverage protects fix
- Flaky integration test → fix flake or delete. Fitness MUST pass every CI
- Parsing edge case → unit test or delete
- "I think this might break someday" → speculation. Wait until invariant proven critical.

## Promotion path — from unit to fitness

Per `code-tests-unit-testing`:

1. TDD function with inline unit tests
2. Tests survive multiple refactors
3. Identify invariant that tests circle
4. Express it as property test
5. Move to `tests/fitness/`, one file for invariant
6. Delete inline scaffold tests

Promote ≠ "move all unit tests up". Promote ≠ "have many fitness tests". Bar is high.

## CI requirement

- Every fitness test runs on every PR. No skip mark (ignored test).
- IF fitness fails, THEN block merge. No "we'll fix it later".
- IF slow fitness (property test with many cases), THEN cap at 256 cases for CI, full 4096 nightly. Rust form: read `code-tests-fitness-functions/rust.md`.

## Distinct from siblings

Fitness = delete **when invariant itself dies**. Mocks: no. Outside world: depends.
Table of all four lanes: `code-tests-unit-testing/SKILL.md`, section Distinct from siblings.

## Checklist

- [ ] Test lives in `tests/fitness/`, one file for each invariant
- [ ] Tests architectural invariant, not single input
- [ ] Deterministic given inputs
- [ ] IF input space large, THEN uses property-based testing
- [ ] Doc comment explains WHY this is fitness (silent-corruption risk)
- [ ] Real impls, no mocks
- [ ] Runs on every CI (no skip mark)
- [ ] Failure mode = silent corruption, not loud crash
- [ ] Survives reasonable refactor of impl

IF any fail, THEN not fitness. Move to correct sibling skill's lane.
