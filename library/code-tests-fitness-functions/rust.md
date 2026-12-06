# Fitness Function Tests: Rust

Rust form of rules in `code-tests-fitness-functions/SKILL.md`.

## Where fitness tests live

```
tests/
└── fitness/
    ├── main.rs            # test target `fitness`. Only `mod` lines.
    ├── orderbook_reconstruction.rs
    ├── money_conservation.rs
    └── api_backward_compat.rs
```

Cargo gotcha: each `.rs` directly under `tests/` = own test target. Each `tests/<folder>/main.rs` = own test target too. Files beside `main.rs` = modules of that target.

`tests/fitness/main.rs`:
```rust
mod api_backward_compat;
mod money_conservation;
mod orderbook_reconstruction;
```

Run: `cargo test --test fitness`.

- [ ] No `tests/fitness.rs`. No `tests/fitness/mod.rs`. IF both exist, THEN build fails with `error[E0761]`.

## Tool: `proptest`

IF input space large, THEN use property-based testing. `proptest` generates inputs. Shrinks failures to minimum reproducer. Deterministic given inputs: proptest needs determinism.

```toml
# Cargo.toml
[dev-dependencies]
proptest = "1"
```

## Example tests

IF you write a `proptest!` fitness test, or are not sure a test belongs in fitness, THEN read `code-tests-fitness-functions/examples.md`. It holds anchor test (orderbook reconstruction) and wrong place / right place.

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
