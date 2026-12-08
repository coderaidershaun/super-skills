---
name: srv-integration
description: Rules for tests that cross a real boundary, such as a database, a process or the network, and for fitness tests of the whole code base.
when_to_use: Use when a task writes an integration, contract or fitness test.
metadata:
  kind: rule
  category: testing
  claims:
    artefact: [integration-test, contract-test, fitness-test]
  placement: full
  scope: { writes_code: [true] }
  not_when: "The task writes no code."
  intents:
    - test across a real database
    - write a contract test for a seam
    - guard a rule of the whole code base
---
# Integration tests

Cross the real boundary. Start each test from a clean state. A fitness test guards one rule of the whole code base.
