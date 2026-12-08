# Measure: code

Read when you build the timing harness that `perf-latency/measure.md` asks for: a harness that times each event and does not change its latency.

## Rust forms

Rust form of the rules of `perf-latency/measure.md`, in its order. Read this section with that file.

Not on measured path:

- [ ] OS clock read = `Instant::now()`.
- [ ] String formatting, debug format, log or trace call = `format!`, `{:?}`, `log`, `tracing`.
- [ ] Print = `println!`.
- [ ] Push onto a growing array = growing `Vec::push`.

Check measurement itself:

- [ ] IF delta near 0, THEN `black_box` input, and output before end probe.

Benchmark faster, production p99 same:

- [ ] `criterion` and `divan` time a warm loop: hot caches, trained predictor, no interrupt. They report a typical value, not the tail.

## Where the Rust is

Method: `perf-latency/measure.md`, section `Harness method`. Each step has real Rust in another file:

| Step | Rust |
| --- | --- |
| 1. Pin | Pin as `perf-latency/os/cpu-isolation.md` says: `nix` `sched_setaffinity` |
| 1. Clock, probe, probe cost | Listing `Bounded and unfenced TSC probe, x86_64` in `perf-latency/measurement/counters-code.md` |
| 1. Quiet core | Listing `Gap scan` in `perf-latency/os/cpu-isolation-code.md` |
| 1 to 4. Ring, slow path, anchors | Listing `Event block and hand-off to a pinned slow path` in `perf-latency/measurement/logging-code.md` |
| 5. Percentiles | Listing `Percentiles from tick pairs` in the same file |

## Linux x86_64 calls

- Pin: `nix` `sched_setaffinity`, as `perf-latency/os/cpu-isolation.md` says. Core id from config or `/sys/devices/system/cpu/isolated`. IF it returns `Err`, THEN start fails.
- Clock: `quanta::Clock::new()`, `clock.raw()` (0.13.0). `raw()` has no `#[inline]`: build with LTO.
- Invariant TSC: `raw_cpuid::CpuId::new().get_advanced_power_mgmt_info()` → `has_invariant_tsc()` (11.6.0). `None` = not invariant.
- Quiet core: `scan_for_noise(&clock, Duration::from_secs(10), threshold_nanos)`.
- Probe: `lfence(); clock.raw(); lfence()`. `lfence()` = `#[inline(always)]` fn with `unsafe { core::arch::x86_64::_mm_lfence() }`. SAFETY: sse2 is x86_64 baseline.
- Ring: `rtrb::RingBuffer::new(n)` (0.4.1). `push` → `Err(PushError::Full(_))`. Drain: `read_chunk(slots())`, `commit_all()`, `is_abandoned()`.
- Percentiles: `hdrhistogram::Histogram::<u64>::new_with_bounds(1, 10_000_000_000, 3)` (7.6.0): 1 ns to 10 s, so a major page fault still records. `saturating_record`, `value_at_quantile`.
- Hardware counters, IF needed: open them on the measured thread, in step 1. Listing `Counter snapshot for IPC and L1D misses, Linux x86_64` in `perf-latency/measurement/counters-code.md`.
- Slow path: IF no archive is needed, THEN convert with `clock.delta_as_nanos(start, end)`, probe cost too.
- aarch64 Linux counters: `Group::read()` per batch. `read_user()` is x86 only.
