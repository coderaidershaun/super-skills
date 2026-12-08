# Lens 2 — Smell catalog

Method + severity: `audit-smells-kit/SKILL.md`. Rust form + clippy sweep: read `audit-smells-kit/rust.md`, section Lens 2.

| Smell | Form | Detect |
|---|---|---|
| Long fn | >50 production lines, does N jobs | line count of each fn. Confirm it is N jobs, not 1 long match or switch |
| Long param list | >3 args, or 2+ same-typed | signature read. Fix = struct/builder |
| Bool flags | `f(true, false)` unreadable at call site | Lens 1 sweep. Fix = enum |
| Data clumps | same 3 params travel together across fns | they = struct that does not exist yet |
| Divergent change / shotgun surgery | same enum matched exhaustively in 3+ files | grep match or switch on enum name — change = N edits |
| Speculative generality | interface or trait w/ 1 impl, generic w/ 1 instantiation, public item w/ no external caller | deletion test, in thought. IF only ceremony vanishes, THEN it failed rent |
| Dead code | uncalled item hidden by public visibility | search callers of each public item (grep, language server). No caller outside its module = candidate. Do not edit code to test it |
| Feature envy | method body mostly reads ANOTHER type's fields | count foreign vs own field touches. Method wants to move |
| Message chains | `a.b().c().d()` crossing module seams | 3+ hops = any refactor of middle breaks every caller |
| Middle man | type whose methods all one-line delegate | delete hop |
| Temporary field | nullable field that is set only in one phase | phases = enum states, not nullable fields |
| Comment deodorant | comment explaining WHAT a block does | block = unextracted fn. Extract + name it, drop comment |
| Duplicate code | same block twice w/ cosmetic diffs | second copy already drifted? That drift is the bug |

Linter does part of this sweep mechanically. Run on scoped path. Findings are candidates.
