# Routing: venue, model, effort

Sibling file of `agent-orchestration-kit/SKILL.md`. Facts as of 2026-12-08. Numbers = `agent-orchestration-kit/sources.md`. Brief text for each Claude model: `agent-orchestration-kit/brief.md`.

## Rules

- [ ] Pick job first, then model, then venue that runs that model.
- [ ] Venue changes result as much as model. Vendor venue is not always best for its model [9, 10]. Each model below runs in venue of its vendor because no source measured other pairs.
- [ ] Use default effort of vendor. Go up only where you measured gain [41, 44].
- [ ] Claude: effort controls thinking, brief words do not [40, 42, 43]. Exception: Opus at `low` [41].
- [ ] IF model or effort that you want is not in venue, OR you cannot start that venue from yours, THEN pick next model in same tier that you can start. Say so in report.
- [ ] IF no evidence for venue + model pair, THEN say so in report.

## By job

| Job | Brief | Model (venue) | Effort |
| --- | --- | --- | --- |
| Architecture, large migration or refactor, deep research, lead of many agents | Freehand | Fable 5.2 (Claude Code) | `high` [40] |
| Complex code, review, unclear task, default when unsure | Freehand + named stops | Opus 5.5 (Claude Code) | `medium` [41]. `high` for long work: owner rule. |
| Long agentic run on Gemini stack | Freehand | `gemini-4-carbon` (Antigravity) | `medium` [48] |
| Well-specified change in known files, worker of fan-out | Scope + stops | Sonnet 5.5 (Claude Code), OR `gemini-4-hydrogen` (Antigravity) | `medium`. `high` for harder [42]. |
| Simple, high-volume job: classify, extract, short tool task | One job, output form, check | Haiku 5.5 (Claude Code) | `low` + check text [43, 44] |
| Narrow agent job: search, read logs, summary | One job, output form, check | Haiku 5.5 (Claude Code), OR `gpt-6-luna` (Codex) | `medium` [44] |
| Critic or challenger | Freehand | See `## Challenger` | `high`. Owner rule. |
| Find vulnerabilities in source code | Freehand | Opus 5.5 (Claude Code) | `high`. Owner rule. Fable classifiers can decline [40, 41]. |

## Challenger

Same as `review-adversarial`:

1. Codex, IF its model is `frontier` below.
2. ELSE frontier Claude model in fresh context.

IF Codex catalog has no frontier model, THEN review is same-vendor. Tell caller.

## By model

### Claude Code

| Model | Tier | Use for | Effort | Notes |
| --- | --- | --- | --- | --- |
| `claude-fable-5-2` | `frontier`, top | Hardest, longest work | Default `high`. Most of gain is at `high` [40]. | Treats "never" as absolute. Give outcome, not steps. At `xhigh` and up it reviews own work with sub-agents: do not tell it to delegate. Cyber + bio classifiers can decline: use Opus [40, 41]. Costs most. |
| `claude-opus-5-5` | `frontier` | Complex code, knowledge work, review | Default `medium`: matches Opus 5 at `high` [41]. `xhigh`, `max` only where measured. | Starts work fast: on loose task, tell it to read all sources first. Name each stop that you let it make [41]. |
| `claude-sonnet-5-5` | `mid` | Well-specified coding, workers | `medium` for well-specified, `high` for harder [42] | Adds tests, docs, files that nobody asked for: give exact scope. At `low` can report done with no check [42]. Vendor harness beat lean harness: 41.6% against 34.9% [1]. |
| `claude-haiku-5-5` | `small` | One small job | `low` for simple volume, `medium` for agent work [44] | Does what words say. At `low` stops early + skips checks: add check text [43]. Not for design decisions. |

### Codex

Catalog: [50].

| Model | Tier | Use for | Notes |
| --- | --- | --- | --- |
| GPT-6 Astra | `frontier` | Freehand work, challenger | Guidance for lower tiers overconstrains it [46]. Lean harness gain: +2.5 pp [1]. Not in every Codex catalog: look first. |
| GPT-6 Sol | `mid` | Workers | Vendor harness beat lean harness: 34.9% against 29.2% [1]. |
| `gpt-6-luna` | `small` | Focused, repeated work with clear goal [45] | Codex prompt for it says no tests unless asked: brief must ask for check. Default effort: OpenAI says `high`, local catalog says `medium` [45, 52]. State effort. |
| `gpt-5.6-terra`, `gpt-reserve` | `mid` | Legacy. Avoid for new work. | No study. Treat one tier below vendor claim. |
| `gpt-5.6-luna` | `small` | Legacy. Avoid for new work. | No study. |

### Antigravity

| Model | Tier | Use for | Notes |
| --- | --- | --- | --- |
| `gemini-4-carbon` | `frontier` | Strongest reasoning, multi-hour runs [48] | Default `medium`. Lean harness: 57.1% against 49.5% in Gemini CLI [1]. |
| `gemini-4-neon` | `frontier` by vendor claim, not measured | Multi-file refactor, repo-wide debug [48] | No prompt-style evidence beyond family. |
| `gemini-4-hydrogen` | `mid` | Everyday coding, parallel workers [48] | `xhigh` can overthink simple prompts [48]. |
| Orchestrator models | n/a | Plan + execute in one run | Planner hands steps to Hydrogen [49]. Give goal, scope, check. No steps. |

Gemini differs: vendor says to state negative constraints, and "think very hard" can help [52]. Do not apply Claude rules about think-words to Gemini.

### Cursor, Copilot

No evidence for model + venue pairs. Use model rows above. Report pair as not measured.

## Venues

Codex and Antigravity run headless. Their built-in prompts can stop the run to ask a question [1, 52].

- [ ] Each brief for Codex or Antigravity: "No person will answer questions. Make reasonable, reversible assumptions and state them. Stop only for a blocker or an irreversible action."
- [ ] Say kind of request: change files, OR only report. Codex does not change files on a request to explain or review [52].
- [ ] `gpt-6-luna`: ask for the check by name [52].
- [ ] Antigravity: put constraints + output form first, task last. End with a runnable check [52].
- [ ] Claude models inside Antigravity: Claude rules for model + Antigravity lines above. No source tested this pair.

## New models

IF new model comes out, THEN place it by tier words of vendor. Until measured: one tier below vendor claim. Owner rule.
