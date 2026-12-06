# Bad trace / good trace

Words + trace rules: `code-validation-plan/SKILL.md`.

Bad: `V2: on gap, book recovers and works again.` No start state, no steps, no values. Test of it passes with wrong order.

Good. Trace in `plan.md`:

```text
V2 — sequence gap resets book (SyncError::SequenceGap, RESET)
Start: book at seq 10. Trigger: feed gives update seq 12.
1. book: Gap { expected: 11, got: 12 }
2. supervisor: reset book
3. book: snapshot request
4. book: snapshot applied (last_seq 15)
5. book: ready
End: book = snapshot at seq 15. No quote from book between 2 and 5.
Lane: contract. Test: sequence_gap_resets_book_from_snapshot.
```

Test of that trace asserts that whole event list = the 5 steps, in order. Rust test: read `code-validation-plan/rust.md`.
