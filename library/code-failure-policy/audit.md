# Audit sweep

Rules that each hit can break are in `code-failure-policy/SKILL.md`.

Rust: read `code-failure-policy/audit-code.md`.

Search code for:

- Swallowed error.
- Catch-all class arm.
- Exit outside main.
- Retry with no limit.
- Log + continue.

Each hit = candidate. Read it before you report it.
