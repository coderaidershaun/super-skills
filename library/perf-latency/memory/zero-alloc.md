# Zero allocation

Keep the global allocator off the hotpath: hidden allocations, proof, arenas, pools.

Rust: read `perf-latency/memory/zero-alloc-code.md`, section `Rust forms`.

## Symptom

- p99 spikes in heap allocation, array push or string formatting, worse with more threads.
- Spike each time a vector or map grows.
- First-touch spikes after a large zeroed or reserved allocation.
- Spike when an array of shared pointers clears or the last shared pointer drops.
- Pauses in a garbage-collected runtime that grow with allocation rate.
- "Does this hotpath allocate?"

## Confirm

Measure as `perf-latency/measure.md` says.

1. Count heap calls on the hotpath thread in a measured window, release profile. Expect 0.
2. IF count > 0, THEN find each call stack with a heap profiler.
3. IF count = 0 and first-touch spikes stay, THEN cause = page faults. Read `perf-latency/os/huge-pages.md`.

## Rules

Hidden allocations. None on the hotpath:

- [ ] New heap box or shared pointer.
- [ ] Push or insert into an array, string or map past capacity.
- [ ] New string, string formatting, conversion to string, collect into a new container, boxed closure.
- [ ] Boxed error types. Use an error enum with plain copyable fields.
- [ ] Frees: drop of a heap box, array, string, last shared pointer. Clear of an array of shared pointers = one free per element.
- [ ] Garbage-collected runtime: each allocation adds work to a later collection pause, on any thread. Same rules: allocate at start, reuse.

Startup:

- [ ] Allocate all memory at startup, after the thread pins (local NUMA node).
- [ ] Reserve every container to peak size. Fixed size: a boxed array, which cannot grow.
- [ ] Pre-fault on purpose: write one byte per 4096-byte page, or fill an array once with a non-zero value then clear it, or `mlockall(MCL_CURRENT | MCL_FUTURE)`.
- [ ] Scratch array built at startup, cleared per tick = arena for one type.

| IF | THEN |
| --- | --- |
| Data dies together (per tick) | Bump arena |
| Independent lifetimes, one type | Slab, or fixed slot array + LIFO free stack of 32-bit indices (slot freed last is hot in L1) |
| Slot keys leave the owner | Slot map: a stale key finds nothing |
| Capacity known at build time | Fixed-capacity array |
| Array or map in pre-faulted pool memory | Container with an allocator over the pool |
| Lifetimes overlap (session of hours, order of ms) | Pool, never arena |

- [ ] Arena: reserve its capacity at start, then cap it there: full arena returns an error, not a new chunk. Reset at tick start.

Pools:

- [ ] One pool per thread, no lock. Shared pool = atomics + false sharing.
- [ ] IF pool is empty or request too large, THEN return an error from a cold, never-inlined fn. Never fall back to heap.
- [ ] Round block size up to 64. Refuse a requested alignment above block alignment.
- [ ] Pool-backed container: reserve once with a fallible call, then push only within capacity.

Shared ownership:

- [ ] Each copy of a shared pointer = atomic add on a shared cache line. Make the last drop happen on a housekeeping core.

Proof:

- [ ] One zero-allocation test per hotpath entry point, release profile.

## Numbers

Typical figures. Measure on your own hardware.

| Item | Value |
| --- | --- |
| Allocator lock collision | 1 ns → several thousand ns |
| Access to scattered heap node | 100 ns |
| Arena allocate | one addition |

## Traps

- [ ] A zeroed allocation gets lazy zero pages. A fill with a default value can compile to the same. Never count on a zero or default-value fill to pre-fault.
- [ ] `mimalloc` or jemalloc lowers the average. Its slow path still locks, searches and calls `mmap`.
- [ ] An array with inline storage for small sizes spills to the heap with no error.
- [ ] Optimizer can delete a `malloc`/`free` pair: debug and release counts differ.

## Code

`perf-latency/memory/zero-alloc-code.md`:

- Count heap calls on the hotpath thread: read before you write a zero-allocation test.
- Fixed-block pool behind the allocator interface: read IF an array or map must live in pre-faulted pool memory.

## See also

- IF pool memory comes from huge pages, THEN read `perf-latency/os/huge-pages.md`.
- IF other threads read pooled objects, THEN read `perf-latency/memory/reclamation.md`.
- IF a log call allocates, THEN read `perf-latency/measurement/logging.md`.
