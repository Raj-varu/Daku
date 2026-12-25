# Daku examples

Start with the small samples below, then browse the older phase and runtime demonstrations in this directory. Run any source file with `daku run <file.daku>` from the repository root.

## Getting started

| Example | What it shows |
|---|---|
| [`getting-started/hello.daku`](getting-started/hello.daku) | Basic variables and console output |
| [`fib.daku`](fib.daku) | Functions, recursion, TypeScript-style annotations, and timing |
| [`math_utils.daku`](math_utils.daku) | Reusable math helpers |

## Servers and networking

| Example | What it shows |
|---|---|
| [`web/hello-server.daku`](web/hello-server.daku) | Smallest HTTP server example |
| [`web/static-route.daku`](web/static-route.daku) | A prebuilt text response registered at a URL path |
| [`http_server.daku`](http_server.daku) | HTTP response server |
| [`http_router.daku`](http_router.daku) | Route handling |
| [`express_style.daku`](express_style.daku) | Express-style routing API example |
| [`cors_demo.daku`](cors_demo.daku) | CORS configuration |
| [`tcp_server.daku`](tcp_server.daku) | TCP server |
| [`ws_server.daku`](ws_server.daku) | WebSocket server |

## Runtime and integrations

| Example | What it shows |
|---|---|
| [`db_test.daku`](db_test.daku) | Database API test/example |
| [`mongoose_demo.daku`](mongoose_demo.daku) | Mongoose-style database API example |
| [`dotenv_demo.daku`](dotenv_demo.daku) | Environment configuration API example |
| [`json_bench.daku`](json_bench.daku) | JSON workload |
| [`gpu_bench.daku`](gpu_bench.daku) | GPU workload example |
| [`gpu/compute-offload.daku`](gpu/compute-offload.daku) | GPU status, threshold-based compute demo, and CPU fallback |

The current GPU API exposes a built-in compute workload through `Daku.gpuCompute(n)`. It demonstrates WebGPU offloading and fallback behavior; it does not yet accept arbitrary user-defined GPU kernels. Set `gpu = "auto"`, `gpu = "true"`, or `gpu = "false"` in `daku.config` to select the mode. In auto mode, workloads below 100,000 elements stay on the CPU.

`app.static(path, body)` registers a constant text response for a URL path. It is a static route response, not a directory or file server. See [`web/static-route.daku`](web/static-route.daku).

## Compiler and optimization demonstrations

`egraph_demo.daku` and `phase2_*`, `phase3_*`, `phase4_*`, and `phase5_*` files are compiler/optimization tests and benchmarks. They are useful for exploring implementation behavior, but are not all intended as beginner tutorials.

## Run the tests

From the repository root, the CLI discovers files ending in `_test.daku`:

```sh
daku test examples
```

Some runtime examples start a server or depend on local services. Run those individually and read the comments in the source before using them. Do not commit real credentials in example configuration files.
