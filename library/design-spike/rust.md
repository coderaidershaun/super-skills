# Spike: Rust

Rust form of rules in `design-spike/SKILL.md`.

## Rules

- [ ] Skills for quality do not apply: no tests, no error types, no comments, `unwrap` OK.
- [ ] Make spike with `cargo new` in scratch dir. To use repo code, add it as path dependency: `mycrate = { path = "<repo>/crates/mycrate" }`. Do not add spike to repo workspace.
- [ ] Speed or size question: run `cargo run --release`. Numbers of debug build are wrong by large factor.
