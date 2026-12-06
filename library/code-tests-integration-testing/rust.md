# Integration Tests: Rust

Rust form of rules in `code-tests-integration-testing/SKILL.md`.

## Where integration tests live

```
tests/
└── integration/
    ├── main.rs            # test target `integration`. Only `mod` lines.
    ├── README.md          # ← real-funds runbooks live here
    ├── coinbase_ws_feed.rs
    ├── kraken_rest.rs
    └── postgres_roundtrip.rs
```

Cargo gotcha: each `.rs` directly under `tests/` = own test target. Each `tests/<folder>/main.rs` = own test target too. Files beside `main.rs` = modules of that target.

`tests/integration/main.rs`:
```rust
mod coinbase_ws_feed;
mod kraken_rest;
mod postgres_roundtrip;
```

Run: `cargo test --test integration`.

- [ ] No `tests/integration.rs`. No `tests/integration/mod.rs`. IF both exist, THEN build fails with `error[E0761]`.

## In scope — what you MUST test

- Number precision (f64 vs Decimal across wire)

## Sandbox by default. Prod = explicit gate.

- Default `cargo test --test integration` hits sandbox / mock-server / paper-trade endpoints.

## Example

IF you write an integration test and want its shape, THEN read `code-tests-integration-testing/examples.md`: sandbox WebSocket reconnect test + forward-compat deserialization test.

## Checklist

- [ ] Test lives in `tests/integration/<source>.rs`, with a `mod <source>;` line in `tests/integration/main.rs`
