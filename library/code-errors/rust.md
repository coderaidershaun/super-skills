# Error Writing: Rust

Rust form of rules of `code-errors/SKILL.md`, under same heading. Every Rust error in this repo obey them.

IF you write error enum, `main`, error message, or error mapping, THEN read `code-errors/examples.md`. It has code for each section, under same heading.

## Iron rule

**Library crate / shared module → `thiserror`. Binary entrypoint → `anyhow`. Default thiserror.**

- **thiserror** = typed enum errors. Caller pattern-match. Public API contract. Zero runtime cost.
- **anyhow** = boxed dynamic error w/ context. Caller does not care. Propagate + print.

Wrong default = `Box<dyn Error>` in lib API. Forbidden.

## thiserror — default

Pattern: one enum per module/concept. Example `ConfigError`: read `code-errors/examples.md`.

### Rules

- **`#[source]` for chain.** Wrap underlying error. `?`-chain build w/ `From`.
- **`#[error("...")]` = user-readable.** Not log dump. Reads like sentence.
- **No `pub` on inner fields that you do not want stable.** Use accessor fns.

### Free `?` via thiserror From

`#[from]` = derive `From<inner>`. `?` operator works. No manual `.map_err`.

**Caveat:** `#[from]` works only IF variant has no field but the source (plus optional backtrace). IF variant carries more (path, line), THEN use `#[source]` + manual `.map_err(...)?`.

### Transparent wrap

`#[error(transparent)]`: `transparent` = pass through to inner. Use when you wrap w/o new info.

## anyhow — bins + scripts only

### Rules

- **`.context("...")` on `?` where caller adds new info.** No bare `?` on outside call (file, network, parse) in bin.
- **`bail!` for early Err.** Not `return Err(anyhow!(...))`.
- **`anyhow!("msg")` for ad-hoc.** No type definition necessary.
- **Never `anyhow::Error` in lib pub API.** Caller stuck.
- **Downcast rare.** IF you often use `.downcast_ref::<SpecificError>()`, THEN switch to thiserror.

## Error messages — habitability

Bad: `#[error("Error: Failed to do thing.")]`. Good: `#[error("failed to bind tcp listener on {addr}")]`.

`PathBuf` + `Path` have no `Display`. Write `#[error("... {}", .path.display())]`, not `{path}`: that does not compile.

## panic vs Result — decision

| Situation | Tool |
|-----------|------|
| Bug — invariant violated | `panic!` / `unreachable!` / `debug_assert!` |
| Test setup | `.unwrap()` |
| Bad caller input (lib) | `Result::Err(YourError)` |
| Missing file / network / parse | `Result::Err` |
| Initialization that must succeed in `main` | `.expect("WHY this can't fail")` |
| Index `arr[i]` known in bounds | `arr[i]` (not `.get(i).unwrap()`) |

`.unwrap()` outside test = code smell. `.expect("...")` w/ WHY message OK at boundaries.

## Forbidden — fix on sight

- **`Box<dyn Error>` in lib pub API.** Use thiserror enum.
- **`unwrap()` in non-test code.** Use `?` or `expect("WHY")`.
- **`anyhow::Error` in lib pub fn return.** Bin only.
- **String-only errors (`Result<T, String>`).** No source chain. No match.
- **Stringly-typed match.** `if e.to_string().contains("not found")`. Use variant.
- **Swallow w/ `let _ = ...`.** Return it with `?`, or handle it.
- **`println!` instead of return.** Library not own stdout.
- **Catch-all `Other(String)` variant.** Forces stringly-typed match.

## Common patterns

IF you map external error to your variant, build multi-source error with no `#[from]`, turn `Option` into `Result`, or collect Results, THEN read `code-errors/examples.md`, section "Common patterns".

## Migration: anyhow → thiserror

Common path: prototype w/ anyhow → harden into thiserror as API stabilizes.

1. Identify error sources (each `.context(...)` = candidate variant).
2. Define enum w/ `thiserror`.
3. Replace `anyhow::Error` return type w/ your enum.
4. Add `#[from]` for upstream errors.
5. Caller updates: now can match.

Do not migrate `main.rs` itself. anyhow stays there.

## Doc comments on errors

Example: read `code-errors/examples.md`, section "Doc comments on errors".

`# Errors` section = required on pub fns that return Result. Lint `clippy::missing_errors_doc` (pedantic, off by default) catches missing IF repo turns it on.

## Checklist

- [ ] Lib code uses `thiserror`, not `anyhow`, not `Box<dyn Error>`
- [ ] Bin/main uses `anyhow` w/ `.context()` on outside calls
- [ ] `#[error(...)]` lowercase, no period, concrete
- [ ] `#[source]` or `#[from]` for chain
- [ ] No `.unwrap()` outside `#[cfg(test)]`
- [ ] No `Result<T, String>` anywhere
- [ ] `# Errors` doc section on pub fns
- [ ] No `Other(String)` catch-all

IF any fail, THEN fix before push.
