---
name: code-errors
description: >
  Hard rules for error handling: errors are typed and carry context. Rust
  file: thiserror in libs (default), anyhow in bins, no Box<dyn Error>, no
  .unwrap() in prod.
when_to_use: >
  Use when you write error types, design Result<T,E> APIs, wrap errors, or
  write error messages, or the user asks "what error type", "how should I
  handle this error", "thiserror or anyhow", "error variants".
metadata:
  kind: rule
  category: coding-standards
  placement: full
  intents:
    - design an error type
    - write an error message
    - choose between panic and Result
  files:
    - { path: examples.md, role: language, language: rust, when: "you write an error enum, a main function, an error message or an error mapping" }
    - { path: rust.md, role: language, language: rust }
---

# Error Writing — Hard Rules

Rust: read `code-errors/rust.md` and `code-errors/examples.md`.

Each rule states intent. Apply it in idiom of your language. IF language lacks Rust feature that a rule relies on, THEN obey gap skill of that language: skill for what Rust gives by default and that language does not.

## Words

| Term | Meaning |
| --- | --- |
| Typed error | Error type or kind that caller can match with no text parse: enum, error class, sentinel value. |
| Context error | Dynamic error that collects context lines. Caller only prints it. |
| Recoverable error | Error that caller can handle: `Result`, Go `error` value, or exception in Python or TypeScript. |
| Crash | Stop on bug: panic, assert, unreachable. |

## Iron rule

**Library / shared module → typed errors. Binary entrypoint → context errors. Default typed.**

Library gives caller choice: match + recover. Binary makes end-user choice: print + exit.

Wrong default = untyped error in lib API. Forbidden. Caller cannot match. Cannot recover. Cannot compose.

## Typed errors — default

Pattern: one error type per module/concept.

### Rules

- **One error type per concept.** `ConfigError`, `AuthError`, `DbError`. Not one mega `AppError` shared.
- **Variant name = what failed.** `NotFound`, `Parse`, `Timeout`. Not `Error1`, `BadInput`.
- **Source for chain.** Wrap underlying error.
- **Carry values seen.** Path, field name, value, expected. No "something failed".
- **Error message = user-readable.** Not log dump. Reads like sentence.
- **No public inner fields that you do not want stable.** Use accessor fns.

## Context errors — bins + scripts only

### When OK

- `main()` in binary
- One-off CLI tool
- Test helpers
- Migration scripts
- Glue code where caller will only print + exit

### Rules

- **Add context at each layer that knows something new:** what it tried, which value. No bare pass-up of error with no context in application code.
- **Never context error in lib pub API.** Caller stuck.
- **Downcast rare.** IF you often downcast to specific error, THEN switch to typed errors.

## Error messages — habitability

Errors carry context. Reader 2am, paged, must fix.

### Hard rules

- **Concrete value seen.** "expected u32, got -1" > "invalid input".
- **What code tried.** "failed to read /etc/foo.toml" > "read failed".
- **Actionable next step (when known).** "missing field `port`. Add `port = 8080` to [server] section." > "missing field".
- **No "Error:" prefix.** Caller adds it.
- **IF language convention says so (Rust, Go), THEN lowercase first letter + no trailing period.** Messages compose in chains. ELSE obey convention of language.

Bad: "Error: Failed to do thing.". Good (Rust, Go): "failed to bind tcp listener on {addr}".

### Error chain reads top-down

```
failed to start server
  caused by: failed to bind tcp listener on 0.0.0.0:8080
  caused by: address already in use (os error 98)
```

Each layer add specific context. Do not repeat parent.

## Crash vs returned error — decision

| Situation | Tool |
|-----------|------|
| Bug — invariant violated | Crash: panic, unreachable, debug assert |
| Test setup | Unchecked crash on error |
| Bad caller input (lib) | Recoverable typed error |
| Missing file / network / parse | Recoverable error |
| Initialization that must succeed in `main` | Crash w/ message: WHY this can't fail |

Unchecked crash outside test = code smell. Crash w/ WHY message OK at boundaries.

## Forbidden — fix on sight

- **Untyped error in lib pub API.** Use typed error.
- **Unchecked crash in non-test code** (unwrap, non-null assertion, ignored error value). Return error, or crash w/ WHY message.
- **Context error in lib pub fn return.** Bin only.
- **String-only errors.** No source chain. No match.
- **Stringly-typed match.** Match on error text. Use variant.
- **Swallow error.** Return it, or handle it: reject input, retry, reset, or stop. Log alone is not handling. Empty catch block = swallow.
- **Print instead of return.** Library not own stdout.
- **Text-only catch-all variant.** Forces stringly-typed match. Define variant or wrap concrete.

## Migration: context errors → typed errors

Common path: prototype w/ context errors → harden into typed errors as API stabilizes.

1. Identify error sources (each added context = candidate variant).
2. Define typed error.
3. Replace context error return type w/ your typed error.
4. Wrap upstream errors as variants.
5. Caller updates: now can match.

Do not migrate binary entrypoint itself. Context errors stay there.

## Doc comments on errors

Doc of each public function of a library that can fail = lists its errors. Required.

## Checklist

- [ ] Lib code uses typed errors, not context errors, not untyped errors
- [ ] Bin/main adds context each time error passes up
- [ ] Each variant carries values seen + path/source
- [ ] Error message concrete. Case + period per language convention
- [ ] Source chained
- [ ] No unchecked crash outside tests
- [ ] No string-only errors anywhere
- [ ] Doc of public library functions lists errors
- [ ] Variant names = what failed, not generic
- [ ] No text-only catch-all

IF any fail, THEN fix before push.
