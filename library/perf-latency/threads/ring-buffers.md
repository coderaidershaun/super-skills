# Ring buffers

Messages and shared state between cores: SPSC ring, multi-producer queue, sequence lock.

Rust: read `perf-latency/threads/ring-buffers-code.md`, section `Rust forms`.

## Symptom

- Threads pass messages through a locked queue or a blocking channel receive.
- SPSC queue gets slower as message rate rises.
- Many cores read numbers and flags that one thread updates. A read-write lock is slow. IF that state holds a pointer (array, string, heap box or map), THEN read `perf-latency/memory/reclamation.md`.
- Reader sees some fields old and some new (torn read).
- Which queue library? Write the ring myself?

## Confirm

Measure as `perf-latency/measure.md` says.

1. IF hotpath thread calls `futex` (`strace -f -e trace=futex`), THEN lock or blocking channel parks it.
2. IF latency rises with message rate while queue is not full, THEN cause = cross-core index reads. Linux, root, Intel PEBS or AMD IBS: `perf c2c record` + `perf c2c report` shows shared lines.
3. Torn read: writer stores one value in every payload word. Readers on aarch64 assert words agree.

## Rules

| Pattern | Use |
| --- | --- |
| 1 producer, 1 consumer | SPSC ring buffer: one producer handle, one consumer handle |
| Same, slots in own memory (arena, huge page) | SPSC ring buffer over storage you supply |
| More than 1 producer or consumer | Bounded array queue, CAS per operation |
| 1 writer, many readers, ≤ 8 bytes | one 64-bit atomic, fields packed by hand |
| 1 writer, many readers, larger plain data | sequence lock, atomic payload words |
| 1 writer, many readers, data with pointers | `perf-latency/memory/reclamation.md` |

- [ ] CAUTION: Use an atomic cell of a generic type only for a type with no padding bytes. The cell loads the value as an integer, and a padding byte read as an integer is undefined behavior.

SPSC:

- [ ] Pre-fault slot pages at start: push and pop `capacity` items once.
- [ ] IF push reports the ring full, THEN retry, or drop the value and count. Never block.
- [ ] Batch writes and reads: one release store per batch.
- [ ] Hand-write a ring only across processes in shared memory: no library fits.

Sequence lock:

- [ ] CAUTION: Read and write every payload word with an atomic access. A plain or volatile copy that overlaps a write is undefined behavior, even when the retry discards it.
- [ ] CAUTION: Put a release fence after the odd store. Else payload stores can move above it, and a reader accepts a torn read.
- [ ] CAUTION: Allow one writer only, with a writer handle that cannot be copied. Two writers race on the counter.
- [ ] CAUTION: Use a 64-bit atomic counter. A 32-bit counter can wrap in seconds and pass a torn read.
- [ ] CAUTION: Put no pointer, heap box, array, string or dynamic-dispatch value in the payload. A reader can follow a pointer that the writer freed before the check fails.

Rows run in order:

| Who | Access | Ordering |
| --- | --- | --- |
| writer | counter `store(s + 1)`, odd | relaxed |
| writer | fence | release |
| writer | each payload word `store` | relaxed |
| writer | counter `store(s + 2)`, even | release |
| reader | `s1 = counter.load()`. IF odd, THEN spin, retry | acquire |
| reader | each payload word `load` into locals | relaxed |
| reader | fence | acquire |
| reader | `s2 = counter.load()`. IF `s1 != s2`, THEN retry | relaxed |

- [ ] Payload decodes from any bits: floats from bits, integers, booleans from one bit test.
- [ ] Counter and payload in one padded block. IF payload exceeds 64 B, THEN each extra line adds one miss per read.
- [ ] Rare writes only: each write makes every reader miss.

## Numbers

Typical figures. Measure on your own hardware.

| Operation | Cost |
| --- | --- |
| SPSC push or pop, remote index load each call | about 5–6 ns |
| Sequence lock read, no write in progress | about 1 ns |

## Traps

- A read-write lock: each read writes a shared atomic, so readers bounce its line.
- Indices on separate lines still bounce: each cross-core index read is true sharing.
- An atomic cell of a type with no native atomic takes a global lock: readers write shared lines. Assert at build time that it is lock-free.

## Code

- IF you write a sequence lock, THEN read "Sequence lock" in `perf-latency/threads/ring-buffers-code.md`.
- IF you hand-write an SPSC ring, THEN read "Hand-written SPSC ring" in the same file.

## See also

- IF you choose orderings or tests, THEN read `perf-latency/threads/atomics.md`.
- IF you place indices on cache lines, THEN read `perf-latency/cpu/cache-line-layout.md`.
