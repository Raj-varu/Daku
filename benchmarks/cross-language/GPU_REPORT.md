# Daku GPU compute benchmark

Generated: 2026-12-25T14:10:35.7443909+05:30

Host: 11th Gen Intel(R) Core(TM) i5-11300H @ 3.10GHz, 4 physical cores / 8 logical processors, 23.8 GiB RAM, Microsoft Windows 11 Home Single Language build 26300. GPU: NVIDIA GeForce GTX 1650 via Vulkan.

## Workload and timing

The same prebuilt Daku program calls `Daku.gpuCompute(2000000)` in both modes. It applies 64 sine/cosine iterations per element, then sums the output to an integer checksum. The only difference is `daku.config`: `gpu = "true"` or `gpu = "false"`.

Each timing is whole-process wall time, including startup. GPU times include adapter initialization, shader and pipeline creation, dispatch, synchronization, and readback. The program is launched 3 times per mode for warmup, then 15 times per mode in alternating randomized order. Daku build time for the benchmark source was 484.068 ms and is reported separately.

| Mode | Median ms | Mean ms | Std dev ms | Min ms | Max ms | Runs | Checksum |
|---|---:|---:|---:|---:|---:|---:|---:|
| GPU | 702.301 | 714.88 | 40.502 | 662.432 | 801.168 | 15 | 1948070 |
| CPU | 2447.045 | 2452.647 | 43.507 | 2408.794 | 2575.54 | 15 | 1948070 |

GPU mode was 3.48x faster than CPU fallback by median whole-process time on this host.

## Interpretation and limits

- GPU and CPU modes produced the same checksum, and the harness verifies equality and stability across every measured launch.
- This isolates the Daku runtime GPU API. Node.js, Bun, Java, and C++ do not have matching implementations in the existing suite, and the current Daku API runs a built-in kernel rather than arbitrary user-written GPU code. Do not compare this result directly with the suite's CPU workloads.
- Since each run is a fresh process, the GPU row includes adapter startup and per-call pipeline construction. It describes this API's end-to-end process cost, not steady-state kernel throughput.
- The harness checks `Daku.gpuInfo()` in forced-on mode before timing, so this run confirms a GPU adapter was active. If no adapter is available, the harness stops instead of labeling CPU fallback as GPU work.

## Samples

| Mode | Measured process times (ms) |
|---|---|
| GPU | 788.199, 738.499, 696.788, 690.608, 801.168, 734.813, 662.432, 749.215, 702.301, 684.942, 717.71, 673.785, 702.41, 679.797, 700.531 |
| CPU | 2456.737, 2502.017, 2423.815, 2447.045, 2452.291, 2476.116, 2415.255, 2575.54, 2417.121, 2428.202, 2450.453, 2428.367, 2424.385, 2408.794, 2483.563 |

