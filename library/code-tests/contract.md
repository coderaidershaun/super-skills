# Contract Seam Tests

Rust form and examples: read `code-tests/contract-code.md`.

## Iron rule

**Test seam. Not impls on either side.**

Seam = stable module-to-module interface inside codebase. Contract test = "if A calls B this way, B promises this shape back." Catch = refactor of A or B breaks promise → loud failure.

## What is a seam

- Stable interface between two modules
- Examples in this domain: `OrderBook → Strategy`, `Strategy → Risk`, `Risk → Executor`, `MarketData → OrderBook`
- BOTH sides = real impls in binary. Not external. Not mocked.
- Contract = method signature + error variants + ordering guarantees + invariants that seam promised

IF interface unstable, THEN too early for contract test. Wait for shape.

## Where contract tests live

`tests/contract/`. One file for each seam, named after seam: `orderbook_to_strategy`, `strategy_to_risk`.

## Use real impls. Stub only outside.

- Real `OrderBook`. Real `Strategy`. They are the seam.
- Stub network, clock, FS — anything OUTSIDE codebase.
- IF you mock module that codebase owns, THEN switch to real impl.
- IF you mock network, THEN stub it (contract) or hit it real (integration).

## What contract tests catch

- Method signature change (caller breaks)
- Error variant added/removed (caller match no longer exhaustive)
- Ordering guarantee broken (events delivered out of order)
- Invariant that seam promised (e.g., "subscriber gets snapshot before any update")
- New required parameter

IF contract test breaks under refactor, THEN seam shifts. Decide: update contract or revert refactor.

## Pattern: one test per outcome shape

For each cross-module call, write tests that cover:

- Happy path (success)
- Each error that seam can return
- Boundary: empty input, max input, concurrent calls
- Invariants under load (ordering, idempotency)

Not exhaustive coverage. Coverage of *contract*, not *impl*.

## Checklist

- [ ] Test lives in `tests/contract/`, one file for each seam
- [ ] Both sides of seam = real impls (not mocks)
- [ ] Outside world (network, clock, FS): stub, no real hit
- [ ] One test per outcome shape (success + each error + boundary)
- [ ] Asserts *contract* (signatures, ordering, errors), not impl details
- [ ] Test name describes contract clause that test proves
- [ ] Test matches expected error explicitly
