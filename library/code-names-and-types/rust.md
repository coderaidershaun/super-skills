# Code Ergonomics: Rust

Rust form of rules of `code-names-and-types/SKILL.md`, under same heading. This file = Rust-specific applications.

IF you want bad + good code for a section, THEN read `code-names-and-types/examples.md`. It has same headings.

## Names

- **snake_case fns/vars. PascalCase types. SCREAMING_SNAKE consts.** Non-negotiable.

## Types — own type for each domain primitive

- **Newtype `struct UserId(u64)` costs nothing at run time.** `#[repr(transparent)]` only for FFI or `transmute` layout. Not for speed.
- **Std types that hold invariant:** `NonZeroU32` and kin. Constructor (`new`, `TryFrom`) checks one time.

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

## Derives

- **`Debug` on every type.**
- **`Clone`, `PartialEq`, `Eq`, `Hash`** on value types when every field supports them. `f32`/`f64` field: no `Eq`, no `Hash`. Type that owns a resource (file, connection): no `Clone`.
- **Public type of library:** each derive = promise to callers. Removal later = breaking change.
- **`Default`** only when a default value has meaning. All fields default-able: `#[derive(Default)]`. ELSE manual `impl Default`.

## Module organization

**`pub(crate)` > `pub` when only internal.** Shrink API surface.
Unit tests inline in `#[cfg(test)] mod tests`.

## Async traps

- **`async fn` in trait: stable since Rust 1.75.** Use it for private traits and static dispatch.
- **IF trait needs `dyn Trait`, or public trait needs `Send` futures, THEN** write `fn f(&self) -> impl Future<Output = T> + Send` or keep `#[async_trait]`. Plain `async fn` in trait is not `dyn`-compatible and cannot promise `Send`.
- **`tokio::spawn` capture = `'static`.** Clone `Arc` not borrow.
- **`.await` hold `MutexGuard` = deadlock risk.** Drop guard before await.

## Checklist before commit

- [ ] Public fn take `&str`/`&[T]`/`&Path` not owned-borrow
- [ ] No lifetime annotation in struct unless necessary
- [ ] Derives on public types are ones you promise to keep

IF any fail, THEN fix before push.
