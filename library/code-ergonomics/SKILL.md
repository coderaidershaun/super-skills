---
name: code-ergonomics
description: >
  Hard rules for ergonomic code: naming, types, traits, and fn signatures.
  Rust file: string types, iterators, lifetimes, panics.
when_to_use: >
  Use when you write or review code, design public APIs, name types and fns,
  choose String vs &str, Result vs panic, generic vs dyn, or builder vs struct
  literal, or the user asks "is this idiomatic Rust", "ergonomic API", "make
  this nicer".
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
  open_when:
    - { skill: code-error-writing, when: "you write error handling" }
    - { skill: code-folder-management, when: "you place a module" }
    - { skill: code-tests-unit-testing, when: "you write inline unit tests" }
---

# Code Ergonomics — Hard Rules

Rust: read `code-ergonomics/rust.md` and `code-ergonomics/examples.md`.

Each rule states intent. Apply it in idiom of your language. IF language lacks Rust feature that a rule relies on, THEN obey gap skill of that language: skill for what Rust gives by default and that language does not.

These rules HARD. No compromise. Apply every code file.

Sister skills:
- `code-philosophy` — why (complexity-averse, habitability)
- `code-commenting` — no comments unless WHY non-obvious
- `code-error-writing` — error rules (read for all error work)

Default: **caller's life > author's cleverness**. Public API = your gift to future self.

## Names

- **Case convention of language for fns/vars, types, consts.** Non-negotiable.
- **No abbreviations.** `usr_cnt` -> `user_count`. `cfg` OK (idiomatic). `ctx` OK. `mgr` no.
- **Boolean = predicate.** `is_active`, `has_token`, `can_retry`. Never `active`, `flag`, `valid`.
- **Type name carry meaning.** `UserId` not `Id`. `OrderTotal` not `Amount`.
- **Verb on fn. Noun on type.** `parse_url` + `Url`. Not `url_parser` + `parse`.

## Types — newtype the domain

Primitive obsession = bug factory. Wrap domain primitives.

- **Type that holds invariant** when invariant exist. Push to type, drop runtime check.
- **No `bool` flags in public fn.** Two bools = 4 states = caller confusion. Use enum.

## Errors + panics

Crash on bug, returned error on bad input.
All error + crash rules: read `code-error-writing/SKILL.md`.

## Function signatures

- **Take most general input type.** Caller flexibility.
- **Generic in arg, concrete in return.**
- **More than 3 args -> struct.** IF many optional, THEN builder.

## Methods on types (locality)

Per philosophy: behavior on thing. Not free fn somewhere.

## Iterators

- **Chain readable. Break clever.** 3-step chain OK. 8-step = extract or for-loop.

## Traits

- **Small trait. Single purpose.** Not `EverythingDoer`.
- **Default methods OK.** Reduce impl burden.

## Module organization

**Smallest visibility that works.** Shrink API surface.
All module, file, and visibility rules: read `code-folder-management/SKILL.md`.

## Comments

Per `code-commenting`: default no comment.

## Checklist before commit

- [ ] No `bool` flag in public fn (use enum)
- [ ] Public fn take most general input type
- [ ] Newtype around domain primitives
- [ ] Methods on types, not free fns in `_utils` modules
- [ ] More than 3 args -> struct or builder
- [ ] Error rules → `code-error-writing` checklist
- [ ] Comment rules → `code-commenting` ergonomics check

IF any fail, THEN fix before push.
