---
name: code-essentials-kit
description: >
  One page of the coding rules that every code task obeys, in any language:
  simplicity, names, types, comments and errors. Three full rulebooks are
  its open-when items.
when_to_use: >
  Use when a task writes or changes code, in any language.
metadata:
  kind: rule
  category: coding-standards
  claims:
    facts: { writes_code: true }
    quality: [readability]
  placement: full
  scope: { writes_code: [true] }
  not_when: "The task writes no code."
  intents:
    - obey the coding rules of every task
    - write simple, readable code in any language
    - name things and handle errors well
  files:
    - { path: rust.md, role: language, language: rust }
  open_when:
    - { skill: code-comments, when: "you write a doc comment or flag, and this page is not enough" }
    - { skill: code-names-and-types, when: "you design a public API, names, types or signatures, and this page is not enough" }
    - { skill: code-errors, when: "you design error types or error messages, and this page is not enough" }
---

# Code essentials

Rust: read `code-essentials-kit/rust.md`.

Simplicity rules + three rulebooks in short form. IF this page does not settle a case, THEN read `<rulebook>/SKILL.md` that its heading names.

Each rule states intent. Apply it in idiom of your language. IF your language lacks a Rust feature that a rule relies on, THEN obey gap skill of that language: skill for what Rust gives by default and that language does not. IF no gap skill exists for it, THEN apply intent only.

## Words

| Term | Meaning |
| --- | --- |
| Recoverable error | Error that caller can handle: `Result`, Go `error` value, or exception in Python or TypeScript. |
| Typed error | Error type or kind that caller can match with no text parse: enum, error class, sentinel value. |

## Simplicity

- [ ] Simplest version that meets task. Plain beats clever. IF you can delete instead of add, THEN delete.
- [ ] No abstraction before shape is clear. Repetition costs less than wrong abstraction.
- [ ] Behavior on thing that does it: method on type, not `utils`.
- [ ] Named intermediate values, not long one-line chains.
- [ ] IF task asks for fix, THEN fix only that.
- [ ] Know why code exists before you remove it.
- [ ] Bug found: regression test first, then fix. Prefer integration tests. Never mock own code.
- [ ] Profile before you optimize.

## Names and types: `code-names-and-types`

- [ ] Full words, no abbreviations: `user_count`, not `usr_cnt`. Boolean = predicate: `is_active`. Case convention of your language.
- [ ] Verb names function. Noun names type. Type name carries meaning: `UserId`, not `Id`.
- [ ] Own type for each domain primitive. Check invariant one time, when value is made. Then code trusts type.
- [ ] No positional boolean flag in public function: use enum or named option. More than 3 arguments: use one options type.
- [ ] Take most general input type. Return concrete type. Smallest visibility that works.

## Comments: `code-comments`

- [ ] Default: no comment. First rename, extract, or name constant.
- [ ] Comment only non-obvious WHY: hidden constraint, trap, outside reference. One or two plain sentences.
- [ ] Public API of library: doc comment that says what name + type cannot: errors, panics, units. IF repo lint requires docs, THEN write them.
- [ ] Never: restated code, commented-out code, history, vague TODO, plan or task reference, path of other file, jargon.
- [ ] Change comment with its code. Stale comment is worse than none.
- [ ] Smell that you cannot fix now: flag it, `SMELL:` plus reason.

CAUTION: Never delete a `SMELL:`, warning, hazard or `SAFETY:` comment while its problem stays in code. A deleted flag hides a known problem.

## Errors: `code-errors`

- [ ] Library: one typed error for each concept, so caller can match it. No untyped or text-only error in public API.
- [ ] Application code (program, script, CLI): add context at each layer that knows something new.
- [ ] Message names what code tried and value seen: `failed to read /etc/foo.toml`.
- [ ] Bug = crash (panic, assert). Bad input, missing file, network failure = recoverable error.
- [ ] Outside tests, no unchecked unwrap of a value that can be absent or failed. At boundary, say why it cannot fail.
- [ ] Never swallow error. Return or handle it. Log alone is not handling.
- [ ] No text-only catch-all variant. No match on error text.
