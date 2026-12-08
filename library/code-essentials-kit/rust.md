# Code essentials: Rust

Rust form of each rule of `code-essentials-kit/SKILL.md` that has one, under same heading.

## Names and types: `code-names-and-types`

- [ ] Most general input type: `&str`, `&[T]`, `&Path`.

## Errors: `code-errors`

- [ ] Library: one typed error for each concept: `thiserror`. No `Box<dyn Error>`, no `Result<T, String>` in public API.
- [ ] Application code: `anyhow`. Add context with `.context(...)`.
- [ ] Recoverable error = `Result`. Crash = `panic!`, `unreachable!`, `assert!`.
- [ ] Outside tests: no `.unwrap()`. At boundary: `.expect("why")`.
- [ ] Never swallow error with `let _ =`.
- [ ] No `Other(String)` catch-all variant.
