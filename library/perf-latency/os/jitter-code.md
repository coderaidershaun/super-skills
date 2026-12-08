# Jitter code

Rust form of `perf-latency/os/jitter.md`: the hotpath ban list as Rust names, the lint set-up that enforces it, and the crates.

## Rust forms

Rust form of the rules of `perf-latency/os/jitter.md`, in its order. Read this section with that file.

Confirm:

- Spike pattern "first touch": also after `Vec` growth.
- Minor and major page faults: `perf-event2` software events, read with `Counter::read()`.

Rules:

- [ ] Hotpath does not enter the kernel, allocate, lock, or do I/O:
  - No syscall: no `std::fs`, `std::net`, `thread::sleep`, `thread::yield_now` (= `sched_yield`). Poll with `std::hint::spin_loop()`.
  - No `println!`, `eprintln!`, `dbg!`. Each takes the stdout lock, formats, and can call `write`.
  - No `Mutex::lock`, `RwLock`, `Condvar`, blocking `mpsc::Receiver::recv`.
  - No `Box::new`, `String`, `format!`, `collect` into new `Vec`, `Vec::push` past capacity.
  - No `Arc` in hotpath crate. Each clone or drop is a locked read-modify-write and a possible free.
- [ ] Enforce the list in a hotpath crate of its own. `clippy.toml`:

  ```toml
  disallowed-types = ["std::sync::Mutex", "std::sync::Arc"]
  disallowed-methods = ["std::time::Instant::now"]
  disallowed-macros = ["std::println"]
  ```

  These only warn. To fail the build, add to that crate's `Cargo.toml`:

  ```toml
  [lints.clippy]
  disallowed_types = "deny"
  disallowed_methods = "deny"
  disallowed_macros = "deny"
  ```

- [ ] An `Arc` handle made at start, only dereferenced on hotpath, is fine. Lint fires on `use`, type, `Arc::new`, `Arc::clone`: put `#![expect(clippy::disallowed_types, reason = "...")]` on the module that builds it. Holders of its wrapper type need no allow. Lint misses `.clone()` on a field.
- [ ] Send events to slow path through SPSC ring buffer (`rtrb`).
- [ ] Never take live latency numbers with `cargo flamegraph` either.
- [ ] No `tracing` span and no `#[instrument]` on hotpath fn.
- [ ] No `Instant::now()` on hotpath. Read counter with `quanta::Clock::raw()`.
- [ ] `opt-level = 3`, LTO and `codegen-units = 1` cannot remove context switch or page fault.

Traps:

- [ ] `Instant::now()` on Linux = `clock_gettime(CLOCK_MONOTONIC)` through vDSO.

### Rust tools

| Item | Use here | Note |
| --- | --- | --- |
| `rtrb` 0.4.1, `default-features = false` | Bridge to slow path | Halves are not `Clone`: one producer, one consumer is a type fact. `push` returns `Err(PushError::Full(event))`. |
| `hdrhistogram` 7.6.0, `default-features = false` | p99, p99.9, max on slow path | `Histogram::<u64>::new_with_bounds(1, 10_000_000_000, 3)` allocates once. `saturating_record` does not. |
| `quanta` 0.13.0, `default-features = false` | Hotpath timestamp | `Clock::new()` calibrates: call once at startup. `raw()` reads TSC with no `unsafe`. |
