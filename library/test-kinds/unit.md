# Unit Tests

Rust form and examples: read `test-kinds/unit-code.md`.

## Iron rule

**Unit test = TDD scaffold. Delete when done. Or promote to fitness.**

Job: drive small fn into existence + catch immediate regression during TDD. IF module stable + contract or integration test covers it, THEN DELETE. Codebase hygiene > false safety.

## Where unit tests live

**Inline. Next to code.** NEVER `tests/unit/`. That folder convention = only for contract, integration, fitness. Unit lives with code → delete with code.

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
- Cross-module call chain → contract

## No mocks

Mock = wrong layer. IF you use mock library or hand-rolled fake, THEN you unit-test what belongs in contract or integration test.

## Workflow

1. Red → green → refactor, one test at a time.
2. **Decide**: keep inline, promote to fitness, or delete.

## Removal criteria — delete when ALL true

- [ ] Module covered by contract test (seam tested) OR integration test (outside-world path tested)
- [ ] Logic stable (>2 weeks unchanged)
- [ ] Test was scaffolding for TDD. It does not assert load-bearing invariant
- [ ] Removal does not reduce signal — other tests still detect refactor

IF all 4 true, THEN delete. Do not grieve. Git remembers.

## Promotion criteria — to fitness

IF ALL true, THEN move to `tests/fitness/` (shape: `test-kinds/fitness.md`):

- Tests invariant with large input space (good property test candidate)
- Failure = silent corruption, not loud crash
- Critical to product trust
- Refactor-proof (outlives any specific impl)

Canonical example: TDD for `apply_update` of orderbook. Single-input unit served TDD. Invariant — *orderbook from snapshot + N updates = state after streaming N updates from snapshot* — is fitness material. Promote.

## Checklist

- [ ] Test lives inline, next to code, NOT `tests/unit/`
- [ ] No mocks, no fakes, no spies
- [ ] No I/O, clock, network, DB
- [ ] Tests pure fn or single-struct invariant
- [ ] After TDD green: revisit. Delete or promote.
- [ ] IF module gained contract or integration coverage, THEN consider delete
- [ ] IF invariant load-bearing forever, THEN promote to fitness
