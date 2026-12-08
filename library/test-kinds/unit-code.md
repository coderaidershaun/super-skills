# Unit Tests: Rust

Rules: `test-kinds/unit.md`. Shared Rust rules: `test-kinds/rust.md`.

## Where unit tests live

**Inline. Next to code.** `#[cfg(test)] mod tests { ... }` at bottom of `.rs` file.

```rust
// src/orderbook.rs
pub fn parse_price(s: &str) -> Result<Price, ParseError> { ... }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_integer() {
        assert_eq!(parse_price("42").unwrap(), Price(4200));
    }
}
```

## What to unit test

No:
- Anything with `tokio::time::sleep` or wall clock → integration

## No mocks

IF you use `mockall`, `mockito`, or hand-rolled fake, THEN you unit-test what belongs in contract or integration test.

```rust
// bad — mocked DB in unit test. Wrong layer.
#[test]
fn updates_user_balance() {
    let mock_db = MockDb::new();
    mock_db.expect_update().returning(|_| Ok(()));
    let svc = UserService::new(mock_db);
    svc.credit(UserId(1), 100).unwrap();
}

// good — pure fn, no collaborators
#[test]
fn balance_after_credit() {
    let acct = Account::new(0);
    let after = acct.credit(100);
    assert_eq!(after.balance(), 100);
}
// (DB roundtrip → tests/integration/db_credit.rs)
```

## Promotion criteria — to fitness function

IF ALL true, THEN move to `tests/fitness/<name>.rs`:

- Tests invariant with large input space (good `proptest` candidate)

Canonical example: TDD for `orderbook::apply_update`.

```rust
// during TDD: src/orderbook.rs
#[cfg(test)]
mod tests {
    #[test]
    fn applies_single_update() {
        let mut book = OrderBook::from_snapshot(&snap);
        book.apply(&update);
        assert_eq!(book.bid(0).price, expected);
    }
}

// after TDD green + invariant identified: tests/fitness/orderbook_reconstruction.rs
// (proptest version. inline tests deleted.)
```

## End-to-end example

```rust
// === during TDD ===
// src/parser.rs
pub fn parse_iso8601(s: &str) -> Result<DateTime<Utc>, ParseError> { ... }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn rfc3339_basic() { ... }
    #[test] fn rejects_garbage() { ... }
    #[test] fn handles_offset() { ... }
}

// === after TDD green + integration coverage exists ===
// tests/integration/coinbase_ws_feed.rs already exercises parse_iso8601
//   on real WS messages with weird timestamps.
// → DELETE inline tests. Module load-bearing-tested via integration.

// src/parser.rs (no #[cfg(test)] block any more)
pub fn parse_iso8601(s: &str) -> Result<DateTime<Utc>, ParseError> { ... }
```

## Checklist

- [ ] Test lives `#[cfg(test)] mod tests` inline, NOT `tests/unit/`
- [ ] `unwrap()` only inside test bodies (fine here, `#[cfg(test)]`-scoped)
