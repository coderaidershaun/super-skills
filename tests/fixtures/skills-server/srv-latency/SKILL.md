---
name: srv-latency
description: Reference for hot paths that must stay fast, and how to measure them before changing them.
when_to_use: Use when a hot path must stay fast or a profile shows slow code.
metadata:
  kind: reference
  category: performance
  claims:
    quality: [latency]
    touches: [threads, allocation]
  placement: full
  intents:
    - measure a hot path
    - cut tail latency of a loop
    - find what slows a loop
  files:
    - { path: measure.md, role: topic, when: "you have no measurement yet" }
    - { path: measure-code.md, role: code, language: rust }
---
# Latency

Measure first. Read `measure.md` when you have no measurement yet.
