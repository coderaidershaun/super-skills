# Expected Traces: Rust

Rules: `test-bdd-kit/traces.md`.

- [ ] Test asserts whole event list. Exact `assert_eq!` proves order and proves no extra event.

Test of trace V2 of `test-bdd-kit/traces.md`:

```rust
#[test]
fn sequence_gap_resets_book_from_snapshot() {
    use Event::*;
    let mut sys = System::with_book_at(10);
    sys.feed(update(12));
    sys.run_until_idle();
    let want = [Gap { expected: 11, got: 12 }, Reset(Part::Book), SnapshotRequest,
                SnapshotApplied { last_seq: 15 }, Ready(Part::Book)];
    assert_eq!(sys.events(), want);
}
```
