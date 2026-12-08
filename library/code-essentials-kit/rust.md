# Code essentials: Rust

Rust form of each rule of `code-essentials-kit/SKILL.md` that has one, under same heading.

## Names and types: `code-names-and-types`

- [ ] Most general input type: `&str`, `&[T]`.

## Errors: `code-errors`

- [ ] Library: one typed error for each concept: `thiserror`.
- [ ] Program entry point: `anyhow`. Add context with `.context(...)` each time error passes up.
- [ ] Public API of library: no `Box<dyn Error>`, no `Result<T, String>`.
- [ ] Bad input, missing file, network failure: return `Result`.
- [ ] Outside tests: no `.unwrap()`. At boundary: `.expect("why")`.
- [ ] Never swallow error with `let _ =`.
- [ ] No `Other(String)` catch-all variant.
