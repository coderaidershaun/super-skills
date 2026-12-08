# Setup

Work done once, in order. Each step names the file with the detail.

Rust: read `perf-latency/rust.md`, section `Setup`.

## Host

CAUTION: Test each boot line, sysctl, IRQ and NIC change on a host that is not in production. A wrong boot line can stop the host from booting, and a wrong NIC bind can cut the host off the network.

1. Firmware: disable SMT, limit C-states, pick the maximum performance power profile. IF firmware is locked, THEN write `off` to `/sys/devices/system/cpu/smt/control`. `perf-latency/os/cpu-isolation.md`
2. x86_64 with 1 GB pages: confirm `pdpe1gb` in `/proc/cpuinfo`. `perf-latency/os/huge-pages.md`
3. Boot line, one CPU list in each parameter, then reboot: `isolcpus=4-7 nohz_full=4-7 rcu_nocbs=4-7 processor.max_cstate=1 intel_idle.max_cstate=0 nmi_watchdog=0 default_hugepagesz=1G hugepagesz=1G hugepages=16 transparent_hugepage=never`. IF DPDK uses `vfio-pci`, THEN add `intel_iommu=on iommu=pt`. Check on your host. `perf-latency/os/cpu-isolation.md`, `perf-latency/os/huge-pages.md`
4. Clock source: `/sys/devices/system/clocksource/clocksource0/current_clocksource` must be `tsc` on bare metal. IF `hpet` or `acpi_pm`, THEN each OS clock read can be a syscall: `dmesg` says why kernel left TSC. Check on your host. `perf-latency/os/jitter.md`
5. CPU frequency: governor `performance` in `/sys/devices/system/cpu/cpu*/cpufreq/scaling_governor`. Fix one turbo policy: `/sys/devices/system/cpu/intel_pstate/no_turbo` = 1 (AMD: `cpufreq/boost` = 0) gives a steady clock. Turbo: faster, but clock moves with heat and other cores' load. Measure both. Check on your host.
6. IRQs: write housekeeping mask to `/proc/irq/*/smp_affinity` and `/proc/irq/default_smp_affinity`. Stop `irqbalance`, or ban isolated CPUs in it. NIC IRQs go to housekeeping cores on NUMA node of NIC. Kernel work queues: housekeeping mask in `/sys/devices/virtual/workqueue/cpumask`. Check on your host. `perf-latency/os/cpu-isolation.md`
7. Sysctls: `kernel.numa_balancing=0`. Swap off: `swapoff -a`, and remove swap from `/etc/fstab`. IF used swap exceeds free RAM, THEN `swapoff` triggers the OOM killer: free memory first. `mlockall` protects only its own process. Check on your host. `perf-latency/os/cpu-isolation.md`, `perf-latency/os/huge-pages.md`

   CAUTION: Keep `kernel.sched_rt_runtime_us` at its default unless a `SCHED_FIFO` thread must spin with no pause. At `-1`, a spinning `SCHED_FIFO` thread starves the kernel workers of its CPU, and kernel calls on other CPUs that wait for them can hang the whole host. Read `perf-latency/os/cpu-isolation.md` first.
8. Permissions: `CAP_IPC_LOCK` or `RLIMIT_MEMLOCK` unlimited for `mlockall`. `CAP_SYS_NICE` or `RLIMIT_RTPRIO` for `SCHED_FIFO`. `perf-latency/os/huge-pages.md`, `perf-latency/os/cpu-isolation.md`
9. Counters: `kernel.perf_event_paranoid` ≤ 2 or `CAP_PERFMON`. Keep `/sys/bus/event_source/devices/cpu/rdpmc` at 1 (default). 2 lets every process read counters. `perf-latency/measurement/counters.md`
10. Kernel sockets: `CAP_NET_ADMIN` IF `SO_BUSY_POLL` exceeds `net.core.busy_read`. `net.core.rmem_max` caps receive buffer. Test `ethtool -C <iface> rx-usecs 0`. `perf-latency/network/sockets.md`
11. Kernel bypass: Flow Steering rule before XDP program. Never bind management NIC to DPDK. DPDK `vfio-pci`: bind NIC with `dpdk-devbind.py --bind=vfio-pci <PCI address>`. Check on your host. `perf-latency/network/kernel-bypass.md`
12. Wall clock: IF wall time must be accurate, THEN run `ptp4l` on the NIC and `phc2sys` so `CLOCK_REALTIME` follows PTP card. `perf-latency/measurement/logging.md`
13. Baseline, before the application runs: measure noise of each isolated CPU with `rtla osnoise top -c 4-7`, or with the gap scan. Keep the result: no application on this host gets below it. Check on your host.

Build:

1. Release build with full link-time optimization. `perf-latency/measurement/counters.md`
2. Hotpath module: a lint that bans the hotpath calls fails the build. `perf-latency/os/jitter.md`
3. Pre-push check runs a full build, so build-time asserts run. `perf-latency/cpu/branching.md`
4. Test and debug binaries: counting or aborting global allocator. `perf-latency/memory/zero-alloc.md`

## Process start

In this order, before first packet:

1. Top of `main`: disable THP for the process. `perf-latency/os/huge-pages.md`
2. IF DPDK: call `rte_eal_init` now, with `--main-lcore` on a housekeeping core. It pins its caller and each lcore thread, and maps its own huge pages. Check on your host. `perf-latency/network/kernel-bypass.md`
3. Kernel audit: read isolation settings back. Compare `HugePages_Free` of `/proc/meminfo` with arena page count. IF mismatch, THEN exit. `perf-latency/os/cpu-isolation-code.md`, `perf-latency/os/huge-pages.md`
4. Calibrate the TSC clock once. IF TSC is not invariant, THEN exit. `perf-latency/measurement/counters.md`
5. Spawn and pin each hotpath thread: pin is first statement of its start function, core id from config or `/sys/devices/system/cpu/isolated`. Send the pin result to parent on a channel. IF pin failed, THEN exit. `perf-latency/os/cpu-isolation.md`
6. On each pinned thread: map huge page arena, `mlockall(MCL_CURRENT | MCL_FUTURE)`, pre-fault, carve typed slices. `perf-latency/os/huge-pages.md`
7. On each pinned thread: build pools, arenas, hazard pointers, retired lists. Reserve every container. Fill each growable array once, then clear it. `perf-latency/memory/zero-alloc.md`
8. On each producer's pinned thread: build its ring, then push and pop `capacity` items once. Slots then sit on its NUMA node. Send the consumer handle and each reader handle to its thread over a channel. `perf-latency/threads/ring-buffers.md`
9. Spawn slow path thread with its consumer handle. It pins itself to a housekeeping core first. IF pin fails, THEN start fails. Writers, reclaimers: housekeeping cores too. `perf-latency/measurement/logging.md`
10. On each reader thread: create each hazard pointer, read handle and cache. Do first epoch pin. `perf-latency/memory/reclamation.md`
11. On each thread you measure: open perf counters there, pinned. Measure probe cost: median of 1,000,000 empty regions. `perf-latency/measurement/counters.md`
12. Run gap scan for 10 s or more on each pinned core. IF a gap > threshold, THEN exit. `perf-latency/os/cpu-isolation-code.md`
13. Write start anchor: wall-clock read next to bounded probe. `perf-latency/measurement/logging.md`
14. NIC: AF_XDP or `ef_vi`, or socket options before `bind`. `perf-latency/network/kernel-bypass.md`, `perf-latency/network/sockets.md`
15. Connect. Start poll loop.

Shutdown: write end anchor, close producer handle, join slow path thread, report written and dropped counts. `perf-latency/measurement/logging.md`

## Start-up failures

| You see | Likely cause | Read |
| --- | --- | --- |
| Thread on housekeeping core, pin "worked" | Pin call reported failure, and code ignored it | `perf-latency/os/cpu-isolation.md` |
| No isolated core in core list of process | It lists current affinity mask only | `perf-latency/os/cpu-isolation.md` |
| 4 KB pages despite huge page request | No-op off Linux, or no pages reserved | `perf-latency/os/huge-pages.md` |
| Abort on allocation after start | `MCL_FUTURE` hit `RLIMIT_MEMLOCK` | `perf-latency/os/huge-pages.md` |
| Busy poll option gives `EPERM` | Above `net.core.busy_read`, no `CAP_NET_ADMIN` | `perf-latency/network/sockets.md` |
| Host lost SSH after XDP load | Default program takes whole queue | `perf-latency/network/kernel-bypass.md` |
| `perf_event_open` gives `EACCES` | `perf_event_paranoid` > 2, no `CAP_PERFMON` | `perf-latency/measurement/counters.md` |
| Counters show another thread's work | Opened on another thread | `perf-latency/measurement/counters.md` |
