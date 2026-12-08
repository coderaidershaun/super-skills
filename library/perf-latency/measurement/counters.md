# Counters

Read time and hardware performance counters on a hotpath at low cost.

Rust: read `perf-latency/measurement/counters-code.md`, section `Rust forms`.

## Symptom

- An OS clock read around a path of a few ns costs more than the work.
- Duration reads 0, same value each time, or end before start.
- Region is slow, cause unknown: memory, branches, pipeline?
- aarch64 or M1 numbers differ from x86_64.

## Confirm

- [ ] Function of a few ns: bench it first with a benchmark harness: a warm-loop average, never the tail. Then probe it in place.
- [ ] Time an empty region with your probe. IF probe cost > 1/10 of work, THEN time a batch of N calls and divide.
- [ ] Chain each output of a batch into the next input: independent calls overlap and give throughput, not latency. Vary inputs, or predictor and caches learn one.
- [ ] IF you build the timing harness, THEN read `perf-latency/measure.md`, section `Harness method`.

## Rules

Time:

- [ ] Read the TSC. Calibrate the clock once at start.
- [ ] At start, fail IF TSC is not invariant (CPUID).
- [ ] Bounded probe, x86_64: `lfence`, TSC read, `lfence`. Leading fence: earlier work completes first. Trailing: later work waits.
- [ ] Never fence with `cpuid` or a seq_cst fence (`mfence`, no order point for `rdtsc`).
- [ ] Unfenced probe (bare TSC read) only around tight vectorizable loops: fences stop vectorization. Delta is valid over the whole loop, not per iteration.
- [ ] Pass input and output of work through an optimizer barrier: fences do not hold register math.
- [ ] Probe always inlined, few live values across it: spills add stores. Pass work as a generic closure, not through dynamic dispatch.
- [ ] Store raw tick pairs on hotpath, convert on slow path.
- [ ] Subtract with a checked subtraction. IF end < start, THEN thread moved core: pin it.
- [ ] Release build with full LTO.

Hardware counters:

- [ ] Open on the measured thread, since it counts only the calling thread.
- [ ] Read in user space with `rdpmc`, all reads inside one `lfence` pair.
- [ ] Pinned counter: no time-sharing. IF a read gives no count, THEN error.
- [ ] Several counters as one snapshot: a group read. One syscall: per batch only.
- [ ] Events: CPU cycles, instructions, branch misses, L1D read misses. TLB: dTLB read misses.
- [ ] IPC = Δ instructions / Δ cycles. IF cycles up, IPC < 1.0 AND L1D misses up, THEN eviction. Polluters: slow path, SMT sibling, other thread, DDIO.
- [ ] Faults, switches: software events. No user-space read for these: a read syscall, per window.
- [ ] Default: user mode only (`exclude_kernel`, `exclude_hv`).

CAUTION: Do not run a sampling profiler (`perf record`, `samply`) on isolated production cores. Its interrupts add the jitter that you hunt.

## Numbers

Typical figures. Measure on your own hardware.

| Item | Cost |
| --- | --- |
| OS clock read (vDSO) | 15 to over 50 ns. M1: about 18 ns |
| `lfence; rdtsc; lfence`, `rdpmc` | tens of cycles: measure probe cost, subtract it |
| `cpuid` | over 200 cycles. In a VM: a VM exit, thousands |
| `isb; mrs cntvct_el0; isb`, M1 | about 19.7 ns |
| `CNTVCT_EL0` tick, M1 | 41.67 ns (24 MHz) |
| Peak IPC, server core | 4 to 6 |

## Traps

- `rdtscp` raises SIGILL without RDTSCP, and does not stop later instructions: add trailing `lfence`.
- `lfence` does not drain stores. IF region ends in stores that must be visible, THEN `mfence; lfence` before end read. AMD: `lfence` orders `rdtsc` only IF it is dispatch-serializing: Linux sets that, a hypervisor can leave it off. Check on your host.
- TSC ticks at a fixed rate, not core clock: use the cycles counter for cycles.
- `EACCES` from `perf_event_open`: `kernel.perf_event_paranoid` > 2 and no `CAP_PERFMON`.
- User `rdpmc`: `/sys/bus/event_source/devices/cpu/rdpmc` 1 (default) = processes with a mapped event, 2 = all, 0 = off.
- aarch64: no TSC. `CNTVCT_EL0` ticks at `CNTFRQ_EL0`: 1 GHz from Armv8.6-A, 24 MHz on M1. There a sub-10 ns path reads 0 or 1 tick: time a batch, or count cycles. `CNTVCTSS_EL0` (Armv8.6-A) needs no `isb`.
- macOS: no `perf_event_open`, no pinning: development numbers only.

## Code

In `perf-latency/measurement/counters-code.md`: TSC probe (x86_64), ordered `CNTVCT_EL0` read (aarch64), counter snapshot for IPC and L1D misses.

## See also

- IF you keep samples or report percentiles, THEN read `perf-latency/measurement/logging.md`.
- IF IPC is low and L1D misses rise, THEN read `perf-latency/cpu/cache-hierarchy.md`.
- IF an empty region spikes, THEN run listing `Gap scan` in `perf-latency/os/cpu-isolation-code.md`.
