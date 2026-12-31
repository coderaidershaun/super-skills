---
name: test-kinds
description: >
  Hard rules for four kinds of test: unit (inline TDD scaffold), contract
  (module seam), integration (real outside world), fitness (immortal
  invariant). Real funds need a human runbook.
when_to_use: >
  Use when you write, keep, or delete a test, or pick its kind, or user asks
  "test the boundary", "property test", "promote to fitness".
metadata:
  kind: rule
  category: testing
  claims:
    activity: [test]
    artefact: [unit-test, contract-test, integration-test, fitness-test]
  placement: full
  scope: { writes_code: [true] }
  not_when: "The task writes no code."
  intents:
    - decide which kind of test to write
    - write a unit test of a pure function
    - test the interface between two modules
    - test against a real API or exchange
    - test an invariant that must always hold
  files:
    - { path: unit.md, role: topic, when: "you write, keep, delete, or promote a unit test" }
    - { path: contract.md, role: topic, when: "you test a seam between two modules", intents: [test a module boundary that keeps breaking] }
    - { path: integration.md, role: topic, when: "you test a real API, exchange, database, or websocket" }
    - { path: fitness.md, role: topic, when: "you test an invariant, or write a property test" }
    - { path: real-funds.md, role: topic, when: "a test moves real funds" }
    - { path: unit-code.md, role: code, language: rust }
    - { path: contract-code.md, role: code, language: rust }
    - { path: integration-code.md, role: code, language: rust }
    - { path: fitness-code.md, role: code, language: rust }
    - { path: real-funds-code.md, role: code, language: rust }
    - { path: rust.md, role: language, language: rust }
---

# Tests — Hard Rules

Rust: read `test-kinds/rust.md`.

Language other than Rust: apply intent of each rule in idiom of that language. IF language lacks Rust feature that a rule relies on, THEN obey gap skill of that language: skill for what Rust gives by default and that language does not.

## Kinds

| Kind | Scope | Stand-ins | Outside world | Lives in | Lifespan | Read |
| --- | --- | --- | --- | --- | --- | --- |
| unit | single fn, pure | none | no | inline, next to code | scaffold: delete after green | `test-kinds/unit.md` |
| contract | module ↔ module, real impls | outside world only | no (stub it) | `tests/contract/` | as long as seam exists | `test-kinds/contract.md` |
| integration | outside world, full path | none of own code | yes (sandbox default) | `tests/integration/` | as long as feature exists | `test-kinds/integration.md` |
| fitness | architectural invariant | none | no (deterministic) | `tests/fitness/` | until invariant dies | `test-kinds/fitness.md` |

Heterodox vs classical pyramid. Integration + contract carry load. Unit = scaffold. Fitness = few, high bar.

Rust form of each kind (folder layout, run command, examples): the code file beside each kind file, such as `test-kinds/contract-code.md`.

## Pick kind

Check rules in this order. First match wins.

```
IF test touches outside world, real time, or wire format, THEN integration.
IF test proves invariant over large input space, THEN fitness.
IF test crosses two or more modules, all in process, THEN contract.
IF test touches pure fn only (no I/O, no clock, no network, no DB), THEN unit.
```

- [ ] Test-first test through public interface of a module = contract or integration, not unit. It stays after green.

- [ ] Never unit kind alone for a scenario that must stay proven. Unit test = scaffold that you delete.
- [ ] IF a test of one kind needs what the table forbids (mock in unit, real network in contract), THEN wrong kind. Move it.

## Stand-ins (mocks, fakes, stubs)

Mock only at system boundaries, and only IF no real or local stand-in exists: test DB, temp dir, sandbox, clock passed in. Never mock own code.

- System boundary = outside API, DB, time, randomness, file system.
- Own module = real impl. Always. IF you use mock library on module that you own, THEN wrong tool.
- Service we do not own: sandbox, stub at network layer, or stand-in for your own thin adapter interface of it. Never a mock of vendor SDK client.

## Where tests live

- [ ] Unit: inline, next to code. NEVER `tests/unit/`.
- [ ] Other kinds: one file for each seam, outside source, or invariant, named after it.
- [ ] One test target per kind folder (Rust form: `test-kinds/rust.md`).

## After green

**Decide** for each unit test: keep, promote to fitness, or delete. You delete most unit tests.

## Real funds — hard rule

**Real-funds tests MUST involve a human overseer with an explicit runbook. An agent must NOT run them autonomously.**

IF you write, change, run, or meet a real-funds test, THEN read `test-kinds/real-funds.md` IN FULL before you go on.

## Checklist (all kinds)

- [ ] Kind chosen by Pick kind. Test lives where Kinds table says
- [ ] No mock of own code. Stand-in only at system boundary
- [ ] Test name says what test proves: behavior, contract clause, or invariant
- [ ] Test matches expected error variant explicitly. Error carries context
- [ ] Checklist of the kind file passes

IF any fail, THEN fix before push.
