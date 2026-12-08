---
name: design-interview
description: >
  Interview the user relentlessly about a plan or design until you and the user
  reach a shared understanding. Resolve each branch of the decision tree.
when_to_use: >
  Use when the user wants to stress-test a plan, asks you to grill them on their
  design, or mentions "grill me".
metadata:
  kind: method
  category: design
  claims:
    activity: [design]
    artefact: [plan]
  placement: full
  not_when: "No person answers questions during the task."
  intents:
    - grill me on a plan or design
    - stress-test a plan with the user
    - resolve each decision of a design one at a time
---

DO interview user about each part of plan UNTIL user and you reach shared understanding OR user says stop.

- [ ] Walk down each branch of design tree. Resolve dependencies between decisions, one at a time.
- [ ] Ask one question in each message. Give your recommended answer + reason with it.
- [ ] IF codebase can answer question, THEN explore codebase. Do not ask user.
- [ ] At end, list each decision + its answer in plan, ELSE in your reply. Mark each branch that stays open.

<!-- Skill Credit to Matt Pocock [YouTube] -->
