# Install and use Daku

Daku is an experimental **backend programming language**, not a frontend/browser language. It currently installs from source. You need Rust 1.85 or newer and Git. The compiler builds native executables, so the generated program runs without the Daku compiler after it has been built (unless it depends on external files or services).

## 1. Get the source and build the compiler

```sh
git clone https://github.com/Raj-varu/Daku.git
cd Daku
cargo build --release --workspace
```

The CLI is written to `target/release/daku.exe` on Windows and `target/release/daku` on macOS and Linux.

### Windows PowerShell

Run commands from the repository root:

```powershell
.\target\release\daku.exe --help
.\target\release\daku.exe run examples\getting-started\hello.daku
```

To use `daku` from any folder, add the absolute path to `Daku\target\release` to your user `Path`, then open a new terminal. Or copy the executable into a directory already on `Path`.

### macOS / Linux

```sh
./target/release/daku --help
./target/release/daku run examples/getting-started/hello.daku
```

To call it from any directory, add the absolute `Daku/target/release` path to your shell `PATH` and start a new shell. For example, with Bash or Zsh:

```sh
export PATH="$PWD/target/release:$PATH"
```

That command only changes `PATH` for the current shell. Add it to your shell profile if you want it to persist.

## 2. Create a project

Use `daku init` to create a starter project:

```sh
daku init my-app
cd my-app
```

It creates:

```text
my-app/
├── daku.config
├── daku_modules/
└── main.daku
```

Edit `main.daku`, then run or build it:

```sh
daku run main.daku
daku build main.daku
```

`run` compiles and immediately launches the program, caching generated artifacts under `.daku/cache/`. `build` writes a native executable to `dist/` by default. Use `daku build --help` to see options for an explicit output path, target, and debug symbols.

## 3. Write and run a program

Create `main.daku`:

```js
function greet(name: string): string {
    return `Hello, ${name}!`;
}

console.log(greet("Daku"));
```

Run it with:

```sh
daku run main.daku
```

Daku accepts JavaScript and TypeScript inspired syntax, but only a subset is implemented. The examples in [`../examples/README.md`](../examples/README.md) are the best guide to currently supported features. Some APIs are Daku runtime APIs rather than Node.js APIs.

## CLI reference

| Command | What it does |
|---|---|
| `daku run <file.daku>` | Compile and run a file |
| `daku build <file.daku>` | Compile a native executable |
| `daku test [directory]` | Find and run `*_test.daku` files (defaults to `examples`) |
| `daku init [directory]` | Create a starter Daku project |
| `daku add <package-or-path>` | Add a module under `daku_modules/` |
| `daku migrate [directory]` | Try the current Node.js project migration helper |
| `daku clean` | Remove local Daku caches and `dist/` |

Run `daku --help` or `daku <command> --help` for the CLI options in your build.

## VS Code

The repository includes a small extension with syntax highlighting and Run/Build editor commands. Build the compiler first and make sure `daku` is on `PATH` so the extension's terminal commands can find it.

From the repository root, package and install the extension with the VS Code command-line tools:

```sh
cd vscode-daku
npx --yes @vscode/vsce package
code --install-extension daku-lang-0.1.0.vsix
```

Open a `.daku` file. Use the play button or `Ctrl+Alt+R` to run it; use the build button in the editor title to create a native executable. On macOS, VS Code may use `Cmd+Alt+R` depending on keybinding settings. If `code` is not available, install the generated VSIX from VS Code's Extensions view using **Install from VSIX...**.

## Benchmarks

The benchmark suite and recorded comparison are in [`../benchmarks/cross-language/`](../benchmarks/cross-language/README.md). Benchmark numbers depend on machine, compiler versions, options, and workload; read the report methodology before drawing comparisons.

## GPU compute example

The [`compute-offload.daku`](../examples/gpu/compute-offload.daku) sample prints the detected GPU status and runs Daku's built-in compute workload. Configure the `gpu` value in the project-root `daku.config`:

```toml
gpu = "auto" # or "true" to request GPU use, or "false" to force CPU
```

In `auto` mode, workloads under 100,000 elements use the CPU; larger workloads try the available GPU and fall back to the CPU if no GPU is available. The current API demonstrates offloading with a built-in workload. It does not yet compile arbitrary Daku functions into user-authored GPU kernels.

## Static HTTP route example

Run [`static-route.daku`](../examples/web/static-route.daku), then visit `http://127.0.0.1:3010/hello`:

```sh
daku run examples/web/static-route.daku
```

`app.static(path, body)` registers a constant text response at that route. It does not serve files from a directory.

## Troubleshooting

- **`cargo` is not recognized:** install Rust using [rustup](https://www.rust-lang.org/tools/install), then open a new terminal.
- **A native compiler dependency fails to build:** install the platform's C/C++ build tools. On Windows, install Visual Studio Build Tools with the C++ workload.
- **`daku` is not recognized:** run the CLI using its full `target/release` path or add that directory to `PATH`.
- **A JavaScript/TypeScript feature fails:** Daku's parser accepts broad syntax, but code generation and runtime support are a smaller subset. Check existing examples and open an issue with a minimal `.daku` reproduction.
- **VS Code cannot find the command:** make sure Daku's release directory is on `PATH` and restart VS Code so it inherits the updated environment.
