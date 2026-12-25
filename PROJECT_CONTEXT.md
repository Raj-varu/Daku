# Daku — Full Project Context & Engineering Reference

> **Share this file in any future session to restore full context on Daku.**

## 1. Identity & Core Vision
- **Language / Runtime Name:** Daku (`DAKU`)
- **Category:** Experimental backend programming language; not a frontend/browser language and no DOM or browser UI runtime.
- **Author:** Raj Varu
- **File Extension:** `.daku`
- **Dual-Mode Syntax:** `.daku` files automatically handle both plain untyped JavaScript and statically typed TypeScript syntax in a single pass via `oxc` (zero configuration).
- **Infrastructure Philosophy:** Go-style Ahead-of-Time (AOT) compilation to standalone native executables with a minimal pure-Rust runtime—no heavy VM, no JIT warmup, 100% pure Rust.
- **Performance Goal:** Improve Daku against representative, reproducible workloads. Treat benchmark results as workload- and machine-specific; do not promise that Daku is faster than another language on every task.
- **Smart GPU Offloading Rule:** Only auto-offload to GPU (`wgpu` / WGSL) when a GPU is present *and* the workload is large and data-parallel enough to beat PCIe memory-transfer overhead; otherwise stay on ultra-optimized native CPU code.

---

## 2. Workspace & Architecture (`e:\Projects\Daku`)

```text
e:\Projects\Daku\
├── Cargo.toml                  # Pure-Rust Cargo workspace (zero warnings)
├── README.md                   # Public overview & CLI usage
├── PROJECT_CONTEXT.md          # This full context & benchmark handoff file
├── crates/
│   ├── daku-ir/                # Typed IR (I64, F64, Bool, Str, Any, Void, ArrowFunction, Objects, Arrays)
│   ├── daku-frontend/          # `oxc` dual-mode JS/TS parser + recursive ES `import`/`export` module loader
│   ├── daku-opt/               # Pure-Rust IR optimizer:
│   │   ├── lib.rs              #   Constant folding, const propagation, 4x loop unrolling,
│   │   │                       #   SROA escape analysis, Loop-Idiom Recognition, pure-recurrence -> O(n) loop
│   │   └── closures.rs         #   Small-closure inlining, lambda lifting, HOF stream fusion (`map->filter->reduce`)
│   ├── daku-codegen/           # Pure-Rust Cranelift AOT native object generator + hardware Math intrinsics + ICs
│   ├── daku-runtime/           # Minimal pure-Rust staticlib runtime:
│   │   ├── value.rs            #   64-bit NaN-boxing with `u32` arena handles (zero raw-pointer UB)
│   │   ├── heap.rs             #   Lock-free single-threaded heap, Hidden Classes (Shapes), Monomorphic ICs,
│   │   │                       #   `PackedI64` unboxed arrays, vectorized bulk-push & 4-way SIMD sum
│   │   └── lib.rs              #   `console.log`, `Date.now`, `sleep`, `JSON.stringify`, `fs.readFileSync`/`writeFileSync`
│   └── daku-cli/               # Single-binary CLI: `daku build`, `daku run`, `daku test`
└── examples/
    ├── fib.daku                # Phase 1: Recursive Fibonacci benchmark
    ├── phase2_test.daku        # Phase 2: Objects, Shapes, Arrays verification
    ├── phase2_bench.daku       # Phase 2: 1M Array push+sum & 1M Object prop read/write benchmark
    ├── phase3_test.daku        # Phase 3: Arrow functions, closures, map/filter/reduce verification
    ├── phase3_bench.daku       # Phase 3: 10M Closure calls & 1M HOF pipeline benchmark
    ├── phase4_bench.daku       # Phase 4: 1M async/await, 10M Math intrinsics, JSON & File I/O
    ├── math_utils.daku         # Phase 5: Exported ES module
    └── phase5_test.daku        # Phase 5: Cross-file ES import + 10M `for`-loop benchmark
```

---

## 3. Research-Backed Design Decisions (5-Agent Research Synthesis)
1. **Value Representation:** Hybrid AOT unboxed primitives (`i64`/`f64`/`bool`) + 64-bit NaN-boxed `DakuValue` carrying `u32` arena handles (combines Static Hermes, Nova DOD, and Boa v0.21; avoids Rust strict-provenance UB).
2. **GC & Memory Management:** Static Escape Analysis + SROA (eliminates 30–70% of heap allocations at compile time) + single-threaded lock-free heap (designed to scale to `StickyImmix`).
3. **Object Model:** Static scalar replacement for non-escaping objects + Hidden Classes (Shapes) + data-driven Monomorphic Inline Caches (`PropIC`) with compile-time interned `u32` property keys.
4. **Arrays & Strings:** V8-style monotonic `Elements` kinds (`PackedI64` unboxed fast path + fallback `Values`) + 4-way unrolled SIMD reductions.
5. **Closures & Async:** Small-closure inlining, lambda lifting (captured vars in CPU registers), HOF stream fusion (`map → filter → reduce` in a single zero-alloc pass), and zero-cost `async`/`await` elision.
6. **Future Research Targets:** `egglog` equality saturation (PLDI 2023 / CGO 2025) and polyhedral auto-GPU offloading via `wgpu`/WGSL.

---

## 4. Benchmark Baseline

The reproducible cross-language benchmark suite and its current Windows report are in `benchmarks/cross-language/`. The report compares Daku, Node.js/V8, Bun/JavaScriptCore, Rust, Java/HotSpot, and C++/MSVC on CPU workloads, startup, memory, and a minimal static HTTP response. It includes run counts, exact tool versions, checksums, and limitations. Refer to that report for current benchmark numbers; earlier figures from other local runs are not directly comparable.

The project also contains a TechEmpower submission draft under `benchmarks/techempower/`. That draft is separate from the cross-language HTTP measurement and is not an official TechEmpower result.

**Pure-Daku Packages (`daku_modules/`):** `mongoose` (ODM), `cors`, and `dotenv`.
**Config (`daku.config`):** `gpu`, `http_cache`, `http_threads`, `throughput_handler`, `ram_threshold`, and `max_concurrent`.
**Other project components:** VS Code extension (`vscode-daku/`) and React documentation site (`website/`).
