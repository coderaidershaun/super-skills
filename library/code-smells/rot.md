# Lens 4 — Rot

Method + severity: `code-smells/SKILL.md`. Rust form: read `code-smells/rust.md`, section Lens 4.

Rot = code that was right when written and is wrong now. Nobody edited it. World around it moved: callers, deps, compiler, plans.

- [ ] Old ≠ rotten. Stable code untouched for years = fine. Never report age alone.
- [ ] Rot = MISMATCH. Code disagrees with what it describes, depends on, or promises.
- [ ] Every rot finding names its GUARD in fix direction. Guard = mechanical check that stops same rot again.
- [ ] IF no guard is possible, THEN write `guard: none, review only`.

| Signal | Detect | Confirm by | Guard |
|---|---|---|---|
| stale comment | comment names fn/type/field → `grep -rn '<name>'` finds no item | read comment against code below it. Says X, code does Y? | edit comment in same commit as code (`code-commenting`). Doc links that doc tool checks |
| stale file comment | IF a tool on PATH lists each code file with first sentence of its opening comment, THEN run it | sentence still says what file does? No sentence = missing comment | read tree in review of each change |
| lying SMELL flag | `grep -rn 'SMELL'` | problem it names still in code? Valid flag = known debt, NOT finding | remove flag in same commit as fix |
| aged TODO | `grep -rnE '\b(TODO\|FIXME\|XXX\|HACK)\b'` + `git blame -L <n>,<n> --date=short` | still true? still wanted? No reason = nobody knows when it is done | do it, delete it, or make it a SMELL flag with reason |
| provisional code that stayed | `grep -rniE 'temporary\|for now\|workaround\|remove (after\|once\|when)'` | exit condition already happened? Upstream bug fixed in current dep version? | comment names exit condition that a reader can test |
| commented-out code | comment lines that start with a keyword of the language | real code, not prose example | delete. Git keeps history |
| stub that shipped | not-implemented stub outside tests | reachable from prod path? | lint that denies stubs |
| suppression outlived cause | lint suppressions | remove suppression, build. No warning = dead weight. Warning = read what it hid | suppression with reason that warns when its lint no longer fires. Lint that bans bare suppression |
| deprecated API | build warnings with `deprecated`, suppressions of `deprecated` | replacement exists? removal in next major? | deprecated warnings = errors in hook |
| test that does not run | skip marks on tests | reason still holds? skipped test still passes when run? | skip mark with reason. Skipped test with no reason = finding |
| half migration | names with `_old`/`_new`/`legacy`/`v2`, two impls of one job | both paths still have callers? | finish or revert. Two live paths = two places for every fix |
| unused or stale dep | unused-dep, duplicate-version and outdated-dep reports of package manager, IF installed | dep still used? major versions behind? | remove or bump dep (`code-external-libraries`) |
| stale doc example or path | commands, flags, paths in README + doc comments | doc examples run and pass? command in `--help`? each path → `test -e` | doc tests run in hook. Prefer doc test to prose example |

Rot severity:

- [ ] BLOCK: comment or doc states wrong invariant, unit, order, or safety rule. Reader trusts it → bug. Reachable stub. Ignored test of invariant that now fails.
- [ ] REFACTOR: half migration, provisional code past its exit, suppression that hides real warning, deprecated API, stale file comment.
- [ ] NIT: commented-out code, aged TODO, suppression that hides nothing, unused dep.
