# Deepening

How to deepen a cluster of shallow modules safely, given its dependencies. Words (module, interface, seam, adapter) are in `audit-architecture-kit/SKILL.md`.

## Dependency categories

Classify each dependency of candidate. Category decides how to test deepened module across seam.

| Category | Example | Design | Test |
| --- | --- | --- | --- |
| 1. In-process | Pure compute, in-memory state, no I/O | Merge modules. No adapter. | Through new interface. |
| 2. Local stand-in | PGLite for Postgres, in-memory file system | Seam stays internal. No injected interface at external interface. | With stand-in in test suite. |
| 3. Remote but owned | Own services, internal endpoints | Interface at seam. Deep module owns logic. Transport = adapter (HTTP, gRPC, queue). | In-memory adapter. |
| 4. True external | Payment, SMS, other vendor | Module takes dependency as injected interface. | Mock adapter. Never the live vendor. |

- [ ] IF category 2 has no stand-in, THEN treat it as category 3.

## Seam discipline

- [ ] No injected interface unless 2+ adapters exist (typical: production + test).
- [ ] Internal seam (private, used by own tests) stays private. Do not expose it through interface only because tests use it.

## Tests: replace, do not layer

- [ ] Write new tests at interface of deepened module. They assert on outcomes the caller sees, not on internal state.
- [ ] IF new interface tests cover each behavior that an old test of a shallow module asserts, THEN brief can delete that old test. ELSE keep it.
- [ ] Never delete a test in a move run.
- [ ] IF a test must change when implementation changes, THEN it tests past interface.
