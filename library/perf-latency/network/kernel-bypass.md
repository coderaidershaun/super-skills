# Kernel bypass

User-space packet path: when worth it, which route, hot loop, buffer ownership.

Rust: read `perf-latency/network/kernel-bypass-code.md`, section `Rust forms`.

## Symptom

- Socket ladder is done, but kernel stamp gap still exceeds budget.
- Questions: "move feed to DPDK", "use AF_XDP", "OpenOnload or `ef_vi`".
- Bypass code sends corrupt frames, or jitters when poll core feeds workers.

## Confirm

Propose bypass only after these results. Measure as `perf-latency/measure.md` says.

1. Measure kernel stamp gap and handler time, do socket ladder, measure again: `perf-latency/network/sockets.md`.
2. IF gap is still most of p99 AND above budget, THEN bypass is a candidate. ELSE fix handler.
3. IF budget is tens of µs, THEN stop: bypass removes about 3–10 µs.
4. Write down what bypass takes away. Get agreement first:
   - Kernel TCP/IP stack: raw routes give frames. You own ARP, checksums, TCP state. On DPDK you also send IGMP joins and answer queries.
   - Ordinary tools: `ip`, `ethtool`, `tcpdump`, firewall lose a DPDK NIC, unless the driver is bifurcated (`mlx5`). No tool sees bypassed packets: capture in app or switch.
   - Portability: Linux, listed NICs and drivers, vendor libraries, root, huge pages, one core at 100% per queue.

## Rules

Route:

- [ ] IF Solarflare NIC and socket API must stay, THEN try OpenOnload first: `onload ./app`, no code change.
- [ ] IF Linux driver has AF_XDP zero-copy, THEN use AF_XDP: least hand-written unsafe code.
- [ ] IF full control on commodity NIC, THEN use DPDK.
- [ ] IF Solarflare NIC and raw frames below 1 µs, THEN use `ef_vi`.

CAUTION: Do bypass setup as root on a test host first. A wrong NIC bind or XDP program cuts the host off the network.

CAUTION: Do not bind the NIC that carries SSH or management traffic to DPDK. The kernel loses that interface, and you lose remote access to the host.

CAUTION: Steer traffic before you load an XDP program. The default `libxdp` program sends every packet of the bound queue, ARP and SSH included, to the socket. Put the feed on queue N with a Flow Steering rule, and take queue N out of RSS: `ethtool -X <iface> equal N` keeps other traffic on queues 0 to N−1. Check on your host.

Loop:

- [ ] Run to Completion on one isolated core: RX burst (up to 32), patch in place while the packet is in L3, TX burst, recycle completed TX buffers. Never sleep, yield or hand off to other cores.
- [ ] One RX ring, TX ring, event queue per core. Flow Steering maps each flow to one core.
- [ ] Pin AF_XDP thread yourself. DPDK EAL pins its lcores (`-c <core mask>`) and the thread that calls `rte_eal_init`.
- [ ] AF_XDP: bind with `XDP_USE_NEED_WAKEUP`, and kick each ring when the kernel asks. Else TX waits for a driver poll.

Ownership:

- [ ] Never touch, free or repost a TX buffer before TX completion.
- [ ] Let driver ring doorbell. IF you write one, THEN release fence, device store barrier (x86_64 `sfence`, aarch64 `dmb oshst`), volatile write. Fence alone does not order MMIO.
- [ ] Put all unsafe code for one C library in one module, with owner types that free the resource in their destructor.

In place:

- [ ] View headers in place through structs of byte-order fields (alignment 1). Do not copy them out.
- [ ] IF payload or length changes, THEN recompute IPv4 and TCP or UDP checksums, or offload them.

## Numbers

Typical figures. Measure on your own hardware.

| Item | Value |
| --- | --- |
| First packet read: L3 with DDIO, RAM without | about 15 ns, about 100 ns |
| Cross-core buffer handoff | hundreds of ns jitter |

## Traps

- OpenOnload intercepts libc calls only: raw syscalls and `io_uring` skip it.
- Hand-written NIC ring: acquire load of ownership flag, read payload (DMA writes it), release store. These order threads, not a device. aarch64 also needs `dmb oshld` after the flag load and `dmb oshst` before the flag store (Linux `dma_rmb`, `dma_wmb`). Check on your host.
- Create each owner of a raw buffer pointer (mbuf, VI handle) on the polling core.
- `ef_vi` and AF_XDP buffer ids come from the NIC at run time: keep the ownership rule in safety comments.

## Code

Before you write code, read its part of `perf-latency/network/kernel-bypass-code.md`: AF_XDP loop, in-place header patch, DPDK owner types (not compile-checked against DPDK), `ef_vi` and doorbell notes.

## See also

- IF you pin poll thread to isolated core, THEN read `perf-latency/os/cpu-isolation.md`.
- IF you put packet buffers in huge pages, THEN read `perf-latency/os/huge-pages.md`.
- IF you write NIC ring or Pipeline model handoff, THEN read `perf-latency/threads/ring-buffers.md`.
