---
name: test-bdd-kit
description: >
  Behavior-driven development: Given/When/Then scenarios from the request,
  written before code, each one an outside-in acceptance test.
when_to_use: >
  Use when a feature or fix has behavior that a user or caller can see, or the
  user says "BDD", "behavior-driven", "Given When Then", "Gherkin",
  "acceptance scenarios", "outside-in", "specification by example".
metadata:
  kind: method
  category: testing
  claims:
    activity: [build, fix]
    artefact: [plan]
  placement: full
  scope: { writes_code: [true] }
  not_when: "The task writes no code, or changes no behavior that a user or caller can see."
  intents:
    - write Given When Then scenarios
    - turn a request into acceptance scenarios
    - build a feature outside-in from behavior
    - write expected traces before code
    - prove the order of a flow
  files:
    - { path: examples.md, role: topic, when: "you write your first scenario, or are not sure of its shape" }
    - { path: traces.md, role: topic, when: "you write expected traces: a flow's order or time matters, or the failure table has a RESET, RETRY or HALT row" }
    - { path: traces-code.md, role: code, language: rust }
    - { path: rust.md, role: language, language: rust }
    - { path: ts.md, role: language, language: ts }
  open_when:
    - { skill: test-tdd, when: "a scenario fails and you build the code under it" }
    - { skill: test-kinds, file: integration.md, when: "an acceptance test needs a real outside service" }
    - { skill: code-failure-policy, file: failure-table.md, when: "you list failure scenarios of a plan" }
---

# Behavior-Driven Development

Rust: read `test-bdd-kit/rust.md`. TypeScript: read `test-bdd-kit/ts.md`.

Behavior first. Scenario says what user sees. Code comes after. Test proves scenario.

## Words

| Term | Meaning |
| --- | --- |
| Actor | Person or program that uses system: user, caller, other service. |
| Behavior | One thing that actor can do or see. Not code. Not design. |
| Scenario | One example of one behavior: start state, one action, outcome. |
| Given | Start state. Facts that are true before action. |
| When | Action of actor. One action only. |
| Then | Outcome that actor can see: output, reply, file, message, error. |
| Example table | Rows of values for one scenario shape. One row = one scenario. |
| Acceptance test | Test of one scenario through outermost public interface: CLI, API, UI, library entry. |
| Rule | Business rule that a group of scenarios proves. |

## Procedure

1. Read request. List each actor + each behavior. Use words of request + domain. No code words.
2. FOR EACH behavior: write 1 rule line + its scenarios. Cover happy path, each edge, each failure that request names or implies.
3. IF person is available, THEN show scenarios before code. DO correct UNTIL person agrees OR 3 rounds done.
4. FOR EACH scenario, in order of value:
    1. Write acceptance test. Run it. It must fail for right reason: behavior missing. IF it fails on compile error because entry point is missing, THEN add entry point with body that fails (`todo!()`, `throw`). Run again.
    2. Build code under it test-first (`test-tdd`).
    3. Run acceptance test UNTIL it passes.
    4. Run all tests. IF one fails, THEN correct before next scenario.
5. Done = each scenario has one passing acceptance test, and test name = scenario name.

## Traces

IF a flow's order or time matters, or the failure table has a RESET, RETRY or HALT row, THEN its Then is an expected trace: ordered steps a test can see. Read `test-bdd-kit/traces.md`.

## Scenario rules

- [ ] Form: `Given …`, `When …`, `Then …`. `And` continues the step above it.
- [ ] One `When` per scenario. IF there are two actions, THEN write two scenarios.
- [ ] `Then` names outcome that actor sees. Never internal state, private field, log line, or call count. Exception: trace scenario. Its steps are events at public interface of modules (`test-bdd-kit/traces.md`).
- [ ] Declarative, not imperative: "When user places order", not "When user clicks button 3".
- [ ] Concrete values: "Given balance is 100 USD". Not "Given some balance".
- [ ] Each scenario stands alone. No scenario needs state from another scenario.
- [ ] Max 7 steps per scenario. IF more, THEN move setup into one `Given` with clear name.
- [ ] Same shape, other values: use one example table, not copies.
- [ ] Scenario name = behavior in plain words. Test name = scenario name.
- [ ] Failure scenario names error that actor sees: message, code, exit status.

## Where scenarios live

- [ ] IF repo has a plan (e.g. `plan.md`) for this work, THEN write scenarios there, before code. ELSE give them in your reply to caller or person, before code. Make no new doc file.
- [ ] After build, acceptance tests carry scenarios. Never keep second copy in a doc.
- [ ] IF repo already has `.feature` files + runner, THEN add scenarios there. ELSE write plain tests with Given/When/Then steps as helper functions (language file).
- [ ] Do not add Gherkin runner as new dependency unless person asks.

## Acceptance test rules

- [ ] Test drives outermost public interface. Never call private function.
- [ ] Given = setup through public interface or test fixtures. When = one call. Then = assert on output that actor sees.
- [ ] Stand-in only at system boundary: outside API, clock, randomness. Never stand-in for own code.
- [ ] Test is fast + deterministic. IF it needs real outside service, THEN it is integration test (`test-kinds/integration.md` rules apply).

## Checklist before done

- [ ] Each behavior of request has min 1 scenario.
- [ ] Each failure that request names has scenario.
- [ ] Each scenario has acceptance test that failed first, then passed.
- [ ] No `Then` checks internal state.
- [ ] All tests pass.

Bad + good scenarios: read `test-bdd-kit/examples.md`.
