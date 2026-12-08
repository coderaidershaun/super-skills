# Real funds protocol: Rust

Rules, protocol and checklist: `test-kinds/real-funds.md`.

## Code requirements

1. Mark the test `#[ignore]` so that the default `cargo test` skips it:
   ```rust
   #[test]
   #[ignore = "real funds — requires REAL_FUNDS env var + human runbook"]
   fn places_real_buy_then_cancels() { ... }
   ```

2. Gate the test with an env var that needs an explicit acknowledgment:
   ```rust
   fn require_real_funds_ack() {
       let ack = std::env::var("REAL_FUNDS").unwrap_or_default();
       assert_eq!(
           ack, "yes-i-acknowledge-the-risk",
           "real funds tests require REAL_FUNDS=yes-i-acknowledge-the-risk"
       );
   }

   #[test]
   #[ignore = "real funds"]
   fn places_real_buy_then_cancels() {
       require_real_funds_ack();
       // ...
   }
   ```

3. To run the test, give `--ignored`, `--exact`, and full name of one test (module path + name):
   ```sh
   REAL_FUNDS=yes-i-acknowledge-the-risk \
     PROD_API=true \
     cargo test --test integration -- --ignored --exact coinbase_orders::places_real_buy_then_cancels
   ```

## Runbook commands (`tests/integration/README.md`)

Runbook template: `test-kinds/real-funds.md`. Rust commands for it:

| Runbook step | Command |
| --- | --- |
| Feed check is green | `cargo test --test integration -- coinbase_ws_feed` |
| Dry-run | `PROD_API=true cargo test --test integration -- --exact coinbase_orders::places_real_buy_then_cancels_dryrun` |
| Real run | Command of code requirement 3. |

## Real-funds checklist

- [ ] The `#[ignore = "real funds"]` attribute is present.
- [ ] The test body starts with a `require_real_funds_ack()` call.
- [ ] Each run command has `--exact` and full test name.
