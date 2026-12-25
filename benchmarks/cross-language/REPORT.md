# Daku Cross-Language Benchmark Report

Generated: 2026-12-25T13:23:56.6620328+05:30

Host: 11th Gen Intel(R) Core(TM) i5-11300H @ 3.10GHz, 4 cores / 8 threads, 23.8 GiB RAM, Microsoft Windows 11 Home Single Language build 26300.

The separate Daku GPU-versus-CPU compute benchmark and its raw data are in [GPU_REPORT.md](GPU_REPORT.md) and [GPU_REPORT.json](GPU_REPORT.json). Run it with `benchmarks/cross-language/run_gpu.ps1` on a host with a supported GPU.

## Runtime (wall-clock process time; lower is better)

| Workload | Implementation | Median ms | Mean ms | Std dev ms | Min ms | Max ms | Checksum |
|---|---|---:|---:|---:|---:|---:|---:|
| numeric | Daku | 23.429 | 24.434 | 3.839 | 21.699 | 37.449 | 1249999975000000 |
| numeric | Node.js/V8 | 113.367 | 117.699 | 11.843 | 106.87 | 150.314 | 1249999975000000 |
| numeric | Bun/JSC | 73.518 | 75.489 | 4.046 | 71.107 | 83.802 | 1249999975000000 |
| numeric | Rust | 11.78 | 12.521 | 1.7 | 10.3 | 16.045 | 1249999975000000 |
| numeric | Java/HotSpot | 119.423 | 120.889 | 12.876 | 102.917 | 149.855 | 1249999975000000 |
| numeric | C++/MSVC | 23.996 | 25.055 | 2.879 | 21.912 | 32.723 | 1249999975000000 |
| calls | Daku | 22.118 | 22.518 | 1.471 | 21.584 | 27.574 | 149999995000000 |
| calls | Node.js/V8 | 72.984 | 74.151 | 4.068 | 70.127 | 87.371 | 149999995000000 |
| calls | Bun/JSC | 40.238 | 41.504 | 4.353 | 38.215 | 55.452 | 149999995000000 |
| calls | Rust | 11.024 | 11.366 | 1.06 | 10.703 | 14.973 | 149999995000000 |
| calls | Java/HotSpot | 109.734 | 111.008 | 9.425 | 99.175 | 136.127 | 149999995000000 |
| calls | C++/MSVC | 12.851 | 13.471 | 2.738 | 12.107 | 23.288 | 149999995000000 |
| array | Daku | 14.076 | 14.863 | 2.678 | 12.637 | 23.442 | 499999500000 |
| array | Node.js/V8 | 82.378 | 84.885 | 7.719 | 75.512 | 101.158 | 499999500000 |
| array | Bun/JSC | 39.509 | 39.675 | 2.536 | 35.814 | 44.955 | 499999500000 |
| array | Rust | 17.894 | 18.022 | 1.499 | 16.383 | 21.762 | 499999500000 |
| array | Java/HotSpot | 134.995 | 137.456 | 16.723 | 118.789 | 190.092 | 499999500000 |
| array | C++/MSVC | 15.224 | 15.841 | 1.948 | 13.889 | 21.57 | 499999500000 |
| object | Daku | 13.818 | 14.054 | 0.76 | 13.207 | 15.91 | 12500032500000 |
| object | Node.js/V8 | 66.973 | 67.746 | 2.715 | 64.401 | 73.609 | 12500032500000 |
| object | Bun/JSC | 32.014 | 32.273 | 1.195 | 30.908 | 35.706 | 12500032500000 |
| object | Rust | 10.874 | 11.22 | 0.815 | 10.477 | 13.024 | 12500032500000 |
| object | Java/HotSpot | 98.583 | 99.122 | 5.141 | 90.884 | 107.053 | 12500032500000 |
| object | C++/MSVC | 11.496 | 11.471 | 0.362 | 10.903 | 11.99 | 12500032500000 |
| hof | Daku | 13.197 | 13.199 | 0.788 | 12.166 | 15.479 | 187499250000 |
| hof | Node.js/V8 | 84.072 | 88.294 | 12.817 | 78.635 | 128.551 | 187499250000 |
| hof | Bun/JSC | 38.902 | 39.79 | 2.216 | 37.69 | 44.814 | 187499250000 |
| hof | Rust | 13.988 | 14.193 | 0.808 | 13.348 | 16.299 | 187499250000 |
| hof | Java/HotSpot | 140.236 | 148.958 | 22.177 | 130.12 | 210.373 | 187499250000 |
| hof | C++/MSVC | 20.768 | 21.123 | 1.412 | 19.864 | 24.859 | 187499250000 |

## Fresh-process startup (after warmups)

| Implementation | Median ms | p10 ms | p90 ms | Runs |
|---|---:|---:|---:|---:|
| Rust | 13.176 | 11.82 | 33.621 | 15 |
| C++/MSVC | 39.944 | 17.742 | 269.91 | 15 |
| Node.js/V8 | 74.839 | 69.07 | 83.962 | 15 |
| Java/HotSpot | 107.048 | 92.377 | 125.65 | 15 |
| Bun/JSC | 26.519 | 23.892 | 51.334 | 15 |
| Daku AOT | 14.06 | 12.404 | 23.27 | 15 |

## Peak working set

| Workload | Implementation | Median peak MiB | Runs |
|---|---|---:|---:|
| numeric | Daku | 4.2 | 5 |
| numeric | Node.js/V8 | 40.27 | 5 |
| numeric | Bun/JSC | 15.2 | 5 |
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
| array | Rust | 13.2 | 5 |
| array | Java/HotSpot | 82.84 | 5 |
| array | C++/MSVC | 11.58 | 5 |
| object | Daku | 4.2 | 5 |
| object | Node.js/V8 | 40.05 | 5 |
| object | Bun/JSC | 16.59 | 5 |
| object | Rust | 3.9 | 5 |
| object | Java/HotSpot | 39.3 | 5 |
| object | C++/MSVC | 3.95 | 5 |
| hof | Daku | 8.24 | 5 |
| hof | Node.js/V8 | 63.49 | 5 |
| hof | Bun/JSC | 34.26 | 5 |
| hof | Rust | 11.84 | 5 |
| hof | Java/HotSpot | 88.96 | 5 |
| hof | C++/MSVC | 12.26 | 5 |

## HTTP static response throughput and latency

GET /plaintext returning Hello, World!; oha oha 1.17.0, 64 persistent connections, 4 oha worker threads, 1 s warmup, three 4 s runs. Higher requests/s and lower latency are better.

| Implementation | Median req/s | Median p50 ms | Median p95 ms | Median p99 ms | Requests | Errors |
|---|---:|---:|---:|---:|---:|---:|
| Daku AOT | 75996.6 | 0.802 | 1.144 | 1.455 | 841417 | 0 |
| Node.js/V8 | 26231.4 | 2.233 | 3.664 | 4.577 | 314544 | 0 |
| Bun/JSC | 44339.8 | 1.291 | 1.996 | 2.598 | 465189 | 0 |
| Rust | 79910.7 | 0.751 | 1.106 | 1.544 | 862693 | 0 |
| Java/HotSpot | 44482.5 | 1.282 | 2.555 | 3.73 | 472292 | 0 |
| C++/MSVC | 81417.5 | 0.719 | 1.097 | 1.784 | 980557 | 0 |

## Compile/build wall time

| Language | Workload/source | Build ms |
|---|---|---:|
| Daku | numeric | 428.856 |
| Daku | calls | 427.372 |
| Daku | array | 493.93 |
| Daku | object | 468.811 |
| Daku | hof | 506.313 |
| Daku | startup | 467.292 |
| Daku | HTTP server | 435.116 |
| Rust | HTTP server | 1830.7 |
| C++/MSVC | HTTP server | 3739.111 |
| Rust | all (single source) | 1541.44 |
| C++/MSVC | all (single source) | 3757.092 |
| Java/HotSpot | all (single source) | 671.376 |

Node.js and Bun parse/JIT the JavaScript program at runtime, so a standalone ahead-of-time build time does not apply. Daku build time is per workload source; Rust, Java, and C++ compile one source containing all workloads. These build times are useful local measurements but are not directly comparable because source size and compiler pipelines differ.

## Interpretation and limitations

- Runtime rows include process launch and the full benchmark payload. They are not a pure in-process nanosecond/op measurement.
- Each sample starts a fresh process. 2 warm-up launches per workload are discarded; 15 measured launch orders are randomized. The process payload is one large batch; Node/Bun/HotSpot can optimize hot code within it.
- Daku timers are not used; checksums are exact and output is outside the measured loop. This avoids Date.now() resolution bias and per-iteration stdout costs.
- Array/Object representation choices differ across languages. Java uses ArrayList<Long> for a growable collection and a class instance for properties; Rust/C++ use Vec/vector and structs; JS/Daku use dynamic arrays/objects. This is an implementation comparison, not an apples-to-apples data-layout comparison.
- Peak working set is sampled separately at approximately 1 ms while each process runs; very brief peaks can still be missed.
- HTTP tests compare one minimal static server per runtime; they are not full framework or TechEmpower results. Windows localhost networking and the common oha client are part of this measurement.
- This run does not cover filesystem, database, GC pause distributions, or multi-machine results.
- For stable public claims, repeat on a second machine and compare across several days. Report both unweighted workload results and the exact workload/version metadata.
