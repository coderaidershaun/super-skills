# Atomics

Orderings, fences, compare-and-swap (CAS) loops, data races between threads, and their tests.

Rust: read `perf-latency/threads/atomics-code.md`, section `Rust forms`.

## Symptom

- Lock-free code passes on x86_64, fails or hangs on aarch64 (Graviton, Ampere, Apple M).
- Shared counter or flag costs far more than its instructions: `lock` or `xchg` in assembly, or `bl __aarch64_*` calls.
- Code writes seq_cst "to be safe", or nobody knows which memory ordering fits.
- CAS loop gets slower as cores are added.

## Confirm

Measure as `perf-latency/measure.md` says.

1. Read hot fn assembly for both targets. x86_64 `lock` or `xchg` = read-modify-write or seq_cst store.
2. Time it with a bounded probe. Compare with Numbers.
3. IF CAS throughput falls as cores are added, THEN cause = CAS target line bouncing.
4. Correctness: model checker, undefined-behavior checker, real-thread stress test on aarch64 hardware: QEMU on x86_64 hides its reordering.

## Rules

| Access | Who | Ordering |
| --- | --- | --- |
| Store of flag or index that publishes data | writer | release |
| Load of that flag or index, before data reads | reader | acquire |
| Data fields under that flag | both | relaxed atomics |
| Own index | owner | relaxed |
| Counter, one writer (own padded per-core slot too) | owner | relaxed load, wrapping add of 1, relaxed store: no locked instruction |
| Counter, more than one writer | each | atomic add of 1, relaxed |
| CAS that publishes a node | pusher | success release, failure relaxed |
| CAS, then read of node another core wrote | popper | load, success, failure: acquire |
| Read-modify-write that reads and publishes | any | acq_rel |
| Store to own slot, then load of other thread's slot, both atomic | both | seq_cst fence between, both sides |

Stream handoff on one flag:

CAUTION: Reset the flag with a release store, and make the producer wait for the reset. Else the producer overwrites a payload that the consumer still reads.

1. Producer: spin until an acquire load of the flag gives false. Store payload, relaxed. Store true to the flag, release.
2. Consumer: spin until an acquire load of the flag gives true. Load payload, relaxed. Store false to the flag, release.

- [ ] seq_cst only where several threads must agree on one order of several atomics.
- [ ] Relaxed only when the value gates no other data.
- [ ] Compiler fence = compiler only, 0 instructions. Thread fence = compiler + CPU, and orders only through an atomic that one side stores and the other loads.
- [ ] CAS: weak compare-exchange in own loop. On failure: expected = found value, back off, retry. Not a library update helper with a hidden loop: no place for backoff.
- [ ] Build new state before the loop. Redo link stores inside it.
- [ ] Back off with a spin backoff. Never sleep, yield to the OS, or a backoff that yields, on hotpath.
- [ ] A loop that waits for another thread (CAS retry, flag, ring) calls a spin-loop hint. Exception: a busy-poll loop on an isolated core, SMT off, that must react in fewest cycles can drop it: `pause` costs about 100 cycles on recent Intel. Check on your host.
- [ ] ABA: pool index + 32-bit tag in one 64-bit atomic. Tag + 1 on each change.
- [ ] CAUTION: Make every shared access atomic, or prove exclusive access in a safety comment beside it. A data race (one location, at least one write, at least one non-atomic access, no happens-before) is undefined behavior, even when code discards the value.
- [ ] CAUTION: Do not view one 64-bit atomic as two 32-bit atomics. Racing atomic accesses of different sizes are undefined behavior.

## Numbers

Typical figures. Measure on your own hardware.

| Operation | Cost |
| --- | --- |
| seq_cst store, contended read-modify-write, seq_cst fence | over 100 cycles |
| Relaxed store, one-writer counter | about 1 ns |
| Release fence, seq_cst fence | x86_64: none, `lock or`. aarch64: `dmb ish` |

## Traps

- x86_64 reorders only a load before an earlier store. aarch64 reorders more: wrong orderings fail there.
- Volatile reads and writes: not atomic, no thread order, device registers only. A release fence does not order device memory.
- aarch64 Linux: a read-modify-write can compile to a call to a `__aarch64_*` helper. A build for a CPU with LSE inlines it, and the binary then needs LSE. Check on your host.

## Code

In `perf-latency/threads/atomics-code.md`: model checker shim, lock-free stack (CAS loop), model test shape.

## See also

- IF you pass messages or share state between cores, THEN read `perf-latency/threads/ring-buffers.md`.
- IF lock-free nodes get freed, THEN read `perf-latency/memory/reclamation.md`.
- IF cores write nearby atomics, THEN read `perf-latency/cpu/cache-line-layout.md`.
