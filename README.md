<div align="center">
  <img src="assets/daku-logo.png" alt="Daku skull and brackets logo" width="180" />

  # Daku

  **An experimental backend language with JavaScript and TypeScript inspired syntax.**

  [Getting started](docs/GETTING_STARTED.md) · [Examples](examples/README.md) · [Benchmark report](benchmarks/cross-language/REPORT.md) · [Interactive report](benchmarks/cross-language/REPORT.html) · [VS Code extension](vscode-daku)
</div>

---

Daku is an experimental **backend programming language** implemented in Rust. It uses Oxc to parse JavaScript and TypeScript inspired syntax, lowers supported programs into Daku IR, applies optimization passes, and emits native code with Cranelift.

Daku is for server-side services and native command-line programs. It is **not a frontend language**: it does not run in browsers and has no DOM or browser UI runtime. Daku is also not a drop-in replacement for Node.js; it supports an evolving language subset and its own runtime APIs. Check the examples and current source before porting a JavaScript project.

## Quick start

You need [Rust](https://www.rust-lang.org/tools/install) 1.85 or newer. Clone the repository and build the CLI:

```sh
git clone https://github.com/Raj-varu/Daku.git
cd Daku
cargo build --release --workspace
```

Run a Daku source file:

```sh
# Windows PowerShell
.\target\release\daku.exe run examples\getting-started\hello.daku

# macOS / Linux
./target/release/daku run examples/getting-started/hello.daku
```

Create a project of your own:

```sh
# Run the daku executable from target/release (or add it to PATH)
daku init my-app
cd my-app
daku run main.daku
daku build main.daku
```

See the [installation and usage guide](docs/GETTING_STARTED.md) for platform-specific commands, the VS Code extension, and troubleshooting.

## Example projects

The [`examples/`](examples/README.md) directory contains small, focused programs for language basics, functions and arrays, HTTP and TCP servers, databases, and other runtime features. Start with [`hello.daku`](examples/getting-started/hello.daku), then see the [static HTTP route](examples/web/static-route.daku) and [GPU compute demo](examples/gpu/compute-offload.daku).

## Benchmark snapshot

The [benchmark report](benchmarks/cross-language/REPORT.md) puts the CPU, HTTP, and GPU-versus-CPU results together, including percentage comparisons against each CPU implementation; an [interactive HTML version](benchmarks/cross-language/REPORT.html) adds filters and a GPU comparison chart. On this machine, GPU mode was about 3.5× faster by median whole-process time for Daku's built-in compute workload. The CPU suite's Daku integer-loop median was 23.4 ms, and its minimal HTTP server handled about 76,000 requests/s. These are local measurements, not universal language rankings.

## Project map

| Path | Purpose |
|---|---|
| `crates/daku-frontend` | Parsing, module loading, and lowering |
| `crates/daku-ir` | Intermediate representation |
| `crates/daku-opt` | Optimization passes |
| `crates/daku-codegen` | Cranelift native code generation |
| `crates/daku-runtime` | Runtime values, I/O, HTTP, sockets, and other features |
| `crates/daku-cli` | `run`, `build`, `test`, `init`, `add`, and `migrate` commands |
| `examples` | Runnable `.daku` samples, grouped by topic |
| `benchmarks/cross-language` | Benchmark programs, scripts, and report |
| `vscode-daku` | Daku syntax highlighting and editor commands |

## Status and license

Daku is under active development. Syntax parsing does not imply every JavaScript or TypeScript feature is implemented. The repository currently has no license file; reuse and redistribution remain subject to the owner's rights.
