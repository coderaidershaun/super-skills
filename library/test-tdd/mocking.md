# When to Mock

Mock at **system boundaries** only, and only IF no real or local stand-in exists (test DB, temp dir, sandbox, clock that test passes in). Never mock in unit test: a test that needs a mock belongs in a contract or integration test.

Rust form of stand-in: read `test-tdd/rust.md`. TypeScript examples: read `test-tdd/mocking-code.md`.

System boundaries:

- External APIs (payment, email, etc.)
- Databases (sometimes - prefer test DB)
- Time/randomness
- File system (sometimes)

Stand-in replaces your own thin adapter interface of outside service. Do not mock vendor SDK classes: stand-in for adapter, or stub at network layer.

Do not mock:

- Your own classes/modules
- Internal collaborators
- Anything you control

## Design for Mockability

At system boundaries, design interfaces that are easy to mock:

**1. Use dependency injection**

Give external dependencies as parameters. Do not create them internally.

**2. Prefer SDK-style interfaces over generic fetchers**

Create specific functions for each external operation instead of one generic function with conditional logic.

SDK approach gives:
- Each mock returns one specific shape
- No conditional logic in test setup
- Easier to see which endpoints test exercises
- Type safety per endpoint
