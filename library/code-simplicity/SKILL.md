---
name: code-simplicity
description: >
  Hard programming rules from grugbrain.dev and Gabriel's Worse-is-Better
  essays: complexity-averse, ergonomics-first, habitability-aware.
when_to_use: >
  Use when you write, review, refactor, or design code, or the user asks "how
  should I write this", "what's right approach", "is this over-engineered",
  "should I abstract this", "ship simple or do it right", "MVP vs proper".
metadata:
  kind: rule
  category: coding-standards
  placement: full
  intents:
    - keep code simple
    - decide whether to abstract
    - judge if a design is over-engineered
---

# Code Philosophy — Grug + Gabriel

Complexity = enemy. Code is read far more than written. Optimize for reader.

Sources: grugbrain.dev, Gabriel's *Rise of Worse is Better* and *Is Worse Really Better?*.

## Prime directive

- [ ] Complexity bad. Say "no" to own extra complexity often. Look for leaner solution.
- [ ] IF a request adds complexity with no clear need, THEN say so, give simpler option, and ask for reason. Do not refuse silently. Do not skip it silently.
- [ ] Working plain code beats broken elegant code.
- [ ] Aim high, ship lean. Lean = designed lean. Quick and dirty with no thought = no design = wrong.

## Design dimensions (Gabriel)

Rank design on: **simplicity** (implementation + interface easy to understand), **correctness**, **consistency**, **completeness**.

- [ ] Rank simplicity first, correctness second. Consistency + completeness grow by iteration.
- [ ] Simplicity never excuses a wrong result or a dropped requirement that task states.
- [ ] IF deadline tight + iteration possible, THEN simplest version that meets task. IF one shot + correctness critical (money, data, safety), THEN do the right thing fully.

## Ergonomics + habitability

Habitability = next programmer can live in this code: predict it, change it, at 2am.

- [ ] **Locality.** Behavior on thing that does it. `user.activate()` > `UserActivationService.activate(user)`. No hunt across 5 files.
- [ ] **Named intermediates > long one-liner.** Debugger sees each step.
  ```
  bad:  return notify(users.filter(u => u.active && u.verified)[0])
  good: eligible = users.filter(u => u.active && u.verified)
        first = eligible[0]
        return notify(first)
  ```
- [ ] **Simple API for simple case.** Extra layer for hard case. Not reverse.
- [ ] **Types make wrong use fail early.** Plain types, no type-level puzzles, no generic spirals. Generic only where 2+ real types use it.
- [ ] **Closures: few.** Many nested callbacks = rewrite as named functions.
- [ ] **Boring name beats clever name.** `user_count` > `aggregated_entity_cardinality`.
- [ ] **Config near its use.** Far config = stale config.
- [ ] **Predictable performance > clever performance.** Caller can reason about cost.
- [ ] **Pit of success.** Easy path = right path.

## Complexity rules

- [ ] **Do not factor early.** Wait for shape. Then cut along narrow interface that hides complexity.
- [ ] **DRY balanced.** 3 similar lines OK. Repetition < wrong abstraction.
- [ ] **No network split to factor code.** Microservice = factoring problem + network failure.
- [ ] **No silver bullet.** Be skeptic of tool that claims to solve all.

## Testing

- [ ] **Integration test = sweet spot.** Few curated end-to-end tests. Unit tests rare: refactor breaks them.
- [ ] **No mock of own code.** Outside world: real thing or local stand-in first (test DB, temp dir, sandbox).
- [ ] **Bug found → regression test first → fix.**
- [ ] **Domain unknown → prototype first** in throwaway project outside repo. Domain known → test first.

## Refactoring

- [ ] **Small steps.** System works between each.
- [ ] **Big refactor + new abstraction in one step = fail.** Almost always.
- [ ] **Chesterton fence.** Know why code exists before you remove it.
- [ ] **Piecemeal growth.** Small additions that match local need. Not grand re-architecture.

## Logging

- [ ] **Log at boundaries + decisions:** request in, call out, error, state change. Not every branch.
- [ ] **Request ID on each log line.** Trace across machines.
- [ ] **Never log secrets** or personal data.

## Optimization

- [ ] **Measure first.** Profile, then optimize hot spot only.
- [ ] Look at I/O + network wait before CPU.

## Concurrency

- [ ] **Avoid shared mutable state.** Stateless handlers, simple job queue, optimistic concurrency for web.
- [ ] **Thread-local state:** framework code only. Not app code.

## APIs + parsing

- [ ] **Design API from use site.** Write call that caller wants first.
- [ ] **Hand-written parser: recursive descent.** Simple + good errors. Parser generator only when grammar is large.

## When in doubt

1. IF simpler version exists, THEN use it.
2. IF you can delete instead of add, THEN delete.
3. IF task asks for fix, THEN fix only that. No surrounding cleanup.
4. IF reader 6 months later cannot follow it, THEN rewrite.
5. IF unsure, THEN say unsure. Ask.
