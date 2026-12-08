---
name: agent-prompt-validation
description: >
  Turns a prompt into a temporary validation file: what good looks
  like, MUST checks, and NEGOTIABLE checks that only a real blocker waives.
when_to_use: >
  Use when work on a prompt starts or ends, or user says "validation file",
  "define done", "acceptance checks", "what does good look like", "was this
  done right".
metadata:
  kind: method
  category: agent-instructions
  claims:
    activity: [design, review]
    artefact: [plan]
  placement: full
  intents:
    - define what done looks like for a prompt
    - write must and negotiable checks for a task
    - judge if a task was done correctly
  files:
    - { path: examples.md, role: topic, when: "you write your first validation file, or are not sure of its shape" }
---

# Prompt Validation

Read prompt. Understand situation. Write exactly what good looks like. Split checks into MUST and NEGOTIABLE. Later, judge work against file.

## Words

| Term | Meaning |
| --- | --- |
| Prompt | Request of person, exact text. Plus answers person gave to questions. |
| Situation | Facts around prompt: repo, files, tools, users, rules of repo. |
| Good | State of world after task is done correctly. |
| Check | One fact about result that is true or false. Has one proof. |
| Proof | How to see check: command + expected output, file + content, test name, or step a person does. |
| MUST | Check that is not negotiable. Task fails if one MUST fails. |
| NEGOTIABLE | Check that can be waived only for a real blocker. |
| Blocker | Reason that makes check not possible now: tool missing, access missing, outside service down, check conflicts with MUST. Effort, time, or "hard" is not a blocker. |
| Waiver | Record of one skipped NEGOTIABLE check: blocker + what was tried. |
| Validation file | Temporary markdown file of this skill. |

## Procedure: write file (before work)

1. Read prompt 2 times. Copy it into file, unchanged.
2. Read situation: files that prompt names, repo rules (`AGENTS.md`, `README.md`, other instruction files of repo), tests, recent commits. Write max 5 lines of facts.
3. Run tests, build, and lint of repo now. Write in Situation which pass and which fail. No-regression MUST compares with this. IF repo has none, THEN skip.
4. Write "Good looks like": 1-3 sentences. Outcome that person sees, not steps.
5. Write MUST checks (rules below).
6. Write NEGOTIABLE checks (rules below).
7. Write Out of scope: what prompt does not ask for. Agent must not do it.
8. IF prompt has two meanings, THEN write question under Open questions. IF person is available, THEN ask before work. ELSE write assumption + mark it.
9. Write file to temporary path (rules below). Give path to caller.

## MUST rules

- [ ] Each explicit ask of prompt = min 1 MUST. Each named file, command, name, number, or format = MUST.
- [ ] Each constraint of prompt ("do not …", "only …") = MUST.
- [ ] No regression = MUST: tests, build, lint that passed before still pass.
- [ ] Rules of repo that apply to changed files = MUST.
- [ ] IF prompt says "push", "merge", "publish", or "send", THEN result is visible outside = MUST, with proof outside repo.
- [ ] Never add MUST that prompt + situation do not support. IF unsure, THEN it is NEGOTIABLE.

## NEGOTIABLE rules

- [ ] Quality that prompt implies but does not say: docs updated, extra tests, edge cases, clean names.
- [ ] Each NEGOTIABLE has "Waive only if": the blocker that can waive it.
- [ ] Waiver is rare. IF check is possible, THEN do it.

## Check rules

- [ ] One fact per check. Result = PASS or FAIL. No "good enough". One check can cover a set of like items with one proof: "each changed file opens with a comment".
- [ ] Each check has proof. IF no proof is possible, THEN rewrite check UNTIL it has one OR remove it.
- [ ] Proof that a program runs beats proof that a person reads.
- [ ] Proof changes nothing outside temporary files. IF only push, deploy, send, payment, migration, or delete proves check, THEN proof = step that person does.
- [ ] Write check as end state: "`list` prints 31 lines", not "add skills".
- [ ] IDs: `M1`, `M2` … for MUST. `N1`, `N2` … for NEGOTIABLE. Never reuse ID.
- [ ] Max 12 MUST, max 8 NEGOTIABLE. IF more, THEN prompt is too big: divide work, one file per part.

## File

- [ ] Path: path that caller gives. ELSE `${TMPDIR:-/tmp}/validation-<task-slug>-<yyyymmdd-hhmm>.md`.
- [ ] Never write file in repo. Never commit it.
- [ ] Format:

```markdown
# Validation: <task in 5-8 words>

## Prompt
> <prompt, unchanged>

## Situation
- <fact>

## Good looks like
<1-3 sentences>

## MUST (not negotiable)
| ID | Check | Proof |
| --- | --- | --- |

## NEGOTIABLE (waive only for a real blocker)
| ID | Check | Proof | Waive only if |
| --- | --- | --- | --- |

## Out of scope
- <item>

## Open questions and assumptions
- <question or "Assumed: …">

## Verdict
| ID | Result | Evidence |
| --- | --- | --- |
Waivers:
Overall:
```

## Procedure: judge work (after work)

1. Read validation file. Read result: diff, outputs, files.
2. FOR EACH check: do proof. Write PASS or FAIL + evidence (command output, path, line) in Verdict.
3. IF NEGOTIABLE check is waived, THEN write waiver: blocker + what was tried. IF no real blocker, THEN result = FAIL.
4. Overall = PASS only IF all MUST = PASS AND each NEGOTIABLE = PASS or waived.
5. IF one MUST cannot pass, THEN stop. Report MUST + reason to person. Never waive MUST.
6. Give Overall + each FAIL to caller. Do not change checks after work starts. IF proof is wrong but its fact is right, THEN correct proof + write change in Verdict. IF prompt changes, THEN write new file.

Full example: read `agent-prompt-validation/examples.md`.
