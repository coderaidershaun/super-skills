# Fitness Function Tests

Rust form and examples: read `code-tests/fitness-code.md`.

## Iron rule

**Few. Immortal. Run every CI. Architectural invariants only.**

Fitness function = test of property that system MUST satisfy regardless of impl. Survives refactor. Outlives whoever wrote it. Failure = silent corruption avoided.

Different from regression test (one-shot for fixed bug). Fitness = continuous architectural validation.

## Where fitness tests live

`tests/fitness/`. One file for each invariant, named after it: `orderbook_reconstruction`, `money_conservation`, `api_backward_compat`.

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

## What NOT to put in fitness

- Single-input regression test → keep inline unit test near code, OR delete after other coverage protects fix
- Flaky integration test → fix flake or delete. Fitness MUST pass every CI
- Parsing edge case → unit test or delete
- "I think this might break someday" → speculation. Wait until invariant proven critical.

## Promotion path — from unit to fitness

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
- IF slow fitness (property test with many cases), THEN cap at 256 cases for CI, full 4096 nightly.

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

IF any fail, THEN not fitness. Move to correct kind.
