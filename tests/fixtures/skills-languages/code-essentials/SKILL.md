---
name: code-essentials
description: The coding rules that every task that writes code follows, in one page.
when_to_use: Use when a task writes or changes code in any language.
metadata:
  kind: rule
  category: coding-standards
  claims:
    facts: { writes_code: true }
  placement: full
  intents:
    - follow the coding rules of every task
    - keep a change small and simple
  files:
    - { path: rust.md, role: language, language: rust }
  open_when:
    - { skill: code-error-writing, when: "you design error types or error messages" }
---
# Code essentials

Name each thing for what it holds. Keep each function short.
