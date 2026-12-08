# Orchestration patterns

Sibling file of `agent-orchestration-kit/SKILL.md`. Each pattern: what it is, use when, do not use when, cost, evidence. Numbers = `agent-orchestration-kit/sources.md`. Order = rising cost, about. Pick by reason in `## Reasons to change from freehand` of `agent-orchestration-kit/SKILL.md`, not by position.

## 1. Freehand (default)

One agent, frontier tier. Brief = outcome, reason, done evidence, limits, named stops. No steps. Agent picks method, writes own scripts, sets own waits.

- Use when: model is frontier tier. Most tasks.
- Do not use when: model is `small` or `mid` tier on hard job [1, 13]. Work does not fit one context [27].
- Cost: one agent.
- Evidence:
    - [1] swapped vendor harness for lean harness: short prompt, one bash tool, self-set timeouts, own memory file, meter footer. Frontier models: +5.1 pp, 49% lower cost, in 11 of 11 settings. Prescribed prompt + tools caused most of the loss (ablation on one model).
    - Fixed 30 s timeout of bash-only harness interrupted commands in 60% of tasks [1].
    - Heavy outer harness gives little or no gain to strong agents [11, 12]. Models with strong bash skill need fewer tools [13]. Code as tool call matches or beats JSON tools [24].
    - Vendor guides: describe destination, not each step [47]. Guidance for lower tiers overconstrains top tier [46]. Fable: give outcome, not steps [40].
- Limits of evidence:
    - [1] tested harness, not brief. Inside vendor venue, harness stays. Brief rule rests on [40, 46, 47] + direction of [1, 11, 12].
    - [1]: one agent, `high` effort only. No Fable 5.2, no Neon, no `small` tier model. One preprint by authors of harness.
    - Frontier agents at `low` or `medium` effort stop early: add finish or stops text [40, 41].

## 2. Harnessed single agent

One `small` or `mid` agent. Brief adds scope, output form, ordered steps, check to run. Best harness = code: script, test, schema.

- Use when: job is narrow, alike to many others, and a check proves result.
- Do not use when: model is frontier [1]. Job needs judgment where error is hard to see. Hard code: cheap implementers lower reward [29].
- Cost: low per run. Rises fast when runs fail and repeat.
- Evidence:
    - Lower tiers: vendor harness beat lean harness by 5-7 pp on one benchmark [1]. Tools help models with weak bash skill [13].
    - Harness written by stronger model raised weak model 0.49 to 0.91 on four Theory-of-Mind benchmarks. Gain came from moving unstable reasoning into code [14].
    - Routing to cheap models kept quality at large savings: 2023-2024 models, question answering [38, 39].

## 3. Reader

One `small` or `mid` agent reads much text (search, logs, large files). It returns summary + paths. Orchestrator keeps clean context.

- Use when: raw text is large and orchestrator does not need it after.
- Do not use when: orchestrator must judge exact text. Then read it yourself.
- Evidence: sub-agents return light references, not full text [5]. Long context loses quality [27].

## 4. Critic

One strong model reviews result one time, in fresh context. Author fixes what holds.

- Use when: result is hard to judge, normal stakes.
- Do not use when: a test proves result. Run test.
- Cost: 1.00-1.25 times base run [21].
- Evidence: critic +3.9 to 9.5 points on Terminal-Bench + SWE-bench Verified. Completion gates cost much more [21].

## 5. Challenger

Second agent judges work that it did not make. Author answers each finding one time. Only findings that survive go to caller (`review-adversarial`).

- Use when: hard to judge AND mistake is irreversible or costly: design, security, plan before large build.
- Do not use when: a test proves result.
- Cost: one strong-model run + one rebuttal round.
- Evidence:
    - Model favors own output [28]. Model does not correct own reasoning without outside feedback [30].
    - One fresh same-model review + one cross-model review found 56.7% of planted errors. Two same-model reviews: 42.7%. Reviewers found partly different errors [22].
    - Top-tier cross-model reviewer: F1 not significantly different from fresh same-model review. Not shown equal. Lightweight cross-model reviewer: no better [22].
- Rule: do not use weak model of other vendor. Highest stakes: fresh same-model review AND strong cross-vendor review [22].

## 6. Fan-out / fan-in

Lead splits work. Workers run in parallel, each in own context. Lead combines results and runs tests.

- Use when: parts are independent, breadth is large (research, separate modules).
- Do not use when: work is sequential, or parts share much context or depend on each other [5, 16]. Most coding tasks have fewer parallel parts than research [5].
- Cost: about 4 times tokens of one agent [5]. Merge work. Conflicting assumptions [7]. Coordination cost rises with tool count [16].
- Worker count: simple fact = 1 agent. Comparison = 2-4. Complex research = 10+ [5].
- Evidence:
    - Opus 4 lead + Sonnet 4 workers beat one Opus 4 agent by 90.2% on research eval. Token use explained 80% of variance [5].
    - +80.9% on decomposable finance task. -39 to -70% on sequential planning [15, 16].
    - At equal compute, one agent matches or beats many [17, 18].
- Rules: each writer gets own worktree. Lead that fans out also fans in. Workers get paths.

## 7. Planner-executor

Strong model plans. Cheaper model does steps. Planner takes control back at friction.

- Use when: plan needs judgment, steps are well specified and checkable.
- Do not use when: steps need judgment. Cheap implementers lower reward [29].
- Evidence: Antigravity orchestrator models plan, then hand steps to Hydrogen [49]. Strong lead + cheap planners: 47.5% of gain of all-strong team for 13.9% of extra cost [29].

## 8. Builder-reviewer-verifier

Separate roles: one builds, one inspects, one runs tests of behavior.

- Use when: complex change needs inspection AND proof of behavior, and roles have clear scopes.
- Do not use when: one test run proves result. Roles overlap.
- Cost: more coordination. Duplicate checks IF scopes are not clear.
- Evidence: separate test designer + executor raised pass rate with fewer tokens on HumanEval + MBPP, 2023 models [20]. Central verification: errors grew 4.4 times, against 17.2 times with no center [15, 16]. Missing verification = one of three root failure classes [8]. Verifiers plateau after 4 workers [29].

## 9. Executor-advisor

Cheap model does work. At hard point it asks strong model. Strong model gives advice only.

- Use when: long work at cheap rates, with few hard points.
- Do not use when: each step needs full strength of strong model. Single question [37].
- Venue: advisor tool is an API tool [37]. In agent CLI: executor stops at hard point and reports. You or strong agent answer.
- Evidence: Haiku 4.5 + Opus 4.6 advisor: 41.2% against 19.7% alone on BrowseComp, still below Sonnet alone. Sonnet 4.6 + Opus 4.6 advisor: +2.7 pp on SWE-bench Multilingual at 11.9% lower cost [36].

## 10. Best-of-N

N agents try same job alone. Tests pick winner.

- Use when: program judges each result, AND one agent with access to the tests failed 2 times, AND attempts are independent.
- Do not use when: no automatic judge. Vote and reward models plateau [34].
- Size: N = 2-3 frontier agents. Set spend cap before start. Owner rule.
- Cost: N times one run. Teams cost 3 to 7 times a solo agent [29].
- Evidence: SWE-bench Lite 16% to 56% at 250 samples, 2024 models [34]. Selection over many edits: 66.2% on SWE-bench Verified, about 2300 USD [35]. No study compares N frontier agents with one agent that iterates against same tests.

## 11. Pipeline

Fixed stages, each its own agent: locate, then repair, then validate.

- Use when: stages are cheap and fixed, and a program checks each stage.
- Do not use when: stages need shared reasoning. Split loses decisions between agents [7, 16].
- Evidence: fixed pipeline with no agent loop scored high at low cost on SWE-bench Lite, 2024 [19]. Fixed split before work starts cannot adapt [23].
- Note: freehand agent can run its own stages in one context. Prefer that.

## 12. Hierarchy

Orchestrator, then leads, then workers. One lead per feature.

- Use when: several large features, each needs own plan, workers, and integration.
- Do not use when: one lead can do it. Large task alone is no reason.
- Cost: each layer = handoff + lost context [7].
- Evidence: hierarchical planner +2.45 pp over flat team on research tasks [23]. Automatic deep architectures add bloat [18]. Misalignment between agents = common failure [8].
- Rules: keep it shallow. Lead does small job itself. Each layer must have concrete job.

## Do not use

| Pattern | Reason | Evidence |
| --- | --- | --- |
| Debate | Majority vote gives most of gain. Debate alone does not raise expected correctness. | [32, 33] |
| Many agents for simple task | Early agents started 50 sub-agents for simple queries. | [5] |
| Long-lived lead with growing context | Context loses quality as it grows. No study shows gain over fresh lead + state file. | [6, 27] |
| Harness that changes itself | It forgets: one score fell from 94.0% to 32.0%. | [26] |
