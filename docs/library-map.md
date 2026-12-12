# Library map

`library/` holds 27 skills in 10 categories. Each skill is an atom, which links to no skill, or a molecule, which links to at most 3 atoms and whose name ends in `-kit`. The name of a skill starts with the prefix of its category. `super-skills list` prints the same skills with their cards, and `head` with `include: ["tree"]` answers them by category.

## Skills

| Category | Prefix | Skill | Layer |
| --- | --- | --- | --- |
| agent-instructions | `agent-` | agent-orchestration-kit | molecule |
| agent-instructions | `agent-` | agent-prompt-validation | atom |
| agent-instructions | `agent-` | agent-skill-language | atom |
| coding-standards | `code-` | code-essentials-kit | molecule |
| coding-standards | `code-` | code-comments | atom |
| coding-standards | `code-` | code-names-and-types | atom |
| coding-standards | `code-` | code-errors | atom |
| coding-standards | `code-` | code-dependencies | atom |
| coding-standards | `code-` | code-failure-policy | atom |
| coding-standards | `code-` | code-file-layout | atom |
| coding-standards | `code-` | code-simplicity | atom |
| coding-standards | `code-` | code-safety-ts | atom |
| design | `design-` | design-sketch-kit | molecule |
| design | `design-` | design-priorities | atom |
| design | `design-` | design-spike | atom |
| design | `design-` | design-grill-me | atom |
| code-health | `audit-` | audit-architecture-kit | molecule |
| code-health | `audit-` | audit-smells-kit | molecule |
| performance | `perf-` | perf-latency | atom |
| testing | `test-` | test-bdd-kit | molecule |
| testing | `test-` | test-tdd | atom |
| testing | `test-` | test-kinds | atom |
| review | `review-` | review-pr | atom |
| review | `review-` | review-adversarial | atom |
| diagrams | `diagram-` | diagram-mermaid | atom |
| version-control | `git-` | git-commit | atom |
| writing | `write-` | write-clearly | atom |

The language text of the library is for Rust and TypeScript. Text kept for one harness or model family is named in the `when` or `not_when` of its file: the Codex CLI text of `review-adversarial` and the Claude-model tier files of `agent-orchestration-kit`.

## Spans kept

`scripts/check-spans.sh` reads this table: a span `<x>/<y>.md` in `library/` that names no library file must have a row here.

| Span | File | Reason |
| --- | --- | --- |
| tests/integration/README.md | test-kinds | Path of the runbook file in the repo under test, not a library file. |
| docs/tests.md | write-clearly | Example sentence ("The full test list is in `docs/tests.md`."), a file of the reader's repo, not a file of the library. |
| ${TMPDIR:-/tmp}/validation-<task-slug>-<yyyymmdd-hhmm>.md | agent-prompt-validation/SKILL.md | Path of the temporary validation file, outside every library and repo. |
