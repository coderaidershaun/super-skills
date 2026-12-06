# Branching and dispatch

Mispredicted branches, cold paths, static against dynamic dispatch, bounds checks.

Rust: read `code-latency/cpu/branching-code.md`, section `Rust forms`.

## Symptom

- Hot loop is fast on test data, slow or uneven on real market data.
- Loop branches on tick prices, packet arrival order or order matching results.
- Rare error code sits inline in a hot fn.
- Hotpath calls through dynamic dispatch (virtual call) or a function pointer.
- Make an `if` branchless? Add a likely hint?

## Confirm

Method: `code-latency/measure.md`. Counters: `code-latency/measurement/counters.md`.

1. Count `branches` and `branch-misses` around loop on replayed production data.
2. IF misses per iteration are near 0, THEN stop: branches are not the cause. A random 50/50 branch gives up to 0.5.
3. IF the loop has many branches, THEN find the one that misses: `perf record -e branch-misses:pp` on the replay (test host), then `perf annotate`. Check on your host.
4. Read release assembly. A source `if` is a branch only IF it shows `j*` after a `cmp` on data.
5. For a layout problem, count L1i misses and hotpath instructions up to `ret`.
6. Benchmark both forms on production-like data. Keep the winner.

## Rules

Data-dependent branches:

- [ ] Remove a branch only IF Confirm shows misses and a `j*`, AND it depends on unpredictable outside data near 50/50.
- [ ] Keep a branch that goes about 99% one way: predicted = nearly free. A `cmov` waits for both inputs every pass.
- [ ] Write the clear `if` first. The compiler makes a small `if` body `cmov` (x86_64) or `csel` (aarch64) by itself.
- [ ] IF the branch stays (body stores or calls), THEN mark the select as unpredictable.
- [ ] Predication form: add the value times the 0 or 1 of the condition. Neither form guarantees no branch.
- [ ] A parse loop mostly misses on the end of each variable-length field. Parse fixed-width, 8 bytes at once (SWAR), or with SIMD.

Cold paths:

- [ ] Mark a branch cold only IF taken under 1% of the time: errors, corrupt packets, limit breaches. Never at 60/40.
- [ ] Put a cold-path hint first in the cold arm. Put the cold work in a fn marked cold and never inlined, that also builds the error value.
- [ ] Hints change block layout, not the branch predictor.
- [ ] An early error return is not cold by itself: IF its error is rare, THEN mark the error arm cold.

Dispatch:

- [ ] No dynamic dispatch or function pointer call on the hotpath: indirect jump (dynamic dispatch adds a vtable load), no inlining.
- [ ] IF the type is known at build time, THEN use a generic fn. Each type gets its own copy: many copies fill L1i.
- [ ] IF the type set is closed but chosen at run time, THEN use a tagged union and branch on its tag. Arms can inline.
- [ ] A dense branch on the tag can compile to a jump table: an indirect jump again. Check in release assembly.
- [ ] IF variants mix at random in one loop, THEN tag branch is data-dependent. Group by variant first.
- [ ] Move version and feature checks to build time: build-time assert, build feature flag, or constant generic parameter.

Bounds checks:

- [ ] IF release assembly shows a bounds check in a hot loop, THEN use iterators, one cut to a common length, or a fixed-size array with a masked index.
- [ ] Check input lengths once at hotpath edge: return a typed error.

## Numbers

Typical figures. Measure on your own hardware.

| Item | Figure |
| --- | --- |
| Misprediction, pipeline flush | 15–20 cycles |
| Misprediction that also evicts hot code from L1i | hundreds of ns |

## Traps

- CAUTION: Do not use predication or an unpredictable-select hint for constant-time cryptography. The `cmov` lowering is not guaranteed on any platform, so timing can leak. Use an audited constant-time library.
- CAUTION: Do not replace a bounds check with an unchecked index. An index out of range is undefined behavior, and the safe forms give the same loop.
- A PGO profile from a quiet market can mark the burst path cold. Rebuild it when the strategy changes.

## Code

`code-latency/cpu/branching-code.md`:

- Route by a data-dependent condition with no branch: read when `j*` stays.
- Packet validator with cold error path: read to mark an error branch cold.
- Generic gateway with build-time version check: read to replace dynamic dispatch.

## See also

- IF the loop misses cache, not branches, THEN read `code-latency/cpu/cache-hierarchy.md`.
