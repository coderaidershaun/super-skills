# Code latency: Rust

Rust form of the rules of `perf-latency/SKILL.md`, `perf-latency/setup.md` and `perf-latency/glossary.md`, in their order. Read this file with them in a Rust task.

## Use

- Each topic file names its Rust form in one line under its title: a twin `<topic>-code.md`, or this file. Read that section with the topic.
- Step 5 of `perf-latency/SKILL.md` applies to the listings of a twin: open them only when you write their code.

## Scope

- IF median is in ms, THEN find slow call first: sampling profiler, `tracing` spans, `tokio-console`.

## Router

Rust words of the Router rows of `perf-latency/SKILL.md`:

| You see or ask | Read first |
| --- | --- |
| Spikes in `Box::new`, `Vec::push`, `format!`, or when last `Arc` drops | `perf-latency/memory/zero-alloc.md` |
| Hot loop slower as data grows: linked list, `BTreeMap`, `Box` per entity | `perf-latency/cpu/cache-hierarchy.md` |
| `CachePadded` or `align(64)`? | `perf-latency/cpu/cache-line-layout.md` |
| `dyn Trait`. `likely`? | `perf-latency/cpu/branching.md` |
| Messages through `Mutex<VecDeque>`, `mpsc` or blocking channel. `RwLock` slow | `perf-latency/threads/ring-buffers.md` |
| Which `Ordering`? | `perf-latency/threads/atomics.md` |
| Many readers of state with `Vec`, `String`, `Box` or map | `perf-latency/memory/reclamation.md` |
| Receive waits in `tokio`, `mio`, `epoll` or `std::net` | `perf-latency/network/sockets.md` |
| Time a few-ns function: `Instant::now()` costs more, reads 0, coarse on aarch64 | `perf-latency/measurement/counters.md` |
| `log`, `tracing` or `println!` on hotpath | `perf-latency/measurement/logging.md` |

## Shared files

| File | Read when |
| --- | --- |
| `perf-latency/measure-code.md` | You build timing harness. |
| `perf-latency/crates.md` | You add a crate. |

## Rules for hotpath and measurement

- [ ] Hotpath: no `format!`, `log` or `tracing`.
- [ ] Bridge = SPSC ring buffer (`rtrb`).
- [ ] Measure release builds: `lto = "fat"`, `codegen-units = 1`, `panic = "abort"`.

## Setup

Host:

- Step 4, clock source: IF `hpet` or `acpi_pm`, THEN each `Instant::now()` can be a syscall.

Build:

- Step 1: `[profile.release]`: `lto = "fat"`, `codegen-units = 1`, `panic = "abort"`.
- Step 2: hotpath crate: `clippy.toml` bans plus `[lints.clippy]` at `deny`. Read `perf-latency/os/jitter-code.md`.
- Step 3: pre-push check runs `cargo build`: `cargo check` skips `const` asserts in generic code.
- Step 4: test and debug binaries: counting or `assert_no_alloc` global allocator.

Process start:

- Step 1: top of `main`: `nix::sys::prctl::set_thp_disable(true)`.
- Step 3: `HugePages_Free`: `procfs`.
- Step 4: `quanta::Clock::new()` once. Invariant TSC check: `raw-cpuid`.
- Step 5: pin is first statement of the spawn closure. Send `Result` to parent on `sync_channel(1)`. IF `Err`, THEN exit.
- Step 7: fill each `Vec` once, then `clear()`.
- Step 8: send `Consumer` and each reader handle to its thread over a channel.
- Step 9: spawn slow path thread with its `Consumer`.
- Step 10: on each reader thread: create `HazardPointer`, `ReadHandle`, `Cache`.
- Step 11: open perf counters with `pinned(true)`.
- Step 13: start anchor: `SystemTime::now()` next to bounded probe.
- Step 14: NIC: `socket2` options before `bind`.
- Shutdown: drop `Producer`.

Start-up failures:

| You see | Likely cause |
| --- | --- |
| Thread on housekeeping core, pin "worked" | `core_affinity` returned `false`, or `Err` dropped |
| No isolated core in `get_core_ids()` | It lists current affinity mask only |
| 4 KB pages despite `huge()` | No-op off Linux, or no pages reserved |
| `set_busy_poll` gives `EPERM` | Above `net.core.busy_read`, no `CAP_NET_ADMIN` |

## Glossary

- **happens-before**: a `Release` store read by an `Acquire` load.
- **load buffering**: loom misses it.
- **epoch pin**: `crossbeam_epoch::pin()`.
- **debt slot**: `arc-swap` per-thread slot: a pointer, not a count.
- **sys crate**: crate of raw FFI bindings to one C library.
- **C shim**: the binding generator is `bindgen`.
