# BDD: Rust

Rust form of rules in `test-bdd-kit/SKILL.md`.

- [ ] Acceptance test lives in folder of its test kind: `tests/contract/` or `tests/integration/`, with `mod` line in its `main.rs`. It drives public API of crate, or binary through `assert_cmd`.
- [ ] One `#[test]` per scenario. Name = scenario in snake case: `order_with_unknown_symbol_is_refused`.
- [ ] Given, When, Then = small helper functions in test file: `given_best_ask(…)`, `when_trader_buys(…)`, `then_rejected_with(…)`. Body of test reads as scenario.
- [ ] Example table = array of rows + one loop. Assert message names row.
- [ ] IF repo already uses crate `cucumber`, THEN put scenarios in `.feature` files with it. ELSE do not add it.

```rust
#[test]
fn order_with_unknown_symbol_is_refused() {
    let exchange = given_exchange_lists(&["BTC-USD"]);
    let reply = when_trader_buys(&exchange, "DOGE-USD", 1.0);
    then_refused_with(&reply, "unknown_symbol");
    assert!(exchange.sent_orders().is_empty(), "no order is sent to exchange");
}
```
