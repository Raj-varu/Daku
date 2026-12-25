# Daku benchmark report

Generated: 2026-12-25T14:26:10+05:30

This is the combined CPU, HTTP, and GPU report. The [interactive HTML version](REPORT.html) adds workload and implementation filters.

## Test machine

**CPU:** 11th Gen Intel(R) Core(TM) i5-11300H @ 3.10GHz · **Cores:** 4 physical / 8 logical · **RAM:** 23.8 GiB · **OS:** Microsoft Windows 11 Home Single Language build 26300 · **GPU:** NVIDIA GeForce GTX 1650 (Vulkan)

**Measurement runs:** CPU suite 2026-12-25T13:23:56.6620328+05:30 · GPU suite 2026-12-25T14:10:35.7443909+05:30

---

## CPU runtime snapshot

Median whole-process time in milliseconds; lower is faster. Process launch is included.

| Workload | Daku | Node.js/V8 | Bun/JSC | Rust | Java/HotSpot | C++/MSVC |
|---|---:|---:|---:|---:|---:|---:|
| numeric | 23.429 | 113.367 | 73.518 | 11.780 | 119.423 | 23.996 |
| calls | 22.118 | 72.984 | 40.238 | 11.024 | 109.734 | 12.851 |
| array | 14.076 | 82.378 | 39.509 | 17.894 | 134.995 | 15.224 |
| object | 13.818 | 66.973 | 32.014 | 10.874 | 98.583 | 11.496 |
| hof | 13.197 | 84.072 | 38.902 | 13.988 | 140.236 | 20.768 |

**Daku time change versus each implementation**
Positive means Daku used less time; negative means Daku used more. Formula: `(other median − Daku median) / other median × 100`.

| Workload | Node.js/V8 | Bun/JSC | Rust | Java/HotSpot | C++/MSVC |
|---|---:|---:|---:|---:|---:|
| numeric | +79.3% | +68.1% | -98.9% | +80.4% | +2.4% |
| calls | +69.7% | +45.0% | -100.6% | +79.8% | -72.1% |
| array | +82.9% | +64.4% | +21.3% | +89.6% | +7.5% |
| object | +79.4% | +56.8% | -27.1% | +86.0% | -20.2% |
| hof | +84.3% | +66.1% | +5.7% | +90.6% | +36.5% |

## GPU versus CPU fallback

Same Daku kernel: **2,000,000 elements × 64 iterations**. GPU mode median: **702.301 ms**; CPU fallback median: **2,447.045 ms**; GPU speedup: **3.48×**; GPU time change: **+71.3%** (positive means less time).

| Mode | Median ms | Mean ms | Std dev ms | Range ms | Runs | Checksum |
|---|---:|---:|---:|---:|---:|---:|
| GPU | 702.301 | 714.880 | 40.502 | 662.432–801.168 | 15 | 1948070 |
| CPU | 2,447.045 | 2,452.647 | 43.507 | 2,408.794–2,575.540 | 15 | 1948070 |

GPU: NVIDIA GeForce GTX 1650 via Vulkan. Both modes returned the same checksum. This API uses Daku’s built-in kernel; it does not compile arbitrary Daku functions into GPU kernels.

## HTTP server snapshot

Median requests per second and p95 latency for one static plaintext route; this is not a full framework benchmark.

| Implementation | Median req/s | p50 ms | p95 ms | p99 ms | Errors |
|---|---:|---:|---:|---:|---:|
| Daku AOT | 75,996.6 | 0.802 | 1.144 | 1.455 | 0 |
| Node.js/V8 | 26,231.4 | 2.233 | 3.664 | 4.577 | 0 |
| Bun/JSC | 44,339.8 | 1.291 | 1.996 | 2.598 | 0 |
| Rust | 79,910.7 | 0.751 | 1.106 | 1.544 | 0 |
| Java/HotSpot | 44,482.5 | 1.282 | 2.555 | 3.730 | 0 |
| C++/MSVC | 81,417.5 | 0.719 | 1.097 | 1.784 | 0 |

**Daku HTTP percentage difference versus each implementation**
Positive throughput means Daku served more requests per second. Positive p95 means Daku had lower p95 latency. Both use `(Daku − comparator) / comparator × 100` for throughput and `(comparator − Daku) / comparator × 100` for latency.

| Compared with | Throughput change | p95 time change |
|---|---:|---:|
| Node.js/V8 | +189.7% | +68.8% |
| Bun/JSC | +71.4% | +42.7% |
| Rust | -4.9% | -3.4% |
| Java/HotSpot | +70.8% | +55.2% |
| C++/MSVC | -6.7% | -4.3% |

## More CPU-suite results

<details>
<summary>Startup, memory, build times, and per-run details</summary>

### Fresh-process startup

| Implementation | Median ms | p10 ms | p90 ms | Runs |
|---|---:|---:|---:|---:|
| Rust | 13.176 | 11.820 | 33.621 | 15 |
| C++/MSVC | 39.944 | 17.742 | 269.910 | 15 |
| Node.js/V8 | 74.839 | 69.070 | 83.962 | 15 |
| Java/HotSpot | 107.048 | 92.377 | 125.650 | 15 |
| Bun/JSC | 26.519 | 23.892 | 51.334 | 15 |
| Daku AOT | 14.060 | 12.404 | 23.270 | 15 |

### Peak working set

| Workload | Implementation | Peak MiB | Runs |
|---|---:|---:|---:|
| numeric | Daku | 4.20 | 5 |
| numeric | Node.js/V8 | 40.27 | 5 |
| numeric | Bun/JSC | 15.20 | 5 |
| numeric | Rust | 4.01 | 5 |
| numeric | Java/HotSpot | 39.38 | 5 |
| numeric | C++/MSVC | 3.95 | 5 |
| calls | Daku | 4.19 | 5 |
| calls | Node.js/V8 | 38.46 | 5 |
| calls | Bun/JSC | 16.22 | 5 |
| calls | Rust | 4.05 | 5 |
| calls | Java/HotSpot | 39.41 | 5 |
| calls | C++/MSVC | 3.95 | 5 |
| array | Daku | 12.06 | 5 |
| array | Node.js/V8 | 70.76 | 5 |
| array | Bun/JSC | 36.43 | 5 |
| array | Rust | 13.20 | 5 |
| array | Java/HotSpot | 82.84 | 5 |
| array | C++/MSVC | 11.58 | 5 |
| object | Daku | 4.20 | 5 |
| object | Node.js/V8 | 40.05 | 5 |
| object | Bun/JSC | 16.59 | 5 |
| object | Rust | 3.90 | 5 |
| object | Java/HotSpot | 39.30 | 5 |
| object | C++/MSVC | 3.95 | 5 |
| hof | Daku | 8.24 | 5 |
| hof | Node.js/V8 | 63.49 | 5 |
| hof | Bun/JSC | 34.26 | 5 |
| hof | Rust | 11.84 | 5 |
| hof | Java/HotSpot | 88.96 | 5 |
| hof | C++/MSVC | 12.26 | 5 |

### Build time

| Language | Workload/source | Milliseconds |
|---|---:|---:|
| Daku | numeric | 428.856 |
| Daku | calls | 427.372 |
| Daku | array | 493.930 |
| Daku | object | 468.811 |
| Daku | hof | 506.313 |
| Daku | startup | 467.292 |
| Daku | HTTP server | 435.116 |
| Rust | HTTP server | 1,830.700 |
| C++/MSVC | HTTP server | 3,739.111 |
| Rust | all (single source) | 1,541.440 |
| C++/MSVC | all (single source) | 3,757.092 |
| Java/HotSpot | all (single source) | 671.376 |

### HTTP test setup

`oha` with 64 worker threads, 1 s warmup, 3 repeats of 4 s; 64 persistent connections.

### Method details

CPU runs: 15 measured launches after 2 warmups per implementation; memory runs: 5. Checksums were verified. Rust flags: `-C opt-level=3 -C target-cpu=native -C lto=fat -C codegen-units=1`. C++ flags: `/O2 /std:c++20 /arch:AVX2`.

</details>

## How to read this comparison

- CPU timings include process launch. They are not pure in-process operation costs.
- The GPU test is Daku GPU mode versus Daku CPU fallback for the same built-in kernel, measured as a pair on the GPU host shown above. CPU-suite and GPU-suite captures can have different timestamps or machines. Other languages are not shown for GPU because equivalent programs are not part of this suite.
- The GPU timing includes adapter initialization, pipeline creation, compute dispatch, synchronization, and readback. It measures end-to-end process behavior, not steady-state kernel throughput.
- Workload and data representation choices differ by language. The HTTP test is one minimal static response, not a full web framework comparison.
- These measurements describe this machine and these tool versions; they do not establish a universal language ranking.

## Reproduce

From the repository root on Windows, run `benchmarks\cross-language\run.ps1` for the CPU and HTTP suite, then `benchmarks\cross-language\run_gpu.ps1` for GPU versus CPU fallback. Both update this report.
