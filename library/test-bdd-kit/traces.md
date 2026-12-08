# Expected Traces

Rust test of a trace: read `test-bdd-kit/traces-code.md`.

A trace = scenario whose `Then` is ordered steps. Write what a test must see, step by step, before code. No expected trace = no meaning for "works".
Sketch says which boxes exist. Failure table says what system does after error. Trace says which events occur, in which order.

## Words

| Term | Meaning |
| --- | --- |
| Box, arrow | Module of design sketch, and call or message between two modules. |
| Sketch list | Flows that design sketch marks: code waits, or work crosses thread, process, or network. |
| Failure table, guard | Table in plan that gives each error variant one failure class (HALT, RESET, RETRY, REJECT), + its Guard column. Format: `code-failure-policy/failure-table.md`. |
| Supervisor | Part that acts on failure class of an error. |
| Trusted source | Source that a RESET rebuilds state from: snapshot, DB, config. |
| Flow | Data that moves through boxes, from one trigger to one end state. |
| Trigger | Input or event that starts scenario: message, call, timeout. |
| Step | One event that a test can see on an arrow or at public interface of a box. |
| Expected trace | Start state, trigger, numbered steps in order, end state. End state = state + output after last step, plus what must not occur. |
| Kind | Test kind that proves scenario: contract, integration, or fitness. |

## When

IF plan has no design sketch, THEN make sketch list yourself: each place where code waits, or work crosses thread, process, or network. IF plan has no failure table, THEN use only flows.

```
IF sketch lists flow where order or time matters, THEN write trace scenario for it.
IF failure table has RESET, RETRY, or HALT row, THEN write trace scenario for it.
IF row is REJECT, THEN no trace. Guard in failure table is sufficient.
```

## Where traces live

- [ ] In plan (e.g. `plan.md`), after sketch and failure table, before code. IF no plan, THEN in reply to caller, before code.
- [ ] Never make new file in repo for it. No docs folder, no test-plan doc.
- [ ] After build, tests carry traces. Test name = scenario name.

## Scenario list

| ID | Scenario | Source | Kind | Test |
| --- | --- | --- | --- | --- |
| V1 | Snapshot comes before first update | sketch: `feed → book` | contract | `snapshot_arrives_before_any_update` |
| V2 | Sequence gap resets book | failure: `SyncError::SequenceGap` | contract | `sequence_gap_resets_book_from_snapshot` |
| V3 | Timeout: success on third try | failure: `SyncError::Timeout` | integration | `timeout_retries_then_succeeds` |
| V4 | Timeout: limit reached | failure: `SyncError::Timeout` | integration | `timeout_limit_reached_resets_feed` |

- [ ] One row for each flow on sketch list. One row for each RESET, RETRY, or HALT row.
- [ ] Source names arrow of sketch or error variant. Row with no source = scope that task did not ask for. Remove it.
- [ ] Each row names kind + test name before code.

## Trace rules

- [ ] Start state + trigger come first, with real values.
- [ ] Each step = `<box>: <event> (<values>)`. Box name from module table. Real values, not "some data".
- [ ] Step is event a test can see through public interface. Not inner field, not private function.
- [ ] Order of steps is the claim. IF two steps can occur in either order, THEN write "3a + 3b, any order".
- [ ] IF time matters, THEN step gives limit: `within 2 s`, `after 200 ms or more`.
- [ ] End state names what must not occur: no output, no second send, no restart.
- [ ] Max 10 steps. IF more, THEN divide scenario.
- [ ] IF you cannot write a step because a fact is unknown, THEN add yes/no question to Unknowns of sketch. Answer it with a throwaway spike before code.
- [ ] Test asserts whole event list. Exact equality assert proves order and proves no extra event.

## Bad trace / good trace

Bad: `V2: on gap, book recovers and works again.` No start state, no steps, no values. Test of it passes with wrong order.

Good:

```text
V2 — sequence gap resets book (SyncError::SequenceGap, RESET)
Start: book at seq 10. Trigger: feed gives update seq 12.
1. book: Gap { expected: 11, got: 12 }
2. supervisor: reset book
3. book: snapshot request
4. book: snapshot applied (last_seq 15)
5. book: ready
End: book = snapshot at seq 15. No quote from book between 2 and 5.
Kind: contract. Test: sequence_gap_resets_book_from_snapshot.
```

Test of that trace asserts that whole event list = the 5 steps, in order.

## Flows where order or time matters

- [ ] Each mark in diagram (code waits, or work crosses thread, process, or network) = flow on list. IF list does not have it, THEN add it.
- [ ] IF two flows can interleave, THEN write scenario for order that does damage. Not only order that works.

## Failure scenarios

Trace shows supervisor action of failure table as steps. Each failure class rule = one step or one end-state line.

| Class | Trace must show |
| --- | --- |
| HALT | New work stops first. Then safe stop of open work. State kept. One loud line with values seen. End state: no restart. |
| RESET | Only bad part resets. Rebuild from trusted source. End state: no output from part between reset and ready. Second scenario: rebuild fails 2 times → HALT. |
| RETRY | Each try + its delay. Delay grows. Receiver sees one action. Second scenario: limit reached → class of next row up. |

CAUTION: Do not change an expected trace to make a test pass. The trace defines correct behavior. A changed trace hides a defect. Change the plan first, with whoever owns it.

## Pick kind

- [ ] Kind = rule of section Pick kind of skill `test-kinds`. Never unit kind only: unit test = scaffold that you delete after green.

## Procedure

```
FOR EACH flow on sketch list + each RESET, RETRY, or HALT row of failure table:
    Write scenario row, expected trace (Trace rules), kind, test name.
A reviewer reads traces with sketch, before code. Missing scenario = finding.
Write one test for each scenario, one at a time, red-green (test-tdd).
```

## Report

```
TRACES: <n> scenarios in plan
FLOWS: <n> of <n> on sketch list have trace
FAILURE ROWS: <n> of <n> RESET, RETRY, HALT rows have trace
KINDS: contract <n>, integration <n>, fitness <n>
UNKNOWNS FOUND: none | <yes/no questions sent to spike>
```

## Checklist

- [ ] Traces in plan. No new file in repo
- [ ] Each flow on sketch list + each RESET, RETRY, HALT row has scenario. RETRY + RESET rows also have limit scenario
- [ ] Each step: box, event, real values, test can see it. End state names what must not occur
- [ ] Each scenario has kind + test name. No unit-only scenario
- [ ] Unknowns answered by spike. Reviewer read traces. Both before code
