---
name: perf-latency
description: >
  Reference for hotpath latency of nanoseconds to tens of microseconds, on a
  Linux host you control: measure, then cause, proof, fix and numbers for
  jitter, caches, allocation, atomics, queues, network and timing. Not for
  millisecond services.
when_to_use: >
  Use when a hotpath has a latency problem: "p99", "tail latency", "jitter",
  "lock-free", "false sharing", "kernel bypass", "busy poll", "time this
  function".
metadata:
  kind: reference
  category: performance
  claims:
    touches: [threads, allocation]
    quality: [latency]
  placement: full
  scope: { writes_code: [true], latency_scale: [ns_us] }
  not_when: "A hot path measured in milliseconds, or one on a host you do not control."
  intents:
    - fix tail latency of a hot path
    - find the cause of jitter
    - time a function of a few nanoseconds
  max_topics: 2
  files:
    - { path: rust.md, role: language, language: rust }
    - { path: cpu/branching.md, role: topic }
    - { path: cpu/branching-code.md, role: code, language: rust }
    - { path: cpu/cache-hierarchy.md, role: topic }
    - { path: cpu/cache-hierarchy-code.md, role: code, language: rust }
    - { path: cpu/cache-line-layout.md, role: topic }
    - { path: cpu/cache-line-layout-code.md, role: code, language: rust }
    - { path: crates.md, role: language, language: rust }
    - { path: glossary.md, role: topic }
    - { path: measure.md, role: topic, when: "you measure the hot path" }
    - { path: measure-code.md, role: code, language: rust }
    - { path: measurement/counters.md, role: topic }
    - { path: measurement/counters-code.md, role: code, language: rust }
    - { path: measurement/logging.md, role: topic }
    - { path: measurement/logging-code.md, role: code, language: rust }
    - { path: memory/reclamation.md, role: topic }
    - { path: memory/reclamation-code.md, role: code, language: rust }
    - { path: memory/zero-alloc.md, role: topic }
    - { path: memory/zero-alloc-code.md, role: code, language: rust }
    - { path: network/kernel-bypass.md, role: topic }
    - { path: network/kernel-bypass-code.md, role: code, language: rust }
    - { path: network/sockets.md, role: topic }
    - { path: network/sockets-code.md, role: code, language: rust }
    - { path: os/cpu-isolation.md, role: topic }
    - { path: os/cpu-isolation-code.md, role: code, language: rust }
    - { path: os/huge-pages.md, role: topic }
    - { path: os/huge-pages-code.md, role: code, language: rust }
    - { path: os/jitter.md, role: topic }
    - { path: os/jitter-code.md, role: code, language: rust }
    - { path: setup.md, role: topic }
    - { path: threads/atomics.md, role: topic }
    - { path: threads/atomics-code.md, role: code, language: rust }
    - { path: threads/ring-buffers.md, role: topic }
    - { path: threads/ring-buffers-code.md, role: code, language: rust }
---

# Code latency

Routes one hotpath latency problem to its topic file.

Rust: read `perf-latency/rust.md`.

## Scope

- For: hotpath work of ns to tens of µs, on a Linux host you control.
- IF median is in ms, or p99 is in ms from a database, RPC or web call, THEN stop: this skill does not apply. Find slow call first: sampling profiler, trace spans.
- A µs hotpath with rare ms spikes is in scope.

## Use

1. Measure first: read `perf-latency/measure.md` up to `## Check measurement itself`. Read rest IF numbers look wrong or a row sends you there.
2. Match one Router row. Read its first file.
3. Read its second file only IF first file sends you there or does not answer. Max 2 topic files.
4. Fix only a cause that `## Confirm` of topic file proved.
5. Open a `-code.md` file only when you write its code.

## Router

| You see or ask | Read first | Then |
| --- | --- | --- |
| Spike pattern not known yet: p99 or max many times median. Good in benchmark, bad on live host. | `perf-latency/os/jitter.md` | `perf-latency/os/cpu-isolation.md` |
| Known pattern on pinned thread: spikes every 1–10 ms, random multi-µs, or after quiet period. How to pin? | `perf-latency/os/cpu-isolation.md` | `perf-latency/os/huge-pages.md` |
| First events slow (warm-up). Spike on first touch of new memory. Rare stall of hundreds of µs. | `perf-latency/os/huge-pages.md` | `perf-latency/memory/zero-alloc.md` |
| Random reads of large table stall, high dTLB misses. | `perf-latency/os/huge-pages.md` | `perf-latency/cpu/cache-hierarchy.md` |
| Spikes in heap allocation, array push, string formatting, or when last shared pointer drops. Does hotpath allocate? | `perf-latency/memory/zero-alloc.md` | `perf-latency/os/huge-pages.md` |
| Hot loop slower as data grows, IPC below 1.0. Linked list, tree map, heap node per entity, hash lookup. | `perf-latency/cpu/cache-hierarchy.md` | `perf-latency/os/huge-pages.md` |
| Two threads each write own variable, both slower. Hot struct over 64 bytes. Pad or align to a cache line? | `perf-latency/cpu/cache-line-layout.md` | `perf-latency/threads/atomics.md` |
| Slow on real data, fast on test data, high `branch-misses`. Dynamic dispatch. Make `if` branchless? Likely hint? | `perf-latency/cpu/branching.md` | `perf-latency/cpu/cache-hierarchy.md` |
| Messages through a locked queue or blocking channel. One writer, many readers of numbers and flags: torn read (half old, half new), or read-write lock slow. | `perf-latency/threads/ring-buffers.md` | `perf-latency/threads/atomics.md` |
| Lock-free code fails on aarch64 only (Graviton, Ampere, Apple M). Which memory ordering? CAS loop slows with more cores. | `perf-latency/threads/atomics.md` | `perf-latency/threads/ring-buffers.md` |
| Lock-free stack corrupt after CAS succeeds. Reader reads freed node. Many readers of state that holds a pointer: array, string, heap box or map. | `perf-latency/memory/reclamation.md` | `perf-latency/threads/atomics.md` |
| Receive waits in an async runtime, `epoll` or blocking socket call: µs per packet, slow after quiet gap. | `perf-latency/network/sockets.md` | `perf-latency/os/cpu-isolation.md` |
| Move feed to DPDK, AF_XDP, `ef_vi` or OpenOnload? Bypass sends corrupt frames. | `perf-latency/network/kernel-bypass.md` | `perf-latency/network/sockets.md` |
| Cause unknown, or no row fits: cache, branch, kernel or allocation? | `perf-latency/measure.md` | `perf-latency/measurement/counters.md` |
| Time a few-ns function: OS clock read costs more, reads 0, coarse on aarch64. | `perf-latency/measurement/counters.md` | `perf-latency/measurement/logging.md` |
| p99 rises with logging on. Log, trace or print call on hotpath. Keep every sample. | `perf-latency/measurement/logging.md` | `perf-latency/threads/ring-buffers.md` |
| After a change: benchmark faster, production p99 same. | `perf-latency/measure.md` | `perf-latency/measurement/logging.md` |
| New host or process: boot line, IRQs, CPU frequency, start order. | `perf-latency/setup.md` | `perf-latency/os/cpu-isolation.md` |

## Shared files

| File | Read when |
| --- | --- |
| `perf-latency/setup.md` | New host, start-up order. |
| `perf-latency/glossary.md` | Term not clear. |

## Rules for hotpath and measurement

- [ ] Judge hotpath by p99, p99.9, max. Never by mean: it hides spikes.
- [ ] Hotpath: no syscall, lock, allocation, I/O, string formatting, log or trace call. Slow path can use them.
- [ ] Hotpath never waits for slow path. Bridge = SPSC ring buffer. Ring full: drop event, count drop.
- [ ] Pay hotpath costs at start: pin thread, then allocate, pre-fault, build rings, prove core quiet.
- [ ] Change one thing, then measure again.
- [ ] Measure optimized release builds, with full link-time optimization where the toolchain has it.
