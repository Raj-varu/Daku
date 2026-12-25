# Daku Cross-Language Benchmark Suite

This suite compares Daku with Node.js/V8, Bun/JavaScriptCore, Rust, Java/HotSpot, and C++ on the same Windows host. It measures five CPU/runtime workloads, process startup, compilation, peak working set, and a minimal HTTP server. Deno is not included because it is not installed on the benchmark host.

## Workloads

| Workload | Operations | What it exercises |
|---|---:|---|
| `numeric` | 50,000,000 iterations | Integer loop and accumulation |
| `calls` | 10,000,000 calls | Function calls and integer arithmetic; optimizing compilers may inline the call |
| `array` | 1,000,000 pushes plus 1,000,000 reads | Dynamic array growth and traversal |
| `object` | 5,000,000 property writes and reads | Mutable record/property access |
| `hof` | 500,000 elements through map, filter, reduce | Higher-order functions and intermediate collection behavior |
| `gpu` (separate report) | 2,000,000 elements × 64 trig iterations | Daku GPU mode versus Daku CPU fallback; fixed runtime kernel |

Every implementation emits a workload label and checksum. The harness rejects missing or different checksums. Each process performs one workload payload. Warm-up process launches are followed by 15 measured process launches, rotated in randomized order. Runtime measurements are wall-clock process times, so they include process startup; separate tiny-program startup measurements and compiler wall times are also recorded. Peak working set is sampled from Windows process counters in separate runs.

This is a broad local comparison, not a claim that one language is universally faster. The workloads intentionally use features Daku currently supports; they do not cover browser APIs, garbage-collector pause behavior, or filesystem/database workloads. The HTTP test is a single minimal static response, not a complete web framework benchmark. Node and Bun are JavaScript runtimes, not separate languages. C++ uses the installed MSVC toolchain; Java uses OpenJDK 17.

## Run

From the repository root, use PowerShell:

```powershell
.\benchmarks\cross-language\run.ps1
```

The HTTP section uses the open-source `oha` load generator. If it is not installed in the suite's local tools folder, install it with `cargo install oha --root .\benchmarks\cross-language\tools --locked`.

The script builds native programs, runs the suite, and writes timestamped JSON and Markdown reports under `benchmarks/cross-language/reports/`. Use the exact tool versions and machine details embedded in the JSON when comparing runs. Do not compare measurements from different machines as if they were controlled head-to-head results.

The GPU workload is run separately because it only has a matching implementation in Daku's current suite. From the repository root, run:

```powershell
.\benchmarks\cross-language\run_gpu.ps1
```

This uses the same built-in `Daku.gpuCompute(2000000)` workload with `gpu = "true"` and `gpu = "false"`, verifies that a real GPU adapter is active before timing, checks stable checksums, and records repeated whole-process times. Results are written to [GPU_REPORT.md](GPU_REPORT.md) and [GPU_REPORT.json](GPU_REPORT.json). It does not claim a direct GPU comparison with Node, Bun, Rust, Java, or C++, which do not have equivalent GPU programs in this suite.

The latest run is also copied to [REPORT.md](REPORT.md) and [REPORT.json](REPORT.json).
