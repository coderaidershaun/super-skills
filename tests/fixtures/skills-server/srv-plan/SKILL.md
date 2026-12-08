---
name: srv-plan
description: A short written plan before code, with the steps, the risks and how each step is checked.
when_to_use: Use when a task builds something that takes more than one sitting.
metadata:
  kind: method
  category: design
  claims:
    activity: [design, build]
    artefact: [plan]
    touches: [long-running, unproven-approach]
  placement: full
  intents:
    - write a plan before code
    - list the risks of a change
    - check each step of a plan
  open_when:
    - { skill: srv-tdd, when: "a step of the plan writes code" }
---
# Plan

Write the steps. Name the risk of each. Say how each step is checked. Open `srv-tdd` when a step writes code.
