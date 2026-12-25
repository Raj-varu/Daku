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
| `gpu` | 2,000,000 elements × 64 trig iterations | Daku GPU mode versus Daku CPU fallback; fixed runtime kernel, included in the unified report |

Each CPU implementation emits a workload label and checksum; the CPU harness rejects missing or different checksums. Each process performs one workload payload. Warm-up launches are followed by 15 measured launches in randomized order. Runtime measurements include process startup; tiny-program startup, compile time, and peak working set are also recorded. The GPU harness separately checks that a real adapter is active and that GPU and CPU fallback checksums match.

This is a broad local comparison, not a claim that one language is universally faster. The workloads intentionally use features Daku currently supports; they do not cover browser APIs, garbage-collector pause behavior, or filesystem/database workloads. The HTTP test is a single minimal static response, not a complete web framework benchmark. Node and Bun are JavaScript runtimes, not separate languages. C++ uses the installed MSVC toolchain; Java uses OpenJDK 17.

## Run

From the repository root, use PowerShell:

```powershell
.\benchmarks\cross-language\run.ps1
```

The HTTP section uses the open-source `oha` load generator. If it is not installed in the suite's local tools folder, install it with `cargo install oha --root .\benchmarks\cross-language\tools --locked`.

The scripts update one canonical report in three formats: readable Markdown (`REPORT.md`), interactive self-contained HTML (`REPORT.html`), and combined raw data (`REPORT.json`). It includes percentage time comparisons for Daku against each CPU implementation, plus throughput and p95 latency comparisons for HTTP. Positive means Daku used less time or had higher throughput; negative means the comparator performed better. The HTML page has workload and implementation filters, a GPU/CPU comparison chart, and expandable methodology tables. Download `REPORT.html` and open it in a browser for the interactive view; GitHub displays the Markdown version in the repository.

The GPU workload is run separately because it only has a matching implementation in Daku's current suite. After the CPU suite, run:

```powershell
.\benchmarks\cross-language\run_gpu.ps1
```

This uses the same built-in `Daku.gpuCompute(2000000)` workload with `gpu = "true"` and `gpu = "false"`, verifies that a real GPU adapter is active before timing, requires matching stable checksums, and records repeated whole-process times. It merges the result into the same `REPORT.md`, `REPORT.html`, and `REPORT.json` files. It does not claim a direct GPU comparison with Node, Bun, Rust, Java, or C++, which do not have equivalent GPU programs in this suite.

Run either suite again to refresh that suite's data while retaining the latest results from the other suite. The report records the CPU and GPU run timestamps separately because the suites run independently.
