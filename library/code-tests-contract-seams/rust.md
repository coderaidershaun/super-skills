# Contract Seam Tests: Rust

Rust form of rules in `code-tests-contract-seams/SKILL.md`.

## Where contract tests live

```
tests/
└── contract/
    ├── main.rs            # test target `contract`. Only `mod` lines.
    ├── orderbook_to_strategy.rs
    └── strategy_to_risk.rs
```

Cargo gotcha: each `.rs` directly under `tests/` = own test target. Each `tests/<folder>/main.rs` = own test target too. Files beside `main.rs` = modules of that target.

`tests/contract/main.rs`:
```rust
mod orderbook_to_strategy;
mod strategy_to_risk;
```

Run: `cargo test --test contract`.

- [ ] No `tests/contract.rs`. No `tests/contract/mod.rs`. IF both exist, THEN build fails with `error[E0761]`.

## Use real impls. Stub only outside.

- IF you use `mockall` on module that you own, THEN wrong tool. Use real one.

IF you write a contract test and want its shape, THEN read `code-tests-contract-seams/examples.md`: real impls vs mocked impl, and one full test file.

## Pattern: one test per outcome shape

- Happy path (Ok variant)
- Each `Err` variant that seam can return

## Checklist

- [ ] Test lives in `tests/contract/<seam_name>.rs`, with a `mod <seam_name>;` line in `tests/contract/main.rs`
- [ ] One test per outcome shape (Ok + each Err variant + boundary)
- [ ] Test matches expected `Err` explicitly with `matches!` or destructure (per `code-error-writing`)
