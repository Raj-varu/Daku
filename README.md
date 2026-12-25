# Daku

Daku is an experimental JavaScript-like and TypeScript-like language implemented in Rust. It compiles supported `.daku` programs ahead of time into standalone native executables and includes a small runtime for dynamic values, arrays, objects, and selected I/O and server features.

Daku is **not** a browser runtime or a drop-in implementation of all JavaScript APIs. The frontend uses Oxc to parse JavaScript and TypeScript syntax, while the current IR and code generator implement a smaller, evolving language subset.

## Project layout

| Path | Purpose |
|---|---|
| `crates/daku-frontend` | Oxc parsing, module loading, and lowering into Daku IR |
| `crates/daku-ir` | Typed intermediate representation |
| `crates/daku-opt` | Constant folding, scalar replacement, loop transforms, closure/HOF lowering, and equality saturation |
| `crates/daku-codegen` | Cranelift-based native object generation |
| `crates/daku-runtime` | Values, heap, I/O, HTTP, sockets, database, and GPU support |
| `crates/daku-cli` | `daku build`, `daku run`, and `daku test` commands |
| `examples` | Small language, runtime, and server examples |
| `benchmarks/cross-language` | Reproducible Daku, Node, Bun, Rust, Java, and C++ benchmark suite |
| `vscode-daku` | VS Code syntax and command extension |

## Build and run

Requires Rust 1.85 or newer for the 2024 edition workspace.

```powershell
cargo build --release --workspace
.\target\release\daku.exe run examples\fib.daku
.\target\release\daku.exe build examples\phase5_test.daku
.\target\release\daku.exe test examples
```

`daku run` compiles the selected source and launches the resulting native executable. Use `daku build` when you want to build a standalone executable for later runs.

## Benchmark snapshot

The current local benchmark report is [benchmarks/cross-language/REPORT.md](benchmarks/cross-language/REPORT.md), with raw measurements and environment metadata in [REPORT.json](benchmarks/cross-language/REPORT.json). The suite checks matching outputs and reports runtime, startup, build time, peak working set, HTTP throughput, and latency.

Median process-level runtime in milliseconds on the report machine:

| Workload | Daku | Node/V8 | Bun/JSC | Rust | Java | C++ |
|---|---:|---:|---:|---:|---:|---:|
| Integer loop | 23.4 | 113.4 | 73.5 | 11.8 | 119.4 | 24.0 |
| Function calls | 22.1 | 73.0 | 40.2 | 11.0 | 109.7 | 12.9 |
| Array push and sum | 14.1 | 82.4 | 39.5 | 17.9 | 135.0 | 15.2 |
| Object read and write | 13.8 | 67.0 | 32.0 | 10.9 | 98.6 | 11.5 |
| `map → filter → reduce` | 13.2 | 84.1 | 38.9 | 14.0 | 140.2 | 20.8 |

Minimal HTTP server median throughput was **75,997 requests/s for Daku**, **26,231 for Node**, **44,340 for Bun**, **79,911 for Rust**, **44,483 for Java**, and **81,418 for C++**.

These measurements are a single-machine baseline, not a universal language ranking. Runtime times include process launch; array and object representations differ between implementations; and the HTTP case measures one static response rather than complete frameworks. See the report for the exact versions, run counts, checksums, latency percentiles, memory figures, and limitations.

### Run the benchmark suite

On Windows, from the project root:

```powershell
cargo build --release --workspace
cargo install oha --root .\benchmarks\cross-language\tools --locked
.\benchmarks\cross-language\run.ps1
```

Node.js, Bun, Java, and the Visual Studio C++ build tools must also be installed. See the [benchmark suite README](benchmarks/cross-language/README.md) for workloads, setup, and interpretation.

## License

No license has been specified yet. Until one is added, reuse and redistribution are subject to the repository owner's rights.
