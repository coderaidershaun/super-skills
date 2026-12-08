# 1. Explore

Words, rules + stop conditions: `audit-architecture-kit/SKILL.md`.

Facts first. No advice in this step.

## 1.1 Read

- [ ] Priority block: obey READ + USE in `design-priorities`. IF block does not exist, THEN continue. Stop conditions in `audit-architecture-kit/SKILL.md` say when to stop.
- [ ] Document that invocation names: spec, plan, goal. List what next work imports from this code.
- [ ] `CODEBASE.md`, IF it exists. ELSE IF a tool on PATH lists each code file with first sentence of its opening comment, THEN run it.
- [ ] Entry files: Rust `lib.rs`, `main.rs`, `Cargo.toml`. Other language: its entry file + manifest (`go.mod`, `pyproject.toml`, `package.json`).

## 1.2 Baseline

- [ ] Record `git rev-parse HEAD` + `git status --short`.
- [ ] Run build, lint, format check, doc build, tests: each check that repo has. Record each result. Rust form: read `audit-architecture-kit/rust.md`.
- [ ] IF build is red, THEN stop. Report. Change nothing.
- [ ] Never run ignored tests or tests that spend money.

## 1.3 Map

Run AUDIT block of `code-file-layout` (`code-file-layout/audit.md`). It gives: file sizes, children of each folder, module graph, forbidden names, public items that no caller reaches.

Then list each item declaration for each file. Rust command: read `audit-architecture-kit/rust.md`.

## 1.4 Explore agent

Dispatch one explore agent: sub-agent that reads code and edits nothing. Ask for facts with file:line, in tables. Do not ask for advice. Do not give your hypothesis.

Questions to ask:

1. Which public items does code outside the library use, and through which paths? Which public items have no outside user?
2. Which items does a module other than the definer use? Give definer and users. List each cycle.
3. Which types are saved to disk or sent out, and where do they live?
4. Which files hold two topics? Give line ranges for each topic.
5. What is dead: template code, items with no caller, items that only their own test uses?
6. What hidden behavior exists? See the table in `code-file-layout`, section MOVE (`code-file-layout/move.md`).
7. Which tests reach private items (Rust inline tests, same-package tests), and which items does each one use?
8. Which state lives longer than one call? Give holder + each module that writes it.
9. Where does code wait, lock, spawn, or cross thread, process, or network?
10. Which files did the commit that added the last unit of growth change? (Skip when growth = "none".)

IF you cannot dispatch a subagent, THEN answer the questions yourself. Facts only.

## 1.5 Shape

Facts only. Use answers 8-10 of 1.4.

- [ ] Pattern: name arrangement that code uses now, one line (term in Words, `audit-architecture-kit/SKILL.md`). ELSE "none".
- [ ] Growth: copy from priority line or 1.1. ELSE "none".
- [ ] Growth test: count modules that need an edit for one more unit of growth. 1 = pass.
- [ ] Main path: list its modules.

## 1.6 Friction signals

Mark each signal that is true. Give file:line for each.

- [ ] To understand one concept, reader opens many small modules.
- [ ] Tree does not tell jobs of package. Folder rule is broken.
- [ ] Module is shallow. Apply deletion test, in thought.
- [ ] Cycle between modules. Type lives in module that does not own it.
- [ ] One file holds two topics: types + calls, rule + I/O.
- [ ] Shared data module imports job module.
- [ ] Knowledge is in N places: same constant, same list, same rule.
- [ ] Pure functions exist for tests, but bug hides in how caller joins them. No locality.
- [ ] Test goes past interface, or code is hard to test through interface.
- [ ] Interface is wider than caller needs: public module that only tests use.
- [ ] Next work (from 1.1) must import item that is private, split, or has wrong home.
- [ ] File > 400 lines.
- [ ] No pattern name fits, or module goes against pattern of the rest.
- [ ] Growth test fails.
- [ ] State has writers in 2+ modules that are not children of one folder.
- [ ] Bandage, and no warning comment tells why.
- [ ] Wait, lock, or crossing that interface + name do not tell.
