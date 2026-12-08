# Contract Seam Tests: Rust

Rules: `test-kinds/contract.md`. Shared Rust rules: `test-kinds/rust.md`.

## Where contract tests live

```
tests/
└── contract/
    ├── main.rs            # test target `contract`. Only `mod` lines.
    ├── orderbook_to_strategy.rs
    └── strategy_to_risk.rs
```

`tests/contract/main.rs`:
```rust
mod orderbook_to_strategy;
mod strategy_to_risk;
```

Run: `cargo test --test contract`.

## Use real impls. Stub only outside.

- IF you use `mockall` on module that you own, THEN wrong tool. Use real one.

IF you write a contract test and want its shape, THEN read Examples below: real impls vs mocked impl, and one full test file.

## Pattern: one test per outcome shape

- Happy path (Ok variant)
- Each `Err` variant that seam can return

## Checklist

- [ ] Test lives in `tests/contract/<seam_name>.rs`, with a `mod <seam_name>;` line in `tests/contract/main.rs`
- [ ] One test per outcome shape (Ok + each Err variant + boundary)
- [ ] Test matches expected `Err` explicitly with `matches!` or destructure

## Examples

### Real impls / mocked impl

```rust
// good — real impls of both sides
#[test]
fn strategy_receives_snapshot_then_updates_in_order() {
    let mut book = OrderBook::new();
    let mut strategy = Strategy::new();
    book.subscribe(&mut strategy);

    book.apply_snapshot(snapshot());
    book.apply_update(update_1());
    book.apply_update(update_2());

    assert_eq!(strategy.events_received(), vec![
        Event::Snapshot { /* ... */ },
        Event::Update { seq: 1, /* ... */ },
        Event::Update { seq: 2, /* ... */ },
    ]);
}

// bad — mocked OrderBook. Tests the mock, not the seam.
#[test]
fn strategy_handles_mocked_book() {
    let mock = MockOrderBook::new();
    mock.expect_subscribe().times(1);
    Strategy::new().connect(&mock);  // proves nothing about real seam
}
```

### End-to-end example

```rust
// tests/contract/orderbook_to_strategy.rs

use tradebot::orderbook::{OrderBook, OrderBookError, Snapshot, Update};
use tradebot::strategy::{Event, Strategy};

#[test]
fn snapshot_arrives_before_any_update() {
    let mut book = OrderBook::new();
    let mut strategy = Strategy::new();
    book.subscribe(&mut strategy);

    // even if updates queued first, snapshot must land first
    book.queue_update(Update { seq: 1, /* ... */ });
    book.queue_update(Update { seq: 2, /* ... */ });
    book.apply_snapshot(Snapshot { /* ... */ });
    book.flush();

    let events = strategy.events_received();
    assert!(matches!(events[0], Event::Snapshot { .. }), "snapshot must be first");
    assert!(matches!(events[1], Event::Update { seq: 1, .. }));
    assert!(matches!(events[2], Event::Update { seq: 2, .. }));
}

#[test]
fn out_of_order_update_returns_specific_err() {
    let mut book = OrderBook::new();
    let mut strategy = Strategy::new();
    book.subscribe(&mut strategy);
    book.apply_snapshot(Snapshot { last_seq: 10, /* ... */ });

    let result = book.apply_update(Update { seq: 8, /* ... */ });

    assert!(matches!(
        result,
        Err(OrderBookError::OutOfOrder { expected: 11, got: 8 })
    ));
}

#[test]
fn subscribe_then_unsubscribe_stops_delivery() {
    let mut book = OrderBook::new();
    let mut strategy = Strategy::new();
    let sub_id = book.subscribe(&mut strategy);
    book.apply_snapshot(Snapshot { /* ... */ });
    book.unsubscribe(sub_id);
    book.apply_update(Update { /* ... */ });

    assert_eq!(strategy.events_received().len(), 1, "no events after unsubscribe");
}
```
