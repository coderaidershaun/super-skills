# Interface Design

Design it twice (Ousterhout): first idea is seldom best. Use for redesign candidate that changes an interface. No questions to user. Words are in `audit-architecture-kit/SKILL.md`. Dependency categories are in `audit-architecture-kit/DEEPENING.md`.

## 1. Frame problem

Write for report:

- [ ] Constraints that each new interface must obey.
- [ ] Dependencies + category of each.
- [ ] Rough code sketch that makes constraints concrete. Sketch is not a proposal.

## 2. Get 3+ designs

Dispatch 3+ subagents in parallel. IF you cannot dispatch subagents, THEN write each design yourself, one at a time, and finish each before you start next.

Give each subagent: file paths, coupling facts, dependency category, what sits behind seam, Words of `audit-architecture-kit/SKILL.md`, domain words from code. Give each one different constraint:

1. Smallest interface: 1 to 3 entry points. Most leverage for each entry point.
2. Serve first quality of priority line above all. Say what it costs. IF no priority block, THEN skip this design.
3. Make most common caller trivial.
4. Only IF growth is not "none", or a dependency is category 3 or 4: interface at seam + adapters for each dependency across seam.

Each design gives:

1. Interface: types, methods, parameters, invariants, order, error modes.
2. Usage example of a caller.
3. What implementation hides behind seam.
4. Dependency strategy + adapters.
5. Trade-offs: where leverage is high, where thin.

## 3. Compare + decide

- [ ] Compare in prose: depth, locality, seam placement.
- [ ] Pick winner yourself. IF parts of 2 designs combine well, THEN propose hybrid.
- [ ] IF 2 strong designs are close, THEN get second opinion (`audit-architecture-kit/SKILL.md`). Then decide. Never give decision to user.
