# Code Ergonomics: Rust

Rust form of rules of `code-ergonomics/SKILL.md`, under same heading. This file = Rust-specific applications. Error rules: see error-writing skill.

IF you want bad + good code for a section, THEN read `code-ergonomics/examples.md`. It has same headings.

## Names

- **snake_case fns/vars. PascalCase types. SCREAMING_SNAKE consts.** Non-negotiable.

## Types — newtype the domain

- **Newtype = ~free.** IF perf paranoid, THEN `#[repr(transparent)]`.
- **`NonZeroU32`, `NonEmpty<T>`** when invariant exist. Push to type, drop runtime check.

## String types — pick right one

| Want | Type |
|------|------|
| Borrow, read-only | `&str` |
| Owned, mutable | `String` |
| Read-only, sometimes owned | `Cow<'_, str>` |
| Owned, immutable, cheap clone | `Arc<str>` or `Box<str>` |

- **Public fn args: `&str` not `&String`.** Caller pass either.
- **IF you create it, THEN return `String`.** Do not fight lifetimes for fun.
- **`Box<str>` over `String` for stored-once data.** Skip capacity field.

## Errors + panics

**Lib: `thiserror`. Bin: `anyhow`.** Panic on bug, `Result` on bad input.
All error + panic rules (`?`, `.unwrap()`, panic-vs-Result table): read `code-error-writing/rust.md`.

## Function signatures

- **Take `&[T]` not `&Vec<T>`. Take `&str` not `&String`. Take `&Path` not `&PathBuf`.** Caller flexibility.
- **Return owned (`Vec`, `String`) when you allocate.** No lifetime games.
- **`impl Trait` in return for hide-the-iterator.** `-> impl Iterator<Item = User>`.
- **Generic in arg, concrete in return.** `fn read(r: impl Read) -> Vec<u8>`.

## Methods on types (locality)

```rust
// bad — caller hunt
mod user_utils {
    pub fn activate(u: &mut User) { u.active = true; }
}
user_utils::activate(&mut user);

// good — discoverable via .
impl User {
    pub fn activate(&mut self) { self.active = true; }
}
user.activate();  // IDE autocomplete win
```

## Iterators

- **`collect::<Vec<_>>()` only when need `Vec`.** Often `for_each` or pass iter onward.
- **Avoid `.iter().map().collect().iter().filter()...`** Allocate once.
- **`.unwrap()` in iter chain = sin.** Use `try_fold` / `collect::<Result<_,_>>()`.

## Option / Result combinators

- **`?` first.** Combinators second. Match last resort.
- **`.unwrap_or_default()`, `.unwrap_or_else(|| ...)`, `.ok_or(err)`** > match.
- **`if let Some(x) = ...` for one branch.** `match` for two+ variants.

## Lifetimes — minimize

- **Owned > borrowed in struct fields.** Lifetime in struct = viral pain.
- **Elision works 90%.** Do not annotate when compiler infer.
- **`'static` bound only when necessary.** Spreads.
- **`Cow` when sometimes-borrowed-sometimes-owned.**

## Traits

- **Small trait. Single purpose.** `Read`, `Write`, `Display`.
- **IF heterogeneous collection, THEN `dyn Trait`.** IF known at compile, THEN `impl Trait`.
- **`From`/`Into` for conversion.** IF can fail, THEN `TryFrom`/`TryInto`. Free `?` integration.

## Derive everything safe

`#[derive(Debug, Clone, PartialEq, Eq, Hash)]` on data types. Default. No reason not.

IF all fields default-able, THEN `#[derive(Default)]`. ELSE manual `impl Default`.

## Module organization

**`pub(crate)` > `pub` when only internal.** Shrink API surface.
Unit tests inline in `#[cfg(test)] mod tests`: read `code-tests-unit-testing/SKILL.md`.

## Async traps

- **`async fn` in trait: stable since 1.75.** Use it. No `#[async_trait]` macro any more (mostly).
- **`Send` bound by default.** Drop only IF proven need.
- **`tokio::spawn` capture = `'static`.** Clone `Arc` not borrow.
- **`.await` hold `MutexGuard` = deadlock risk.** Drop guard before await.

## Comments

Per `code-commenting`: default no comment. Rust-specific:

- **No `// returns user` on `fn -> User`.** Type say it.
- **`///` doc comment on public API of library crate.** IF crate sets `missing_docs`, THEN lint requires it. Write what name + type cannot say: WHY, example, panics, errors. Doc that restates name = delete (`code-commenting`).
- **`//` inline comment only when WHY non-obvious.** Lifetime quirk, perf hack, vendor bug.

## Checklist before commit

- [ ] Public fn take `&str`/`&[T]`/`&Path` not owned-borrow
- [ ] No lifetime annotation in struct unless necessary
- [ ] `///` docs on public API of library crate. None that restate name or type

IF any fail, THEN fix before push.
