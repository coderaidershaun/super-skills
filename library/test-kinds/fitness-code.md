# Fitness Function Tests: Rust

Rules: `test-kinds/fitness.md`. Shared Rust rules: `test-kinds/rust.md`.

## Where fitness tests live

```
tests/
└── fitness/
    ├── main.rs            # test target `fitness`. Only `mod` lines.
    ├── orderbook_reconstruction.rs
    ├── money_conservation.rs
    └── api_backward_compat.rs
```

`tests/fitness/main.rs`:
```rust
mod api_backward_compat;
mod money_conservation;
mod orderbook_reconstruction;
```

Run: `cargo test --test fitness`.

## Tool: `proptest`

IF input space large, THEN use property-based testing. `proptest` generates inputs. Shrinks failures to minimum reproducer. Deterministic given inputs: proptest needs determinism.

```toml
# Cargo.toml
[dev-dependencies]
proptest = "1"
```

## Example tests

IF you write a `proptest!` fitness test, or are not sure a test belongs in fitness, THEN read Examples below: anchor test (orderbook reconstruction) and wrong place / right place.

## What NOT to put in fitness

- Single-input regression test → keep inline `#[cfg(test)] mod tests` near code, OR delete after other coverage protects fix

## Promotion path — from unit to fitness

1. TDD function with inline `#[cfg(test)]` tests
2. Tests survive multiple refactors
3. Identify invariant that tests circle
4. Express it as `proptest!` block
5. Move to `tests/fitness/<name>.rs`
6. Delete inline scaffold tests

## CI requirement

- Every fitness test runs on every PR. No `#[ignore]`.
- IF slow fitness (proptest with many cases), THEN cap at 256 for CI, full 4096 nightly:

```rust
proptest! {
    #![proptest_config(ProptestConfig {
        cases: if std::env::var("CI_NIGHTLY").is_ok() { 4096 } else { 256 },
        ..ProptestConfig::default()
    })]

    #[test]
    fn ... {}
}
```

## Checklist

- [ ] Test lives in `tests/fitness/<invariant>.rs`, with a `mod <invariant>;` line in `tests/fitness/main.rs`
- [ ] IF input space large, THEN uses `proptest`
- [ ] Runs on every CI (no `#[ignore]`)

## Examples

### Anchor example — orderbook reconstruction

User-named anchor invariant. Canonical fitness test in this codebase.

```rust
// tests/fitness/orderbook_reconstruction.rs

use proptest::prelude::*;
use tradebot::orderbook::{OrderBook, Side, Snapshot, Update};

fn arb_update() -> impl Strategy<Value = Update> {
    (
        any::<u64>(),                                   // sequence
        prop_oneof![Just(Side::Bid), Just(Side::Ask)],
        1u64..1_000_000,                                // price
        0u64..10_000,                                   // qty (0 = remove level)
    ).prop_map(|(seq, side, price, qty)| Update { seq, side, price, qty })
}

fn arb_snapshot() -> impl Strategy<Value = Snapshot> {
    prop::collection::vec(
        (
            prop_oneof![Just(Side::Bid), Just(Side::Ask)],
            1u64..1_000_000,
            1u64..10_000,
        ),
        0..50,
    ).prop_map(|levels| Snapshot {
        last_seq: 0,
        levels: levels.into_iter().collect(),
    })
}

proptest! {
    /// FITNESS: orderbook reconstructed from snapshot + sequential updates
    /// must equal state produced by applying same updates as a batch.
    ///
    /// If this fails, market data state can desync from exchange = silent corruption.
    #[test]
    fn reconstructs_from_snapshot_plus_updates(
        snap in arb_snapshot(),
        mut updates in prop::collection::vec(arb_update(), 0..200),
    ) {
        // canonicalize: sort updates by seq so they're sequential
        updates.sort_by_key(|u| u.seq);

        // path A: apply updates one-by-one
        let mut book_a = OrderBook::from_snapshot(&snap);
        for u in &updates {
            let _ = book_a.apply_update(u);  // skip out-of-order, that's OK
        }

        // path B: apply same updates as single batch
        let mut book_b = OrderBook::from_snapshot(&snap);
        book_b.apply_batch(&updates);

        prop_assert_eq!(
            book_a.canonical_state(),
            book_b.canonical_state(),
            "orderbook divergence: streaming vs batch must produce identical state"
        );
    }
}
```

Key features:
- `proptest!` generates many input combos, shrinks on failure
- Tests invariant (two paths to same state)
- Doc comment explains WHY this is fitness (silent-corruption risk)
- Uses real `OrderBook`, no mocks
- Lives forever — never delete unless `OrderBook` itself removed

### Wrong place / right place

```rust
// bad — single-input regression. Wrong place.
#[test]
fn parses_specific_btc_usd_msg() {
    let raw = r#"{"type":"match","sequence":12345,...}"#;
    assert!(serde_json::from_str::<CoinbaseMsg>(raw).is_ok());
}
// → belongs inline as #[cfg(test)] mod tests in coinbase.rs, or delete

// good — architectural invariant. Right place.
proptest! {
    #[test]
    fn money_conserved_in_internal_transfer(
        accts in arb_accounts(),
        transfers in prop::collection::vec(arb_transfer(), 0..50),
    ) {
        let total_before: u64 = accts.iter().map(|a| a.balance).sum();
        let mut state = AccountState::from(accts);
        for t in &transfers {
            let _ = state.apply_transfer(t);  // some may fail; that's fine
        }
        let total_after: u64 = state.accounts().iter().map(|a| a.balance).sum();
        prop_assert_eq!(total_before, total_after, "internal transfers must conserve money");
    }
}
```
