# Good and Bad Tests

TypeScript examples: read `test-tdd/tests-code.md`.

## Good Tests

**Public-interface tests**: Test through real interfaces, not mocks of internal parts.

Characteristics:

- Tests behavior users/callers care about
- Uses public API only
- Survives internal refactors
- Describes WHAT, not HOW
- One logical assertion per test

## Bad Tests

**Implementation-detail tests**: Coupled to internal structure.

Red flags:

- Mocks of internal collaborators
- Tests of private methods
- Asserts on call counts/order
- Test breaks on refactor without behavior change
- Test name describes HOW not WHAT
- Asserts through external means instead of interface
