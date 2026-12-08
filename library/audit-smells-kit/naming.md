# Lens 1 — Naming

Method + severity: `audit-smells-kit/SKILL.md`. Rust form: read `audit-smells-kit/rust.md`, section Lens 1.

| Check | Candidate sweep | Confirm by |
|---|---|---|
| bool not a predicate | bool fields + params, minus `is_\|has_\|can_\|should_` | field/param read as yes/no question? |
| abbreviations | abbreviation sweep below | `cfg`/`ctx`/loop `i` idiomatic — NOT findings |
| noise words | type/fn names containing `data\|info\|manager\|helper\|util\|item\|thing` | does name say what it IS? |
| stuttering | item name repeats its module name — grep module name inside its own files | path already carries context |
| unit-less quantity | `timeout\|delay\|size\|interval\|duration` params w/o unit suffix | unit belongs in name: `_ms`, `_us`, `_bytes` |
| synonym drift | same concept named `order`/`record`/`entry` across fns | one concept one name, greppability |
| primitive obsession | public fns taking 2+ bare integers or strings | swap-safe? `transfer(from, to)` with two bare ids compiles in wrong order — own type for each |

Abbreviation sweep. Inside `grep -E`, alternation is `|`, not `\|`:

```bash
grep -rnE '\b(mgr|cnt|idx2?|tmp|val|buf|proc|calc|usr|obj)\b' <path>
```
