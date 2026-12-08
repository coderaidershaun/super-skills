---
name: design-sketch-kit
description: >
  Design sketch before code: boxes, arrows, one named pattern, one extension
  point, fit to existing code, in plan as module table + Mermaid diagram.
when_to_use: >
  Use when you plan a new system, feature, or module change, or user says
  "draw the architecture", "design this first", "boxes and arrows", "what is
  the design pattern", "how should this fit in".
metadata:
  kind: method
  category: design
  claims:
    activity: [design]
    artefact: [plan]
  placement: full
  scope: { writes_code: [true] }
  not_when: "The task writes no code, or it is a small fix that touches one function."
  intents:
    - design a new system before its code
    - draw the architecture as boxes and arrows
    - fit a new module to existing code
  open_when:
    - { skill: design-priorities, when: "you read the priority block before the sketch" }
    - { skill: diagram-mermaid, when: "you draw the diagram" }
    - { skill: code-file-layout, when: "you give the tree after work" }
---

# Design Sketch — Hard Rules

Draw before code. Move boxes until shape is simple.

Diagram syntax: `diagram-mermaid`. Ranking for each trade-off: `design-priorities`. Tree rules: `code-file-layout`.

## Words

| Term | Meaning |
| --- | --- |
| Sketch | Module table + diagram + answers below. Part of plan: `plan.md`, ELSE your reply. |
| Box | One module with one job. |
| Arrow | Data that moves from one box to other box. |
| Extension point | Place where system gets more of something with no edit to other boxes. |
| Pattern | Named arrangement of boxes. Example: pipeline, actors + one owner of state, ports + adapters, state machine. |
| Bandage | Box or branch that only hides a fault in other box. |
| Unknown | Part of sketch that works only IF an unproven fact is true. |

## Before sketch

- [ ] Read priority block. IF missing, THEN obey section READ of `design-priorities`: ask person, or report missing ranking, or go on for small local decision. Never guess ranking.
- [ ] Read tree + entry files. IF feature, THEN find pattern that code already uses.
- [ ] Write in one line: result that work must give.

## SKETCH

Write these 6 parts in plan, in this order.

### 1. Module table

| Box | One job | State it owns | New / changed / same |
| --- | --- | --- | --- |
| `import` | Read supplier file, give rows | none | new |
| `validate` | Turn rows into entries, reject bad rows | none | new |
| `ledger` | Hold balances, apply entries | balances | changed |
| `report` | Show balances | none | same |

- [ ] One job for each box. IF job needs "and", THEN divide box or cut job.
- [ ] Each piece of state has one owner. Two owners = defect.
- [ ] Max 7 boxes in one sketch. IF more, THEN group boxes, or sketch is two features.
- [ ] Box name = domain word that will be module name.

### 2. Diagram

One Mermaid flowchart. Boxes from table. Arrows carry label: data that moves.

```mermaid
flowchart LR
    file[import] -->|rows| check[validate]
    check -->|entries| ledger
    ledger -->|balances| report
```

- [ ] Each arrow one direction. Two boxes with arrows both directions = find third box or merge.
- [ ] No cycle unless pattern needs it. IF cycle, THEN name why in one line.
- [ ] Mark each place where code waits, or work crosses thread, process, or network.

### 3. Pattern

- [ ] Name pattern in one line. IF you cannot name it, THEN sketch is pile of boxes. Draw again.
- [ ] IF repo already has pattern, THEN use it. New pattern needs reason from priority line.

### 4. Extension point

- [ ] Answer: what will there be more of? Take answer from priority line or task.
- [ ] Show which one box grows. Other boxes: no edit.
- [ ] IF nothing will grow, THEN write "none". Add no trait, no generic, no plug-in.
- [ ] Trait, interface, or generic for extension point: only when 2 implementations exist now. One implementation = name box that grows, add no abstraction yet.

### 5. Fit (feature in existing code only)

- [ ] List existing code that must change shape so feature fits pattern.
- [ ] IF feature sits beside design with special case, THEN that is bandage. Change design instead.
- [ ] Give tree after work. It must obey `code-file-layout`.

### 6. Unknowns

- [ ] List each unknown as yes/no question.
- [ ] Answer each unknown before anyone builds on it: from code or official docs, ELSE with a throwaway spike.
- [ ] IF no unknown, THEN write "none".

## GATE: is sketch simple

```
FOR EACH box:
    Deletion test: delete box. IF complexity vanishes, THEN box = pass-through: remove it.
    IF complexity comes back in N callers, THEN box earns its place.
    IF box only repairs output of other box, THEN bandage. Correct other box.
FOR EACH trade-off:
    Name quality from priority line that decided it.
IF simpler sketch gives same result, THEN use simpler sketch.
DO draw again UNTIL gate passes OR 3 rounds done.
```

- [ ] Reader can tell what system does from diagram alone.
- [ ] Sketch has nothing that task did not ask for.
- [ ] Each flow where order or time matters: write an expected trace for it.
- [ ] IF a person or reviewer agent is available, THEN it reads sketch before code starts.

## Do not

- [ ] Do not write code in sketch. Signature of one interface = OK when it is extension point.
- [ ] Do not keep sketch as doc in repo. Tree + module comments carry design after build.

## Checklist

- [ ] Priority block read
- [ ] Module table: one job + one owner of state for each box
- [ ] One diagram, arrows labeled, one direction
- [ ] Pattern named
- [ ] Extension point named, or "none"
- [ ] Existing code reshaped, no bandage
- [ ] Unknowns listed as yes/no questions
- [ ] Gate passed, sketch reviewed before code IF reviewer available
