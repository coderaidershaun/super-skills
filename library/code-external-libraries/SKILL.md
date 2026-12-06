---
name: code-external-libraries
description: >
  Hard rules for adding external libraries: latest stable version, only needed
  features, and docs for an unfamiliar library. Rust file: crates.io,
  default-features = false, docs.rs.
when_to_use: >
  Use when you add or upgrade a library or crate, choose features, or pick a
  version, or the user asks "add crate X", "what version", "which features",
  "is this crate idiomatic".
metadata:
  kind: rule
  category: coding-standards
  claims:
    touches: [dependencies]
  placement: full
  scope: { writes_code: [true] }
  not_when: "The task writes no code."
  intents:
    - add a crate
    - upgrade a dependency
    - choose the features of a crate
  files:
    - { path: rust.md, role: language, language: rust }
---

# External Libraries — Hard Rules

Rust: read `code-external-libraries/rust.md`.

Each rule states intent. Apply it in idiom of your language. IF language lacks Rust feature that a rule relies on, THEN obey gap skill of that language: skill for what Rust gives by default and that language does not.

These rules HARD. No compromise. Apply every time library enter dependency file.

Sister skills:
- `code-philosophy` — complexity-averse. Library = imported complexity
- `code-ergonomics` — newtypes around domain primitives
- `code-error-writing` — wrap external errors

## Iron rule

**Pin latest stable. Minimal features. IF library unfamiliar, THEN make sure of syntax.**

Three checks per add. No skip:

1. **Latest stable** — query package registry. Use exact version compatible w/ toolchain.
2. **Minimal features** — default features off. Add only features that code uses.
3. **Familiar?** — IF yes, THEN add. ELSE fetch docs first. Confirm API shape.

## Step 1 — find latest stable

Rules:
- **Use max stable version.** Skip yanked. Skip pre-release (`-alpha`, `-rc`, `-beta`) unless user explicit.
- **Match minimum supported toolchain version.** Read toolchain file of project first. IF library needs newer toolchain than project, THEN pick older release or bump toolchain (ask user).
- **Look for yanked.** Never use yanked version.
- **No `*` or `latest`.** Caret semver only.

## Step 2 — features

Default features = bloat trap. Library authors activate everything for ergonomics.

Rules:
- **Default features off** unless code uses every default.
- **List features explicitly.** Reader see exactly what library adds.
- **One TLS impl per build.** Mix = link conflict.
- **Async runtime feature must match project.** No mix.

## Step 3 — unfamiliar library: make sure of API

**Familiar bar:** used library at this major version w/in same project, or std-tier.

IF unfamiliar, THEN do these steps before you write code:

1. **Fetch docs** of that version.
2. **Read module root + `examples/`.** Confirm public API shape.
3. **Look for breaking changes.** IF major version jump (1.x → 2.x), THEN read CHANGELOG. API often shifts silently.
4. **Run smallest example.** Throwaway project. Confirm it compiles + runs as expected.

IF still unsure, THEN ask user. Do not guess.

## Workspace inheritance

IF multi-package repo, THEN pin in workspace root.

One version. One feature set. No drift between members.

## Forbidden — fix on sight

- **`*` or unbounded version.** Pin caret semver.
- **Yanked version.** Bump.
- **Pre-release version.** Try it in spike (`code-spike`): scratch dir outside repo. Never in source tree.
- **Default features when subset suffices.** Audit + trim.
- **Two TLS backends linked.** Pick one.
- **Git dep w/o pinned revision.** Floating git = surprise breakage. Pin SHA or use registry.
- **Unused library.** Dead deps rot. Remove it.
- **New library for one fn that std already has.** Use std first.
- **Library type in your public API** when library is not part of your contract. Its major bump becomes yours. Convert to own type at edge.

## Ordering
Dependency list items: alphabetical order.

## Checklist before commit

- [ ] Version = latest stable (or justified pin)
- [ ] Not yanked
- [ ] Compatible w/ toolchain version of project
- [ ] Default features off unless every default used
- [ ] Feature list matches actual usage
- [ ] One TLS impl across project
- [ ] One pinned version in workspace root in multi-package repos
- [ ] Dev-only libraries in dev dependencies
- [ ] Docs read (unfamiliar library)
- [ ] Build + tests green after add
- [ ] No git dep without pinned revision

IF any fail, THEN fix before push.
