---
name: srv-errors
description: Rules for error messages and error types that say what failed, why, and what the caller can do next.
when_to_use: Use when a task writes code that can fail.
metadata:
  kind: rule
  category: coding-standards
  claims:
    facts: { writes_code: true }
    touches: [outside-input, retry]
  placement: full
  intents:
    - write a clear error message
    - handle errors from a network call
    - choose an error type
  files:
    - { path: rust.md, role: language, language: rust }
    - { path: go.md, role: language, language: go }
    - { path: python.md, role: language, language: python }
    - { path: ts.md, role: language, language: ts }
---
# Errors

Each error says what failed, why, and what to do next. Retry only what can pass on a retry.

Rust: read `rust.md`. Go: read `go.md`. Python: read `python.md`. TypeScript: read `ts.md`.
