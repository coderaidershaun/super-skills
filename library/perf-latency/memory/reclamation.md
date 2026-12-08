# Memory reclamation

Free or reuse memory that another thread can still read in lock-free code.

Rust: read `perf-latency/memory/reclamation-code.md`, section `Rust forms`.

## Symptom

- CAS succeeds, but a lock-free stack is corrupt: one node handed out twice.
- Reader crashes or reads garbage after a writer frees a node.
- Config read per packet, changed every few minutes.
- Read latency rises as more cores read one shared value.
- Memory grows while one reader stalls.

## Confirm

Measure as `perf-latency/measure.md` says.

- ABA: replay test. Read head and next, pop A, pop B, push A, stale CAS. IF it succeeds, THEN ABA is real.
- Code with raw pointers: undefined-behavior checker. Hand-written atomics: model checker + real-thread stress test on aarch64.
- Reader cost: time reads with 1, 2, 4, 8 reader cores. Flat = no shared write. IF not flat, THEN find `lock`, `xchg` or `mfence` in x86_64 assembly of read path.
- Memory growth: log retired-list length. Steady growth = reader stays in its read section.

## Rules

- [ ] First choice: no shared ownership on hotpath. One owner thread, changes over an SPSC ring buffer.
- [ ] CAUTION: Use an audited library, not hand-written reclamation. Types do not test memory orders, and one wrong order gives a use-after-free.
- [ ] CAUTION: Unlink a node first, and free or recycle it only after every reader dropped its reference. A reader that still holds the pointer or index reads freed or reused memory.
- [ ] CAUTION: Do not trust CAS to detect a recycled node. CAS compares only the address or index, so a node that came back passes.

| IF | THEN |
| --- | --- |
| Shared free list of pool indices | Bounded array queue of indices: no ABA. FIFO, so next slot is cold in L1 |
| Lock-free stack over a fixed pool, by hand | 32-bit tag + 32-bit index in one 64-bit atomic. Not 128-bit CAS: on x86_64 without `cmpxchg16b` it falls back to a lock |
| One hot pointer, frequent updates, tight memory | Hazard pointers |
| Read-mostly, updates minutes apart | RCU-style swap of a shared pointer + per-thread cache |
| Frequent writes, bounded memory | Left-right: two copies |
| Shared lock-free map | Epoch-based skip list, one guard per batch |
| Millions of updates per second | Not RCU: grace periods never end |

Hazard pointers:

- [ ] CAUTION: Put a seq_cst fence between the hazard publish and the validation load. Without it, the store can wait in the store buffer while the writer frees the node.
- [ ] CAUTION: Put a matching seq_cst fence on the writer between the unlink and the scan. The memory model needs both fences, whatever the CPU.
- [ ] CAUTION: Retire a pointer only one time, and only when no other atomic pointer holds it. Otherwise a reader can load freed memory, or the library frees it twice.

RCU style:

- [ ] Never edit the live version. Copy, edit, publish, retry.
- [ ] Keep each old version in a pre-sized retired list on writer. Drop it when the writer holds the last reference, on housekeeping core.
- [ ] Size pools for dozens of live old versions.

Threads:

- [ ] Create each per-thread hazard pointer, read handle, cache and first epoch pin at startup. First use can allocate.
- [ ] Run retire, reclaim, publish, epoch flush on housekeeping core only.
- [ ] Never copy a shared pointer on hotpath. Read through the per-thread cache.

## Numbers

Typical figures. Measure on your own hardware.

| Item | Value |
| --- | --- |
| Hazard slot write | about 1 ns |
| Reader fence per protect | tens of cycles |

## Traps

- [ ] Ownership does not stop ABA: with pool indices, safe code hands out one node twice, with no undefined behavior. LIFO pools make it likelier.
- [ ] Epoch garbage grows while any thread holds an epoch pin.

## Code

`perf-latency/memory/reclamation-code.md`:

- Hazard domain over pool indices: IF you write hazard protection yourself.
- Read-mostly config with a writer-owned retired list: IF you share rarely changed data.

IF you write a lock-free stack over a fixed pool, THEN read `perf-latency/threads/atomics-code.md`.

## See also

- IF you write a CAS loop or pick memory orders, THEN read `perf-latency/threads/atomics.md`.
- IF data can have one owner, THEN read `perf-latency/threads/ring-buffers.md`.
- IF you build the node pool, THEN read `perf-latency/memory/zero-alloc.md`.
