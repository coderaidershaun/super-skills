---
name: code-dependencies
description: >
  Hard rules for adding external libraries: real package, latest stable
  version, only needed features, and docs for an unfamiliar library. Rust file: crates.io,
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

Rust: read `code-dependencies/rust.md`.

Each rule states intent. Apply it in idiom of your language. IF language lacks Rust feature that a rule relies on, THEN obey gap skill of that language: skill for what Rust gives by default and that language does not. IF no gap skill exists for it, THEN apply intent only.

Apply each time a library enters a dependency file. Library = imported complexity. Wrap its errors as variants of your own error type at the edge.

## Iron rule

Four checks for each add. No skip:

1. **Real package.** Name exists on registry, has source repo + real use.
2. **Latest stable.** Query registry. Newest stable version that toolchain of project supports.
3. **Minimal features.** Opt in only to optional parts that code uses.
4. **Familiar?** IF yes, THEN add. ELSE read docs first. Confirm API shape.

## Step 1 — real package

CAUTION: Do not add a package name that you did not see on the registry. A name that a model invents can be registered by an attacker with harmful code.

- [ ] Registry page exists. Name matches exactly. No look-alike spelling.
- [ ] Source repo linked. Recent release or stable mature project. Downloads not near zero.
- [ ] IF any check fails, THEN ask user before you add it.

## Step 2 — find latest stable

- **Use max stable version.** Skip yanked or deprecated. Skip pre-release (`-alpha`, `-rc`, `-beta`) unless user asks for it.
- **Match minimum supported toolchain version.** Read toolchain file of project first. IF library needs newer toolchain than project, THEN pick older release or ask user to bump toolchain.
- **Version range in registry syntax that allows compatible updates only.** Cargo + npm: caret `^1.4`. Python: `~=1.4` or `>=1.4,<2`. Go: `go.mod` minimum version. Never `*`, `latest`, or no bound.
- **Commit lock file** that package manager writes.
- **IF registry cannot be reached, THEN** stop and tell user. Do not guess a version.

## Step 3 — features

Default features = bloat trap.

- **Optional parts opt-in.** IF package manager turns on default features (Cargo), THEN turn them off unless code uses every default. Python extras: add only extras that code uses.
- **List features explicitly.** Reader sees exactly what library adds.
- **One async runtime per project.** Runtime feature of library matches it.

## Step 4 — unfamiliar library: make sure of API

**Familiar bar:** used library at this major version in same project, or library that every project of the language uses.

IF unfamiliar, THEN do these steps before you write code:

1. **Read docs** of that version.
2. **Read module root + examples.** Confirm public API shape.
3. **IF major version jump (1.x → 2.x), THEN read CHANGELOG.** API often shifts silently.
4. **Run smallest example** in throwaway project outside repo. Confirm it builds + runs as expected.

IF still unsure, THEN ask user. Do not guess.

## Upgrade

- [ ] Read changelog of each major version that you cross.
- [ ] Upgrade one library per change. Build + tests green before next.

## Workspace

IF multi-package repo, THEN pin each library one time in workspace root. One version. One feature set. No drift between members.

## Forbidden — fix on sight

- **Unbounded version.** Pin compatible range.
- **Yanked or deprecated version.** Bump.
- **Pre-release version** that user did not ask for. Try it in throwaway project outside repo.
- **Default features when subset suffices.** Trim.
- **Git dep w/o pinned revision.** Floating git = surprise breakage. Pin commit SHA or use registry.
- **Unused library.** Remove it.
- **New library for one function that standard library already has.** Use standard library.
- **Library type in your public API** when library is not part of your contract. Its major bump becomes yours. Convert to own type at edge.
- **Test-only or build-only library** in normal dependencies. Use dev dependencies.

## Ordering

Dependency list items: alphabetical order.

## Checklist before commit

- [ ] Package seen on registry. Name exact
- [ ] Version = latest stable (or justified pin). Not yanked
- [ ] Compatible w/ toolchain version of project
- [ ] Optional features = only what code uses
- [ ] Lock file committed
- [ ] One pinned version in workspace root in multi-package repos
- [ ] Dev-only libraries in dev dependencies
- [ ] Docs read (unfamiliar library)
- [ ] Build + tests green after add
- [ ] No git dep without pinned revision

IF any fail, THEN fix before push.
