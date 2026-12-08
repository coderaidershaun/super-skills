---
name: code-names-and-types
description: >
  Hard rules for ergonomic code: names, domain types, traits or interfaces,
  and function signatures. Rust file: string types, iterators, lifetimes,
  derives.
when_to_use: >
  Use when you design a public API, name types and functions, choose a
  signature, String vs &str, generic vs dyn, or builder vs struct literal, or
  the user asks "is this idiomatic Rust", "ergonomic API", "make this nicer".
metadata:
  kind: rule
  category: coding-standards
  placement: full
  intents:
    - name a function or a type
    - choose a function signature
    - design a public API
  files:
    - { path: examples.md, role: language, language: rust, when: "you want bad and good code for a section" }
    - { path: rust.md, role: language, language: rust }
---

# Code Ergonomics — Hard Rules

Rust: read `code-names-and-types/rust.md` and `code-names-and-types/examples.md`.

Each rule states intent. Apply it in idiom of your language. IF language lacks Rust feature that a rule relies on, THEN obey gap skill of that language: skill for what Rust gives by default and that language does not. IF no gap skill exists for it, THEN apply intent only.

Default: **caller's life > author's cleverness**.

## Names

- **Case convention of language** for functions, variables, types, constants.
- **No abbreviations.** `usr_cnt` -> `user_count`. Idiomatic short forms OK: `cfg`, `ctx`. `mgr` no.
- **Boolean = predicate.** `is_active`, `has_token`, `can_retry`. Never `active`, `flag`, `valid`.
- **Type name carries meaning.** `UserId` not `Id`. `OrderTotal` not `Amount`.
- **Verb on function. Noun on type.** `parse_url` + `Url`. Not `url_parser` + `parse`.

## Types — own type for each domain primitive

Two raw `u64` ids swap with no error. Own types make the swap a compile or type-check error.

- **Invariant in type.** Check invariant one time, when value is made (constructor, parse function). Then code trusts type. No repeat check at each use.
- **No positional `bool` flag in public function.** Two bools = 4 states = caller confusion. Use enum, or named option where language has it.

## Function signatures

- **Take most general input type.** Slice, interface, iterable. Caller flexibility.
- **Generic or interface in argument, concrete type in return.**
- **More than 3 arguments -> one options type.** IF many are optional, THEN builder or options with defaults.

## Methods on types (locality)

Behavior on thing. Not free function in `utils` module.

## Iterators

- **Chain readable. Break clever.** 3-step chain OK. 8-step = extract, or loop.

## Traits and interfaces

- **Small, single purpose.** Not `EverythingDoer`.
- **Default methods OK** where language has them. Reduce implementation burden.

## Module organization

**Smallest visibility that works.** Shrink API surface.

## Checklist before commit

- [ ] No positional `bool` flag in public function
- [ ] Public function takes most general input type
- [ ] Own type around each domain primitive. Invariant checked when value is made
- [ ] Methods on types, not free functions in `utils` modules
- [ ] More than 3 arguments -> options type or builder

IF any fail, THEN fix before push.
