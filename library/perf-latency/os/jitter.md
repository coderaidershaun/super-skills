# Jitter

Where operating system and hardware jitter comes from, and how to judge latency by its tail.

Rust: read `perf-latency/os/jitter-code.md`, section `Rust forms`.

## Symptom

- p99 or max is many times the median. Mean looks fine.
- Spikes of microseconds on a hotpath that takes tens of nanoseconds.
- Profiler or flame graph shows no hot spot, but the tail is bad.
- Latency is good in a benchmark and bad on the live host.

## Confirm

Method for every number: `perf-latency/measure.md`.

- [ ] Record every sample. Report p50, p99, p99.9 and max. Never the mean.
- [ ] Classify the spike. Then read the file for its cause (See also).

| Spike pattern | Likely cause |
| --- | --- |
| Periodic, every 1–10 ms | Scheduling tick, RCU callback, timer IRQ |
| Random, multi-µs, any time | IRQ, NMI, context switch |
| First touch, after array growth, after idle period | Page fault |
| Steady, on random reads of large state | TLB miss. Proof: dTLB miss count |
| Rare, hundreds of µs, no other cause | THP merge |
| Pauses that follow allocation rate, in a garbage-collected runtime | Garbage collector: read `perf-latency/memory/zero-alloc.md` |

- [ ] Count events of the hotpath thread over one run. Live run must add 0 of each:
  - Context switches: `voluntary_ctxt_switches` and `nonvoluntary_ctxt_switches` in `/proc/<pid>/task/<tid>/status`, before and after.
  - Minor and major page faults: perf software events, read per window: `perf-latency/measurement/counters.md`.
- [ ] Do not apply a fix for a cause you did not confirm.

## Rules

- [ ] Split hotpath from slow path first. Hotpath = stimulus to reaction (packet in, order out). Slow path = logging, telemetry, disk, config, connections.
- [ ] Hotpath does not enter the kernel, allocate, lock, or do I/O:
  - No syscall: no file or socket call, sleep, or yield (= `sched_yield`). Poll with a spin-loop hint.
  - No print to stdout or stderr. Each takes the stdout lock, formats, and can call `write`.
  - No mutex, read-write lock, condition variable, blocking channel receive.
  - No new heap box, new string, string formatting, collect into a new array, push past capacity.
  - No reference-counted shared pointer in hotpath code. Each copy or drop is an atomic read-modify-write on a shared line and a possible free.
- [ ] Enforce the list in a hotpath module of its own, with a lint that bans these calls and fails the build.
- [ ] A shared-pointer handle made at start, only dereferenced on hotpath, is fine.
- [ ] Send events to slow path through SPSC ring buffer. Push fixed-size struct. IF ring is full, THEN drop event and count drop.
- [ ] Run slow path on another physical core. Its work evicts hotpath data from L1.
- [ ] Never take live latency numbers with sampling profiler (`perf record`, `samply`). Each sample = interrupt + L1 eviction. Use them offline, on copy of system.
- [ ] No trace span on hotpath fn. Each enter and exit = call + often timestamp read.
- [ ] No OS clock read on hotpath. Read the TSC counter. Convert and build histogram on slow path.
- [ ] IF probe costs as much as code it times, THEN result is probe cost.
- [ ] Fix design first. Top optimization level and LTO cannot remove context switch or page fault.

## Numbers

Typical figures. Measure on your own hardware.

| Event | Cost |
| --- | --- |
| Main memory read (L3 miss) | about 60 to 100 ns |
| Syscall | hundreds to thousands of ns |
| Context switch, overhead | 500–1000 ns |
| Cache refill of a dozen variables after switch | over 1 µs |
| Minor page fault | thousands to tens of thousands of ns |
| Major page fault (disk read) | can reach tens of ms |
| Clock read through vDSO | dozens to hundreds of instructions |

## Traps

- [ ] A monotonic OS clock read on Linux = `clock_gettime(CLOCK_MONOTONIC)` through vDSO: no kernel entry, but many instructions. IF clock source has no vDSO support, THEN each call is a syscall.
- [ ] Context switch cost is mostly cache refill, not register save. Perfect hotpath code on a shared core still pays it.

## See also

- IF cause is tick, RCU, IRQ, NMI or context switch, THEN read `perf-latency/os/cpu-isolation.md`.
- IF cause is page fault, TLB miss or THP, THEN read `perf-latency/os/huge-pages.md`.
- IF you build bridge to slow path, THEN read `perf-latency/threads/ring-buffers.md`.
- IF hotpath logs, THEN read `perf-latency/measurement/logging.md`.
- IF hotpath allocates, THEN read `perf-latency/memory/zero-alloc.md`.
