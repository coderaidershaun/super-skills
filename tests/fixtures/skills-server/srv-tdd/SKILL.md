---
name: srv-tdd
description: Test-driven development in red, green and refactor steps, one behaviour at a time, through the public interface.
when_to_use: Use when a task builds a feature or fixes a bug test first.
metadata:
  kind: method
  category: testing
  claims:
    facts: { writes_code: true }
    activity: [test, fix]
    artefact: [unit-test]
  placement: full
  intents:
    - write the failing test first
    - fix a bug test first
    - refactor once the test passes
  files:
    - { path: deep-modules.md, role: topic, when: "a module has a wide interface" }
    - { path: interface-design.md, role: topic, when: "you design the interface a test calls" }
    - { path: mocking.md, role: topic, when: "a test needs a stand-in for a system boundary" }
    - { path: refactoring.md, role: topic, when: "the test passes and the code is unclear" }
    - { path: tests.md, role: topic, when: "you write a test" }
---
# Test-driven development

Write one failing test. Make it pass with the least code. Refactor. Repeat.

| Case | Read |
| --- | --- |
| A module has a wide interface | `deep-modules.md` |
| You design the interface a test calls | `interface-design.md` |
| A test needs a stand-in for a system boundary | `mocking.md` |
| The test passes and the code is unclear | `refactoring.md` |
| You write a test | `tests.md` |
