# Tests: Rust

Rust form of rules in `test-kinds/SKILL.md`. Rust form of each kind: `test-kinds/unit-code.md`, `test-kinds/contract-code.md`, `test-kinds/integration-code.md`, `test-kinds/fitness-code.md`.

## One test target per kind folder

```
tests/
├── contract/
│   ├── main.rs            # test target `contract`. Only `mod` lines.
│   └── orderbook_to_strategy.rs
├── integration/
│   ├── main.rs            # test target `integration`. Only `mod` lines.
│   └── coinbase_ws_feed.rs
└── fitness/
    ├── main.rs            # test target `fitness`. Only `mod` lines.
    └── orderbook_reconstruction.rs
```

Cargo gotcha: each `.rs` directly under `tests/` = own test target. Each `tests/<folder>/main.rs` = own test target too. Files beside `main.rs` = modules of that target.

Run one kind: `cargo test --test contract`, `cargo test --test integration`, `cargo test --test fitness`.

- [ ] No `tests/<kind>.rs`. No `tests/<kind>/mod.rs`. IF both exist, THEN build fails with `error[E0761]`.
- [ ] Each test file has a `mod <name>;` line in `tests/<kind>/main.rs`.

## Stand-ins

- Mock libraries (`mockall`, `mockito`) or a hand-rolled fake on a module that you own = wrong tool. Use real one.
- Stand-in at system boundary = coarse test adapter behind trait, in contract or integration test.

## Errors

- [ ] Test matches expected `Err` explicitly with `matches!` or destructure.
- [ ] `unwrap()` only inside test bodies (fine there, `#[cfg(test)]`-scoped).
