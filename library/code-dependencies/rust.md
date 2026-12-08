# External Libraries: Rust

Rust form of rules of `code-dependencies/SKILL.md`, under same heading. Apply each time a crate enters `Cargo.toml`.

## Iron rule

Registry = crates.io. Docs = docs.rs. Wrap external errors as variants with `#[from]` via thiserror.

## Step 1 — real package

```bash
cargo info <crate>   # Cargo 1.82+. Shows repository, latest version, features
```

## Step 2 — find latest stable

```bash
cargo info <crate>
# or, without Cargo 1.82+ (crates.io refuses requests with no user agent):
curl -s -A 'dependency-check' https://crates.io/api/v1/crates/<crate> | jq -r '.crate.max_stable_version'
```

- **Match MSRV.** Read `rust-version` in `Cargo.toml` and `rust-toolchain.toml` first. IF crate's MSRV > project MSRV, THEN pick older release or ask user to bump toolchain.
- **Caret is default:** `"1.4"` = `^1.4`. Never `"*"`.
- **`cargo add` never picks yanked version.** Hand-written version: check it on crates.io.

## Step 3 — features

```toml
# bad — pulls every default feature: TLS backend, HTTP/2, charset...
reqwest = "0.12"

# good — only what code calls
reqwest = { version = "0.12", default-features = false, features = ["rustls-tls", "json"] }
```

- **`default-features = false`** unless code uses every default.
- **IF crate has `std` feature in defaults, THEN** add `std` back after `default-features = false`, unless crate is `no_std`.
- **One TLS backend per build.** `rustls-tls` XOR `native-tls`. Two = two TLS stacks linked.
- **Async runtime:** `tokio` features with `tokio` runtime. No mix.
- **`derive` feature opt-in.** `serde = { version = "1", features = ["derive"] }`. IF no `#[derive(Serialize)]`, THEN skip it.
- **`tokio` `full` feature = every runtime feature.** List actual ones: `["rt-multi-thread", "macros", "net"]`.

Find feature list: `cargo info <crate>`, or `https://docs.rs/crate/<crate>/<version>/features`.

## Step 4 — unfamiliar crate: make sure of API

**Familiar bar:** used crate at this major version in same project, or `serde`, `tokio`, `anyhow`, `thiserror`, `clap`, `reqwest`.

- Docs: `https://docs.rs/<crate>/<version>/<crate>/`.
- Smallest example: throwaway `cargo new` outside repo.

## Add command

```bash
cargo add <crate>@<version> --no-default-features --features <f1>,<f2>
cargo add --dev <crate>@<version> ...     # tests only
cargo add --build <crate>@<version> ...   # build script
```

`cargo add` writes `Cargo.toml` correctly. Hand-edit only for workspace inheritance.

## Workspace

```toml
# workspace Cargo.toml
[workspace.dependencies]
serde = { version = "1.0.215", features = ["derive"] }

# member Cargo.toml
[dependencies]
serde = { workspace = true }
```

## Forbidden — fix on sight

- **`git = "..."` dep w/o `rev`.** Pin `rev = "<sha>"` or use crates.io.
- **Unused crate.** IF `cargo machete` is installed, THEN run it before commit.

## Checklist before commit

- [ ] MSRV compatible w/ `rust-version` / `rust-toolchain.toml`
- [ ] `default-features = false` unless every default used
- [ ] `[workspace.dependencies]` used in multi-crate repos
- [ ] Test-only crates in `[dev-dependencies]`
- [ ] `cargo build` + `cargo test` green after add

IF any fail, THEN fix before push.
