# MOVE

Words (Move, Hidden behavior, Joint) and tree rules are in `code-file-layout/SKILL.md`. AUDIT block is in `code-file-layout/audit.md`.

Rust: read `code-file-layout/move-code.md`.

CAUTION: Do not type code again during a move. Cut and paste the exact text. A changed attribute or doc comment can change behavior, and the compiler does not report it.

CAUTION: Find hidden behavior before the first move. A move that breaks hidden behavior passes the build and the tests.

Hidden behavior to find:

| Item | Why move can break it |
| --- | --- |
| Include of file by relative path | Path is relative to file that holds include. |
| Path joined to package folder | Path names folder. |
| Doc comment on type that macro or tool reads | Macro reads doc comment as data. |
| Module path attribute, build script, module declared in macro | Path names file. |
| Module path in string | Test filter, log target, name of module or type at run time. |
| Path in docs, hooks, CI config | Text goes stale. |
| Path in package config: `tsconfig.json` paths, `package.json` exports, `pyproject.toml`, test config, embed of file | Config names file or folder. |
| Visibility tied to folder: Go `internal/`, Rust `pub(super)` | New folder changes who can import item. |

Procedure:

1. Record baseline: `git rev-parse HEAD`, `git status --short`, build, lint, format check, doc build, tests. Use each check that the repo has.
   - IF `git status --short` shows changes that are not yours, THEN stop + report. Do not move files on top of work of another person.
   - IF build or tests fail at baseline, THEN stop + report. A move needs a green start.
2. Snapshot each output that must not change. Example: generated schema, prompt file, saved file.
3. Write move map. One row for each file: old path, new path, what changes inside.
4. Write closed list: each edit that is not move. Kinds: visibility, body, deleted, added.
5. Write public path table: path before, path after. Each public item stays public.
6. Order steps so build is green after each step.
7. Each step includes module declaration, import, and test-import edits that it forces.
8. Use `git mv` for each file, so that history stays with the file.
9. `git mv` stages the change. Use `git diff HEAD -M` to see the work. Do not commit unless the user asks.
10. DO build + test UNTIL green, after each step. IF 3 rounds fail, THEN stop + report: last green step, failing step, error.

CAUTION: Do not undo a failed step with `git checkout`, `git restore`, `git reset`, or `git stash`. These commands delete uncommitted work. Undo with `git mv` back, or leave the state and report it.

Proof of no behavior change. All must hold:

- [ ] Snapshots = byte-identical to baseline.
- [ ] Code with comments removed differs only by closed list + module declaration lines + import lines.
- [ ] Each warning comment + `SMELL:` comment is present, word for word.
- [ ] Tests: same names, same bodies. Only import lines differ.
- [ ] Build, lint, format check, doc build, tests = green. Zero new warnings.
- [ ] AUDIT block (`code-file-layout/audit.md`) gives zero defects.

Scope:

- [ ] One run = one kind of change. Move OR redesign. Never both.
- [ ] IF move shows design smell, THEN add `SMELL:` comment + report it. Do not correct it in move run.
- [ ] Parallel agents: one file group for each agent. No formatter until all agents are done.
- [ ] IF `git mv` reports `index.lock`, THEN wait + retry, max 3 rounds. Never delete the lock file.

CAUTION: Do not let a parallel agent run `git stash`, `git checkout`, `git restore`, or `git reset`. These commands delete the work of the other agents.
