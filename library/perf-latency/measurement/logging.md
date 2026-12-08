# Logging

Record hotpath events with no added latency. Rebuild percentiles offline.

Rust: read `perf-latency/measurement/logging-code.md`, section `Rust forms`.

## Symptom

- p99 rises when logging is on.
- Log, trace, format or print calls in hotpath code.
- Every sample must be kept for percentiles.
- Records lost at shutdown or in bursts.
- Tick counts must match wall time of packet captures.

## Confirm

- [ ] Measure p99 and p99.9 with logging off and on: `perf-latency/measure.md`. IF difference > noise, THEN cause = logging.
- [ ] IF a log line adds more than a few µs, THEN it blocks on a write or lock: formatting costs under 1 µs. Prove it: `strace -f -e trace=write,futex -p <pid>` shows these calls on the hotpath thread.
- [ ] Count lines per event: a global debug level also turns on debug lines of every library.
- [ ] Search hotpath for formatting, conversion to text, log and trace calls, print, file and mutex calls.

## Rules

Quick fix, before any redesign:

- [ ] Remove debug lines at compile time: set the maximum log level of release builds at build time. A removed log call costs nothing.
- [ ] Filter per module: warn by default, debug only for your own module. Debug lines of other libraries stay off.

Record:

- [ ] Hotpath writes binary records only: raw integers. No text, no number-to-text.
- [ ] One record = one event block: C layout, aligned to 64, 8 B timestamp, 2 B event id, 2 B length, 52 B payload. Lock with build-time asserts on size, alignment and field offsets.
- [ ] Write the record through a checked byte view: no unchecked cast.
- [ ] Payload struct fields: little-endian byte-order integers. Alignment 1: no padding.
- [ ] Writer and reader share one module: record types + 16-bit enum of event ids with a checked conversion from the integer. Layout change breaks both builds.

Hand-off:

- [ ] Hotpath thread owns the producer handle of an SPSC ring buffer, slow path thread owns the consumer handle. Build at start.
- [ ] Capacity ≥ event rate × longest slow path stall.
- [ ] Push and pop `capacity` items once, at start: pre-faults every slot.
- [ ] Drop on overflow: IF push reports the ring full, THEN count drop in a cold, never-inlined fn and return. Never wait or retry.
- [ ] Slow path thread pins itself to a housekeeping core (`perf-latency/os/cpu-isolation.md`), first, inside its start function, and sends result on a channel. IF pin fails, THEN start fails.
- [ ] Drain in batches: read every ready slot, write the bytes of each slice into a 1 MB write buffer of the file.
- [ ] Idle: spin-loop hint on own core. IF core is shared, THEN sleep some µs.
- [ ] Shutdown: close producer handle, join. Slow path reads the abandoned flag before the ready-slot count, drains, syncs file data. Return written count, dropped count, I/O error.

Time anchor:

- [ ] At start and at shutdown, write an anchor event: wall-clock read next to a bounded probe.
- [ ] Offline: `hz = (c1 − c0) × 1e9 / (t1 − t0)`. Wall time of tick `c` = `t0 + (c − c0) × 1e9 / hz`. 128-bit integer math. Checked subtraction for ticks before anchor.
- [ ] Linux PTP: with `phc2sys`, `CLOCK_REALTIME` follows PTP card, so a wall-clock read = PTP time.

Offline:

- [ ] Analyze off production host. Read the whole file into memory. Map the file only for archives too big for memory.
- [ ] IF length is not a multiple of 64, THEN error. Walk 64-byte chunks, each read through the checked byte view.
- [ ] Report p50, p99, p99.9, p99.99, max, count, dropped. Load test at fixed send rate: record each value with the expected interval, so the histogram adds samples that a stall hid.
- [ ] Join each slow record to counters and packet captures by wall time.

Usual libraries:

- [ ] Never call a usual logging library on hotpath: it formats on the caller, and can write each line under a lock.
- [ ] A non-blocking log writer moves only the write. Caller still formats + allocates each line.

## Numbers

Typical figures. Measure on your own hardware.

| Item | Value |
| --- | --- |
| Integer to text | about 20 divisions per large number, dozens of cycles each |
| Format code in L1i | thousands of bytes |
| Binary record write | 1 to 2 ns |
| Disk write stall | hundreds of µs |

## Traps

- A zeroed or reserved allocation maps pages lazily: first write faults on hotpath.
- Push copies 64 B. A write into the slot builds the block in place.
- Stop flag + exit loses queued records. Close the producer handle: its release store pairs with the acquire load of the abandoned flag.
- CAUTION: Another process can write or truncate a mapped file. That is undefined behavior or a SIGBUS.

## Code

In `perf-latency/measurement/logging-code.md`: event block and hand-off to a pinned slow path, then percentiles from tick pairs and the offline read.

## See also

- IF you need the bounded probe, THEN read `perf-latency/measurement/counters.md`.
- IF you write the SPSC ring buffer yourself, THEN read `perf-latency/threads/ring-buffers.md`.
- IF building a record allocates, THEN read `perf-latency/memory/zero-alloc.md`.
