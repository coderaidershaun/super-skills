# Measure

Measure latency without changing it. Read before any code change.

Rust: read `perf-latency/measure-code.md`, section `Rust forms`.

## Rule

1. Measure. Change one thing. Measure again: same profile, host, load.
2. Judge by tail latency: p99, p99.9, max. Never by mean: it hides spikes.
3. Collect min 100 samples beyond each percentile: 10,000 for p99, 100,000 for p99.9.
4. Effect is real only IF more than 2 × noise AND same sign in 3 runs. Noise = largest change of one percentile between two runs of one build.
5. Report with each result: sample count, dropped count, backward count (end before start). Report first events apart.

## Which counter answers which question

With no code change: `perf stat -e cycles,instructions,L1-dcache-load-misses,dTLB-load-misses,branch-misses ./bin`. It counts every thread. For hotpath thread only, attach to it: `-t <tid>` in place of `./bin`.

| Question | Measure | Read next |
| --- | --- | --- |
| Cache misses? | Cycles up, IPC below 1.0, L1D misses up = eviction. | `perf-latency/cpu/cache-hierarchy.md` |
| Two cores on one line? | L1D misses rise only while other thread writes. Proof: `perf c2c`. | `perf-latency/cpu/cache-line-layout.md` |
| TLB? | `dTLB-load-misses` per event. | `perf-latency/os/huge-pages.md` |
| Branch misses? | `branch-misses` per event. Near 0 = not the cause. | `perf-latency/cpu/branching.md` |
| Kernel? | `perf stat -e context-switches,cpu-migrations,page-faults`. Then spike pattern. | `perf-latency/os/jitter.md` |
| Allocation? | Heap calls per event: counting allocator in a test. | `perf-latency/memory/zero-alloc.md` |
| Lock or blocking channel? | `strace -f -e trace=futex` shows hotpath thread parks. | `perf-latency/threads/ring-buffers.md` |
| Queue? | Ticks at push vs at pop. | `perf-latency/threads/ring-buffers.md` |
| Network receive? | Kernel stamp gap: kernel receive stamp to handler entry. | `perf-latency/network/sockets.md` |

## Not on measured path

- [ ] No OS clock read per event: 15 to over 50 ns. More than a sub-10 ns hotpath.
- [ ] No string formatting, debug format, log or trace call: about 20 divisions per large number. Evicts hotpath from L1i.
- [ ] No file, socket, print, syscall, lock: thousands of ns per syscall, hundreds of µs per disk write.
- [ ] No push onto a growing array: allocator call + page faults.
- [ ] No sampling profiler (`perf record`, `samply`) as proof of tail: thousands of interrupts per second, each evicts L1.
- [ ] No noisy core: one tick or IRQ = thousands of cycles.
- [ ] No debug build: no inlining, no relation to release.

## Check measurement itself

- [ ] Subtract probe cost. IF probe cost > 1/10 of work, THEN time N calls, divide by N.
- [ ] Prove core quiet first: listing `Gap scan` in `perf-latency/os/cpu-isolation-code.md`.
- [ ] IF dropped > 0, THEN tail is under-reported: drops cluster where spikes are. Enlarge ring.
- [ ] IF backward count > 0, THEN thread moved core: pin failed. Fix pin.
- [ ] IF delta near 0, THEN work left window: pass input, and output before end probe, through an optimizer barrier.
- [ ] IF first events are slow and later fine, THEN cause = warm-up: cold caches, first-touch faults, lazy init. Read `perf-latency/os/huge-pages.md`.

## Benchmark faster, production p99 same

- [ ] A benchmark harness times a warm loop: hot caches, trained predictor, no interrupt. It reports a typical value, not the tail.
- [ ] Tail samples come from events a benchmark lacks: cold cache, interrupt, page fault, queue behind a burst.
- [ ] Stamp each stage of each event in production. Take samples above p99. Find stage whose time grows in them.
- [ ] IF changed stage does not grow in tail samples, THEN no speed-up of it moves p99. Fix stage that grows.

## Harness method

Read IF you build the timing harness. Language calls: code twin of this file.

```
pseudocode
# 1. Start, on hotpath thread, before first event
pin this thread to its isolated core               # first statement. IF pin fails, THEN start fails
calibrate TSC clock once
IF x86_64 AND TSC not invariant, THEN start fails
build SPSC ring of 65,536 samples                  # allocate all now
push and pop capacity items once                   # pre-faults every slot
spawn slow path thread with consumer handle        # it pins itself to housekeeping core first
probe_cost = median of 1,000,000 empty probed regions   # in ticks
gap scan: 10 s, threshold                          # IF gap > threshold, THEN start fails
dropped = 0
push Anchor { wall_ns = wall-clock read, ticks = probe(), probe_cost }

# 2. Hotpath, per event
start = probe()                                    # x86_64: lfence; rdtsc; lfence
out = barrier(work(barrier(input)))                # optimizer barrier, before end probe
end = probe()
IF push of Sample { start, end } reports full, THEN dropped += 1   # cold fn, never wait

# 3. Slow path thread
DO
    abandoned = producer handle closed             # read before ready count
    n = ready slot count
    IF n > 0, THEN write raw bytes of n records to 1 MB file buffer, release n slots
    ELSE spin-loop hint                            # sleep some µs IF core is shared
UNTIL abandoned AND n == 0
flush buffer, sync file

# 4. Shutdown, hotpath thread
push Anchor { wall_ns, ticks = probe() }           # IF full, THEN retry: hotpath is done
close producer handle, join slow path thread, report written and dropped

# 5. Offline
hz = (a1.ticks - a0.ticks) * 1e9 / (a1.wall_ns - a0.wall_ns)       # 128-bit integers
histogram: 1 ns to 10 s, 3 significant digits                       # a major fault still records
FOR EACH Sample s, in archive order:
    IF s.end < s.start, THEN backward += 1, skip s                  # > 0 = pin failed
    ns = max(s.end - s.start - probe_cost, 0) * 1e9 / hz            # 128-bit integers
    IF s is in first WARM_UP samples, THEN warm histogram, ELSE main histogram
report p50, p99, p99.9, max, count, dropped, backward. Report warm apart.
```

- `WARM_UP`: count of samples before latency settles, from a run.
- IF no archive is needed, THEN slow path thread does step 5 itself.
- Other platforms: aarch64 probe and macOS limits are in `perf-latency/measurement/counters.md`, section `Traps`.
