---
name: agent-orchestration-kit
description: >
  How to orchestrate agent work from evidence: pick pattern, venue, model, and
  effort for each job, do it yourself or delegate, and write each brief.
  Freehand is default.
when_to_use: >
  Use when you plan agent work, start sub-agent, write brief for other agent,
  or user says "orchestrate", "freehand", "fan out", "challenger", "which
  model".
metadata:
  kind: method
  category: agent-instructions
  claims:
    touches: [sub-agent, trade-offs]
    artefact: [brief]
  placement: full
  intents:
    - choose an orchestration pattern for a task
    - decide to delegate or do the work yourself
    - pick venue model and effort for a sub-agent
    - write a brief for another agent
    - choose brief text for a model tier
  files:
    - { path: patterns.md, role: topic, when: "you change from freehand, or weigh two patterns" }
    - { path: routing.md, role: topic, when: "you pick venue, model, and effort for a job" }
    - { path: sources.md, role: topic, when: "you need the evidence or a citation" }
    - { path: brief.md, role: topic, when: "you write brief for agent that you start" }
    - { path: fable.md, role: topic, when: "you start Fable 5.2 agent" }
    - { path: opus.md, role: topic, when: "you start Opus 5.5 agent" }
    - { path: sonnet.md, role: topic, when: "you start Sonnet 5.5 agent" }
    - { path: haiku.md, role: topic, when: "you start Haiku 5.5 agent" }
  open_when:
    - { skill: agent-prompt-validation, when: "task has no written evidence of done" }
    - { skill: review-adversarial, when: "pattern adds challenger" }
---

# Agent Orchestration

Use fewest agents and least prescribed method that do the job. Evidence:

- One agent matches or beats many agents at equal compute [17, 18]. Many agents gain on work that divides into parallel parts [5, 15, 16].
- Strong models do better with less prescribed method [1, 11, 12, 13, 46, 47]. Lower tiers gain from structure [1, 13].
- [1] changed whole harness: system prompt, tools, timeouts, memory. Inside Claude Code, Codex, or Antigravity, vendor harness stays. You control pattern, model, effort, and brief.

Numbers in brackets = `agent-orchestration-kit/sources.md`. "Owner rule" = rule with no study behind it.

Default: **freehand**. Change it only for a reason in `## Reasons to change from freehand`.

## Words

| Term | Meaning |
| --- | --- |
| Orchestrator | Agent that got task. It does jobs, or starts agents. |
| Job | Part of task that one agent can do. |
| Venue | Agent CLI that runs model: Claude Code, Codex, Antigravity, Cursor, Copilot. |
| Vendor harness | System prompt, tools, and rules of venue. You do not change it. |
| Brief harness | Method that you add to brief: steps, tool rules, checklists, fixed rounds, fixed timeouts. |
| Freehand | Pattern: one agent, no brief harness. Brief = outcome, reason, done evidence, limits, named stops. Agent picks method. |
| Tier | `frontier` = Fable 5.2, Opus 5.5. `mid` = Sonnet 5.5. `small` = Haiku 5.5. Other vendors: `agent-orchestration-kit/routing.md`. |
| Effort | Effort level of run: `low` … `max`. |
| Done evidence | Commands, outputs, files, or tests that prove job is done (`agent-prompt-validation`). Not brief harness. |
| Limit | Boundary that environment enforces: permission, sandbox, spend cap, merge gate. Not brief harness. |
| Meter | Fact that venue shows agent while it works: time, spend, context size. |

## Procedure

1. Write done evidence. IF task has none, THEN write it first (`agent-prompt-validation`). Concrete cases count most at low effort [51].
2. Read `## Task shape`.
3. Start at freehand, frontier tier.
4. FOR EACH reason in `## Reasons to change from freehand` that task has: apply its change. No reason = no change.
5. IF more than 2 changes apply, THEN tell caller expected cost before start.
6. FOR EACH job: pick venue, model, effort (`agent-orchestration-kit/routing.md`).
7. FOR EACH job: apply `## Do or delegate`.
8. Write each brief: read `agent-orchestration-kit/brief.md`. Apply `## Brief by tier`.
9. Judge each result against done evidence. Read diff, not only summary.

## Task shape

Answer each from facts of task:

- [ ] Decomposable: parts finish without output of other parts? [15, 16]
- [ ] Sequential: each step needs state of step before? Yes = one agent [16].
- [ ] Checkable: can a program judge result (tests, oracle)? [34, 35]
- [ ] Irreversible: can a mistake do damage that revert does not undo?
- [ ] Hard to judge: can author miss its own error (design, security, subtle logic)? [28, 30]
- [ ] Size: does work fit one context with room? Long context loses quality [27].
- [ ] Volume: many small, alike jobs?

## Reasons to change from freehand

| Reason in task | Change | Evidence |
| --- | --- | --- |
| Many small, alike, checkable jobs | `small` or `mid` tier + brief harness + check in code | [1, 13, 38, 39] |
| Large read, raw text not needed after | One `small` or `mid` reader. It returns summary + paths. | [5, 27] |
| Decomposable breadth, few shared dependencies | Fan-out / fan-in. Lead = frontier. | [5, 15, 16] |
| Hard to judge, normal stakes | Critic: one review by strong model in fresh context | [21, 22] |
| Hard to judge AND irreversible or costly | Challenger (`review-adversarial`) | [22, 28, 30] |
| Irreversible action | Brief says "ask before X". Gate in environment. Person approves. | [40] |
| Checkable AND one agent with tests failed 2 times | Best-of-N: 2-3 frontier agents, spend cap, tests pick winner | [34, 35] |
| Change needs inspection AND proof of behavior | Builder-reviewer-verifier | [8, 16, 20] |
| Cheap fixed stages, program checks each stage | Pipeline | [19] |
| Work does not fit one context | Divide at natural boundary, OR state file + git | [6, 27] |
| Long cheap work with few hard points | Executor-advisor | [36, 37] |
| Several large features, each needs own plan | Hierarchy: one lead per feature | [16, 23] |

Do not add: debate [32, 33], chain of agents for sequential work [7, 16], cheap implementers for hard code [29]. Full patterns: `agent-orchestration-kit/patterns.md`.

## Do or delegate

Owner rule: no study tests it.

- [ ] Do job yourself IF it needs your tier or higher, AND it is short, AND you must read its output anyway.
- [ ] Delegate IF cheaper tier fits job.
- [ ] Delegate IF job fills your context with text you do not need after: search, logs, large reads.
- [ ] Delegate IF job runs in parallel with other jobs.
- [ ] Keep room in your context for fan-in and judgment [27].
- [ ] Do not delegate only to get one more effort step. Each handoff loses context [7].
- [ ] IF you do not know your effort, THEN use default of vendor (`agent-orchestration-kit/routing.md`).

## Brief by tier

| Tier | Brief gets | Brief does not get |
| --- | --- | --- |
| `frontier` | Outcome, reason, done evidence, limits, named stops | Steps, method, tool rules, fixed timeouts, "delegate", think-words, token budget [40, 46, 47] |
| `mid` | Above + exact scope: files it owns, files it does not touch. "Give ideas and stop" IF you want ideas only [42]. | Steps, IF model can choose method |
| `small` | Above + one job, output form, ordered steps where order matters, check to run [43] | Design decisions. Judgment where error is hard to see. |

- [ ] Each Claude agent: add brief text that its model file gives for its effort and for a run with no person (`agent-orchestration-kit/brief.md`) [40, 41, 42, 43].
- [ ] Codex or Antigravity: add venue lines (`agent-orchestration-kit/routing.md`, `## Venues`).
- [ ] Check in code beats rule in words: script, test, schema [14].
- [ ] Meters: IF venue shows them, keep them on [1].
- [ ] IF agent fails job, THEN first give it a check or concrete case [47, 51]. IF it fails again, THEN raise tier IF job needs more judgment, ELSE raise effort. IF it fails after that, THEN stop. Report job + each failure to caller. Owner rule.
- [ ] Do not add brief harness to frontier agent after one bad run. Change task, scope, or done evidence. Owner rule.

## Rules

- [ ] One coherent job per agent. Fewer, larger jobs for code [5].
- [ ] Parallel only IF interfaces are explicit, inputs are independent, AND no two agents write same file. Each writer gets own worktree. Owner rule.
- [ ] Agent that starts parallel agents combines their results and runs tests. Owner rule.
- [ ] Pass file paths between agents [5]. Paste text only IF it is short. Give full trace IF next agent must act on decisions of last agent [7].
- [ ] Reviewer made no part of work it judges. Do not use weak model of other vendor as reviewer [22].
- [ ] Review only stable result. Combine findings before fixes. Owner rule.
- [ ] Each added agent or layer must have concrete job. IF none, THEN remove it [8, 18].
- [ ] Simple fact = 1 agent, 3-10 tool calls [5].
- [ ] Agent costs about 4 times tokens of chat. Multi-agent run costs about 15 times [5].
- [ ] Do not poll with fixed short timeout. Agent sets its own wait [1].

## Report

- [ ] Pattern + reason for each change from freehand.
- [ ] Venue, model, effort of each agent + reason.
- [ ] Done evidence: PASS or FAIL for each item.
- [ ] Spend + time of each agent.
