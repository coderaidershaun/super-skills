# Cache line layout

False sharing, hot fields in one line, alignment, padding, build-time checks.

Rust: read `perf-latency/cpu/cache-line-layout-code.md`, section `Rust forms`.

## Symptom

- Two threads on separate cores each write their own variable, and both run slower than one thread alone.
- Per-core counters, indices or flags sit side by side in one struct or array.
- Hot state of one thread is over 64 bytes, or larger than its alignment.
- Latency rose after someone added a field to a hot struct.

## Confirm

Method: `perf-latency/measure.md`. Counters: `perf-latency/measurement/counters.md`.

False sharing:

1. Print the address of each variable that a different core uses. IF two are under 128 bytes apart and one core writes, THEN they can share a line or line pair.
2. Time one write alone, then with the other cores running. IF it rises from about 1 ns to hundreds of ns, THEN suspect false sharing.
3. Linux proof, on a test host: `perf c2c record`, then `perf c2c report`: lines with HITM loads (line taken from a modified copy in another core). Check on your host.
4. IF no core writes the line, THEN it is not false sharing.
5. Run the threads on cores that are not SMT siblings (`thread_siblings_list`): siblings share L1 and one core.

Line spill: print size and alignment of the type in a test. IF size is over 64, OR size is over alignment, THEN one access can touch two lines.

## Rules

Between cores:

- [ ] Apply only IF one core writes a line that another core reads or writes, and one of them is the hotpath.
- [ ] Pad each variable that a different core writes to its own line boundary. Per-core slots: an array of padded atomics.
- [ ] Do not hardcode 64 for separation. Pick the boundary per target: x86_64 prefetches line pairs, Apple M has 128-byte lines.
- [ ] Separate with a fixed 64-byte (or 128) alignment only IF a peer fixes the value: C or C++ code, a NIC, shared memory.
- [ ] IF all cores write one variable (true sharing), THEN padding does not help. Give each core its own padded counter. Sum on read.
- [ ] A counter with one writer: relaxed load + relaxed store, no locked instruction. Atomic add only IF more than one thread writes it.

Inside one thread, for hotpath state:

- [ ] Keep data one thread reads together in one 64-byte line: 65 bytes = two fetches.
- [ ] Split hot from cold: hotpath fields in one struct aligned to 64, rare fields elsewhere. Alignment to 64 fixes the start and pads the size to 64.
- [ ] IF the bytes leave the process (FFI, wire, shared memory, DMA, file), THEN fix the field order (C layout) and order fields largest alignment first. A 1-byte field before a 4-byte field costs 3 bytes.
- [ ] Pack flags into bits: a bit-field type, or a byte with masks.
- [ ] IF the struct is viewed as bytes, THEN fill the line with an explicit byte-array field, and check at build time that it has no hidden padding.

Guards:

- [ ] Beside each hot struct: a build-time assert that size and alignment are 64. A bad edit fails the build.
- [ ] Under C layout, also assert hot field offsets. Where the compiler can reorder fields, assert only size and alignment: its field order is not a promise.

## Numbers

Typical figures. Measure on your own hardware.

| Item | Figure |
| --- | --- |
| Ten mixed fields: C layout as written / C layout sorted, flags as bits | 72 / 40 bytes |

## Traps

- The type system cannot see false sharing: two race-free atomic fields still bounce the line.
- Filler bytes after a field fix the gap, not the start address. Only alignment stops a neighbor from starting in the same line.
- CAUTION: Do not read a struct with hidden padding as bytes (cast, raw slice, hash of raw memory). Padding bytes are uninitialized, and a read of them is undefined behavior.
- A packed layout is not a fix. Fields become unaligned, and one load can split across two lines.

## Code

`perf-latency/cpu/cache-line-layout-code.md`:

- Padded counters for two writer cores, with build-time checks: read to separate per-core data.
- Hot state packed into one aligned line: read when a struct with C layout must fill one line exactly.

## See also

- IF cores share data through atomics, THEN read `perf-latency/threads/atomics.md`.
- IF the shared data is a queue between two cores, THEN read `perf-latency/threads/ring-buffers.md`.
- IF one thread wastes cache lines in a scan, THEN read `perf-latency/cpu/cache-hierarchy.md`.
