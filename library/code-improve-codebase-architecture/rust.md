# Improve Codebase Architecture: Rust

Rust form of rules in `code-improve-codebase-architecture/explore.md` and `code-improve-codebase-architecture/brief.md`.

## 1.2 Baseline

- [ ] Run build, clippy, fmt check, doc, tests. Record each result.

## 1.3 Map

AUDIT block of `code-folder-management` gives `pub` items that no caller reaches.

Then list each item declaration for each file:

```bash
grep -rnE '^\s*(pub(\([a-z ]+\))? )?(async )?(fn|struct|enum|trait|type|const|static|impl) ' src
```

## 1.6 Friction signals

- [ ] Interface is wider than caller needs: `pub` module that only tests use.

## 4.3 Checks for builder

- [ ] Build, clippy, fmt, doc, tests = green. Zero new warnings.
- [ ] Code-only diff = closed list + `mod` lines + `use` lines. Nothing else.
