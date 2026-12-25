# Daku — Future Extensions & Roadmap

Authored for **Daku** (by **Raj Varu**).

---

## 1. `daku-gpu` — Automatic GPU Offloading (`wgpu` / WGSL)
- **Goal:** Automatically detect massive, data-parallel loops (100,000+ array/matrix ops with no cross-iteration dependencies), compile them to WGSL compute shaders, and dispatch them to DirectX 12, Vulkan, or Metal via pure-Rust `wgpu`.
- **Smart Cost Model:** Only offload when a GPU is available *and* `parallel_work > PCIe_transfer_overhead`; otherwise stay on ultra-optimized native CPU SIMD code.

## 2. VS Code Extension for `.daku`
- **Goal:** First-class IDE experience for `.daku` files.
- **Features:** TextMate syntax highlighting (JS + TS), real-time diagnostics powered by `oxc` (LSP), and one-click **Run with Daku** / **Build Native Binary** commands.

## 3. Native HTTP Server (`Daku.serve`) & `fetch()`
- **Goal:** Grow Daku's experimental native backend runtime for server APIs. Daku is not a browser frontend language or a drop-in Node.js/Bun replacement.
- **Stack:** Pure-Rust `tokio` + `hyper` async HTTP/1.1 & HTTP/2 server and client wired directly into Daku's runtime.

## 4. Package Manager (`daku add` & `daku.toml`)
- **Goal:** npm-compatible package resolution and lockfile management so `.daku` projects can import existing JS/TS libraries seamlessly.

## 5. Go-Style Cross-Compilation (`daku build --target ...`)
- **Goal:** Compile standalone native binaries for Windows (`x86_64-pc-windows-msvc`), Linux (`x86_64-unknown-linux-musl`), and macOS (`aarch64-apple-darwin`) from a single command.

## 6. `egglog` Superoptimizer Pass in `daku-opt`
- **Goal:** Integrate Rust's `egglog` (equality saturation / e-graphs, PLDI 2023 / CGO 2025) into `daku-opt` to explore all mathematically equivalent rewrites simultaneously and eliminate the compiler phase-ordering problem.

## 7. Full `StickyImmix` Generational GC & Test262 Conformance
- **Goal:** Upgrade `daku-runtime`'s lock-free arena heap to a full single-threaded `StickyImmix` mark-region collector (PLDI 2008) for long-running servers, and wire up the official ECMAScript **Test262** runner to track spec compliance.
