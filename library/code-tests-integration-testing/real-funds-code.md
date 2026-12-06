# Real funds protocol: Rust

Rules, protocol and checklist: `code-tests-integration-testing/real-funds.md`.

## Code requirements

1. Mark the test `#[ignore]` so that the default `cargo test` skips it:
   ```rust
   #[test]
   #[ignore = "real funds — requires REX_REAL_FUNDS env var + human runbook"]
   fn places_real_buy_then_cancels() { ... }
   ```

2. Gate the test with an env var that needs an explicit acknowledgment:
   ```rust
   fn require_real_funds_ack() {
       let ack = std::env::var("REX_REAL_FUNDS").unwrap_or_default();
       assert_eq!(
           ack, "yes-i-acknowledge-the-risk",
           "real funds tests require REX_REAL_FUNDS=yes-i-acknowledge-the-risk"
       );
   }

   #[test]
   #[ignore = "real funds"]
   fn places_real_buy_then_cancels() {
       require_real_funds_ack();
       // ...
   }
   ```

3. To run the test, give the explicit `--ignored` flag and a filter:
   ```sh
   REX_REAL_FUNDS=yes-i-acknowledge-the-risk \
     REX_PROD_API=true \
     cargo test --test integration -- --ignored places_real_buy
   ```

## Runbook requirement (`tests/integration/README.md`)

Every real-funds test MUST have a runbook section. Template:

````markdown
## `places_real_buy_then_cancels` — real-funds runbook

### Preconditions
- [ ] Account has ≥ $20 USDC available
- [ ] Market is open (not maintenance window)
- [ ] No other active orders on this account
- [ ] Recent `cargo test --test integration -- coinbase_ws_feed` was green
- [ ] Kill switch script ready: `scripts/cancel_all.sh`

### Dry-run first
```sh
REX_PROD_API=true \
  cargo test --test integration -- places_real_buy_then_cancels_DRYRUN
```
Expect: order constructed but not submitted. Logs show "would submit: ...".

### Real run
```sh
REX_REAL_FUNDS=yes-i-acknowledge-the-risk \
  REX_PROD_API=true \
  cargo test --test integration -- --ignored places_real_buy_then_cancels
```

### Expected outcome
- Order placed for $5 worth at 5% below mid (won't fill)
- Wait 2s
- Cancel order
- Test asserts: order_id in cancel response matches placed order_id
- Account balance unchanged (within fee tolerance)

### Verify manually
- [ ] Coinbase web UI → Orders → confirm placed + canceled
- [ ] Account balance returned to within ±$0.10 of pre-test

### Kill switch
If test hangs or behaves oddly:
```sh
scripts/cancel_all.sh coinbase
```
Cancels all open orders on the configured account.

### Rollback
If order partially filled despite price guard:
- Place opposite-side market order for filled qty
- Document incident in `docs/incidents/`
````

## Real-funds checklist

- [ ] The `#[ignore = "real funds"]` attribute is present.
- [ ] The test body starts with a `require_real_funds_ack()` call.
