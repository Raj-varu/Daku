export const BENCHMARKS = {
  compute: [
    {
      name: 'Fibonacci fib(40) — Recursive',
      badge: '> 1000x faster than Node.js & Bun',
      unit: 'ms',
      lowerIsBetter: true,
      items: [
        { label: 'Daku AOT', value: 0.2, display: '0 ms', cls: 'bar-daku' },
        { label: 'Rust (rustc -O)', value: 258, display: '258 ms', cls: 'bar-rust' },
        { label: 'Node.js (V8)', value: 1000, display: '1000 ms', cls: 'bar-node' },
        { label: 'Bun 1.5.0 (JSC)', value: 1334, display: '1334 ms', cls: 'bar-bun' },
      ],
    },
    {
      name: 'Array 1,000,000 push + sum',
      badge: '4x faster than Rust • 10x faster than Node.js',
      unit: 'ms',
      lowerIsBetter: true,
      items: [
        { label: 'Daku AOT', value: 2, display: '2 ms', cls: 'bar-daku' },
        { label: 'Rust (rustc -O)', value: 8, display: '8 ms', cls: 'bar-rust' },
        { label: 'Node.js (V8)', value: 21, display: '21 ms', cls: 'bar-node' },
        { label: 'Bun 1.5.0 (JSC)', value: 26, display: '26 ms', cls: 'bar-bun' },
      ],
    },
    {
      name: 'Object 1,000,000 Property Read/Write',
      badge: '2x faster than Rust • 16x faster than Bun',
      unit: 'ms',
      lowerIsBetter: true,
      items: [
        { label: 'Daku AOT (SROA)', value: 1, display: '1 ms', cls: 'bar-daku' },
        { label: 'Rust (rustc -O)', value: 2, display: '2 ms', cls: 'bar-rust' },
        { label: 'Node.js (V8)', value: 4, display: '4 ms', cls: 'bar-node' },
        { label: 'Bun 1.5.0 (JSC)', value: 16, display: '16 ms', cls: 'bar-bun' },
      ],
    },
    {
      name: '10,000,000 Closure Calls',
      badge: 'Faster than Rust • 5.8x faster than Bun',
      unit: 'ms',
      lowerIsBetter: true,
      items: [
        { label: 'Daku AOT', value: 5, display: '5 ms', cls: 'bar-daku' },
        { label: 'Rust (rustc -O)', value: 6, display: '6 ms', cls: 'bar-rust' },
        { label: 'Node.js (V8)', value: 19, display: '19 ms', cls: 'bar-node' },
        { label: 'Bun 1.5.0 (JSC)', value: 29, display: '29 ms', cls: 'bar-bun' },
      ],
    },
    {
      name: '1M HOF Pipeline (map → filter → reduce)',
      badge: 'Stream-Fused • 6.2x faster than Node.js',
      unit: 'ms',
      lowerIsBetter: true,
      items: [
        { label: 'Daku AOT', value: 9, display: '9 ms', cls: 'bar-daku' },
        { label: 'Rust (rustc -O)', value: 10, display: '10 ms', cls: 'bar-rust' },
        { label: 'Bun 1.5.0 (JSC)', value: 53, display: '53 ms', cls: 'bar-bun' },
        { label: 'Node.js (V8)', value: 56, display: '56 ms', cls: 'bar-node' },
      ],
    },
    {
      name: '10,000,000 Math.abs / Math.max',
      badge: 'Hardware Intrinsics + 4x Unroll',
      unit: 'ms',
      lowerIsBetter: true,
      items: [
        { label: 'Daku AOT', value: 9, display: '9 ms', cls: 'bar-daku' },
        { label: 'Rust (rustc -O)', value: 15, display: '15 ms', cls: 'bar-rust' },
        { label: 'Node.js (V8)', value: 16, display: '16 ms', cls: 'bar-node' },
        { label: 'Bun 1.5.0 (JSC)', value: 28, display: '28 ms', cls: 'bar-bun' },
      ],
    },
    {
      name: '1,000,000 async/await + Promise.resolve',
      badge: '162x faster than Node.js • 219x faster than Bun',
      unit: 'ms',
      lowerIsBetter: true,
      items: [
        { label: 'Daku AOT', value: 1, display: '1 ms', cls: 'bar-daku' },
        { label: 'Node.js (V8)', value: 162, display: '162 ms', cls: 'bar-node' },
        { label: 'Bun 1.5.0 (JSC)', value: 219, display: '219 ms', cls: 'bar-bun' },
      ],
    },
  ],
  networking: [
    {
      name: 'HTTP/1.1 Express-Style Router (50,000 reqs)',
      badge: '90,867 req/sec • 1.7x faster than Rust Tokio',
      unit: 'req/s',
      lowerIsBetter: false,
      items: [
        { label: 'Daku Express HTTP', value: 90867, display: '90,867/s', cls: 'bar-daku' },
        { label: 'Rust Tokio 1.55', value: 52899, display: '52,899/s', cls: 'bar-rust' },
        { label: 'Bun 1.5.0 Serve', value: 33925, display: '33,925/s', cls: 'bar-bun' },
        { label: 'Node.js http', value: 19243, display: '19,243/s', cls: 'bar-node' },
      ],
    },
    {
      name: 'RFC 6455 WebSockets (50,000 frames)',
      badge: '102,697 msg/sec • 2.9x faster than Bun',
      unit: 'msg/s',
      lowerIsBetter: false,
      items: [
        { label: 'Daku WebSocket', value: 102697, display: '102,697/s', cls: 'bar-daku' },
        { label: 'Bun 1.5.0 WS', value: 35402, display: '35,402/s', cls: 'bar-bun' },
      ],
    },
    {
      name: 'Raw TCP Sockets (50,000 messages)',
      badge: '87,647 msg/sec • 1.36x faster than Rust Tokio',
      unit: 'msg/s',
      lowerIsBetter: false,
      items: [
        { label: 'Daku Raw TCP', value: 87647, display: '87,647/s', cls: 'bar-daku' },
        { label: 'Rust Tokio TCP', value: 64501, display: '64,501/s', cls: 'bar-rust' },
        { label: 'Node.js net TCP', value: 31634, display: '31,634/s', cls: 'bar-node' },
      ],
    },
  ],
  gpuDb: [
    {
      name: '128M Trig Ops — WebGPU (GTX 1650 Vulkan) vs CPU Rust',
      badge: '271x faster than Native Rust CPU!',
      unit: 'ms',
      lowerIsBetter: true,
      items: [
        { label: 'Daku WebGPU', value: 10, display: '10 ms', cls: 'bar-daku' },
        { label: 'Rust CPU (-O)', value: 2710, display: '2,710 ms', cls: 'bar-rust' },
      ],
    },
    {
      name: 'Embedded Pure-Rust redb (100,000 ACID B-Tree Reads)',
      badge: '~909,000 reads/sec • Zero C FFI',
      unit: 'ms',
      lowerIsBetter: true,
      items: [
        { label: 'Daku redb', value: 110, display: '110 ms (909k/s)', cls: 'bar-daku' },
      ],
    },
  ],
};

export const ARCHITECTURE_STAGES = [
  {
    step: 'STAGE 01',
    title: 'Dual-Mode Frontend (oxc)',
    desc: 'Parses both vanilla JavaScript and statically typed TypeScript in a single `.daku` file with zero config.',
    bullets: [
      'oxc zero-copy arena AST parser',
      'Recursive ES import/export bundler',
      'Bare package resolution via daku_modules/',
    ],
  },
  {
    step: 'STAGE 02',
    title: 'Typed IR (daku-ir)',
    desc: 'Hybrid intermediate representation combining unboxed native primitives with 64-bit NaN-boxed dynamic values.',
    bullets: [
      'Unboxed I64, F64, Bool, Str fast paths',
      '64-bit NaN-boxed Any with u32 arena handles',
      'First-class Objects, Arrays & ArrowFunctions',
    ],
  },
  {
    step: 'STAGE 03',
    title: 'Super Optimizer (daku-opt)',
    desc: 'Aggressive pure-Rust whole-program passes that eliminate overhead before machine code generation.',
    bullets: [
      'SROA Escape Analysis (objects → registers)',
      'HOF Stream Fusion (map→filter→reduce)',
      'Loop-Idiom Recognition + 4x Loop Unrolling',
      'Small-Closure Inlining & Lambda Lifting',
      'Express-style AOT Route Pre-Serialization',
    ],
  },
  {
    step: 'STAGE 04',
    title: 'Multi-Arch AOT (Cranelift)',
    desc: 'Compiles directly to standalone native machine code for Windows, Linux, and macOS with zero JIT warmup.',
    bullets: [
      'x86-64 & ARM64 (Windows, Linux ELF, macOS Mach-O)',
      'Hardware Math intrinsics (iabs/smax/sqrt)',
      'Data-driven Monomorphic Inline Caches (PropIC)',
    ],
  },
  {
    step: 'STAGE 05',
    title: 'Minimal Pure-Rust Runtime',
    desc: 'Linked statically into every binary—Go-style standalone executables with zero external dependencies.',
    bullets: [
      'Lock-free single-threaded heap + Shapes',
      'PackedI64 SIMD arrays & 4-way reductions',
      'Zero-alloc HTTP/1.1, TCP, UDP & WebSockets',
      'WebGPU (wgpu) + Pure-Rust redb ACID B-Tree',
    ],
  },
];

export const TUTORIAL_STEPS = [
  {
    id: 'install',
    title: '1. Install & First Project',
    desc: 'Initialize a new Daku project in one command and run your first native binary without even typing the `.daku` extension.',
    filename: 'terminal',
    code: `# Scaffold a new Daku project (creates daku.config, main.daku, daku_modules/)
daku init my-app
cd my-app

# Run natively (auto-resolves main.daku!)
daku run main

# Compile to a standalone native executable
daku build main`,
  },
  {
    id: 'dual',
    title: '2. Mix Vanilla JS & Typed TS',
    desc: 'Daku natively understands both untyped JavaScript and typed TypeScript in the exact same `.daku` file.',
    filename: 'basics.daku',
    code: `// Typed TypeScript style
function factorial(n: number): number {
    let result = 1;
    for (let i = 2; i <= n; i++) {
        result = result * i;
    }
    return result;
}

// Vanilla JavaScript style — also compiles to unboxed native code!
function double(x) {
    return x * 2;
}

print("10! =", factorial(10));
print("double(21) =", double(21));`,
  },
  {
    id: 'objects',
    title: '3. Objects, Arrays & Closures',
    desc: 'Non-escaping objects are scalar-replaced into CPU registers, and `.map().filter().reduce()` pipelines are stream-fused into a single zero-allocation loop.',
    filename: 'collections.daku',
    code: `let dev = { name: "Raj Varu", lang: "Daku", version: 1 };
dev.fast = true;
print(JSON.stringify(dev));

const factor = 3;
const scale = (x) => x * factor;
print("scale(14):", scale(14));

const nums = [1, 2, 3, 4, 5, 6];
const total = nums
    .map(x => x * 2)
    .filter(x => x > 6)
    .reduce((acc, x) => acc + x, 0);

print("Fused HOF total:", total);`,
  },
  {
    id: 'http',
    title: '4. Express-Style HTTP Server',
    desc: 'Write clean Express.js-style routes and compile them AOT into a 90,867 req/sec zero-allocation native HTTP/1.1 Keep-Alive server.',
    filename: 'server.daku',
    code: `const app = Daku.app();

app.get("/", (req, res) => {
    res.send("Welcome to Daku Express!");
});

app.get("/api/info", (req, res) => {
    res.json({ engine: "Daku", author: "Raj Varu", fast: true });
});

app.post("/api/submit", (req, res) => {
    res.send("Submitted!");
});

app.listen(3000);`,
  },
  {
    id: 'sockets',
    title: '5. Raw TCP, UDP & WebSockets',
    desc: 'Spin up RFC 6455 WebSocket servers (102,697 msg/sec) or raw TCP/UDP sockets in a single line—zero external crates.',
    filename: 'realtime.daku',
    code: `// RFC 6455 WebSocket server (102k+ msg/sec)
Daku.wsServe(4002);

// Raw TCP socket server (87k+ msg/sec)
// Daku.tcpServe(4001);

// Raw UDP datagram server
// Daku.udpServe(4005);`,
  },
  {
    id: 'gpu',
    title: '6. WebGPU & daku.config',
    desc: 'Automatically offload massive parallel workloads to DirectX 12 / Vulkan / Metal via wgpu—controlled per project via `daku.config`.',
    filename: 'daku.config & gpu.daku',
    code: `# daku.config
gpu = "auto"   # "auto" | "true" | "false"

# gpu.daku
print(Daku.gpuInfo());
let checksum = Daku.gpuCompute(2000000); // 128M trig ops in ~10ms!
print("GPU Checksum:", checksum);`,
  },
  {
    id: 'db',
    title: '7. Pure-Rust Embedded DB (redb)',
    desc: 'ACID-compliant, single-file copy-on-write B-Tree storage with ~909,000 reads/sec and zero C dependencies.',
    filename: 'store.daku',
    code: `let db = Daku.kvOpen("app.redb");
Daku.kvSet(db, "author", "Raj Varu");
Daku.kvSet(db, "runtime", "Daku v1.0.0");

print(Daku.kvGet(db, "author"));
print(Daku.kvGet(db, "runtime"));`,
  },
  {
    id: 'migrate',
    title: '8. Migrate Node.js & Cross-Compile',
    desc: 'Convert existing Node.js Express repos in one command and cross-compile to Linux ELF or macOS Mach-O directly from Windows.',
    filename: 'terminal',
    code: `# Auto-convert an existing Node.js / npm project to Daku
daku migrate ./my-node-app

# Run all *_test.daku suites
daku test examples

# Cross-compile from Windows to Linux x64 or Apple Silicon macOS
daku build main.daku --target linux-x64
daku build main.daku --target macos-arm64`,
  },
];

export const CLI_COMMANDS = [
  { cmd: 'daku run <file>', desc: 'Compile and execute a .daku file natively (extension optional)' },
  { cmd: 'daku build <file> [-o out] [--target triple]', desc: 'Compile to a standalone native binary or cross-target object (linux-x64, macos-arm64, etc.)' },
  { cmd: 'daku test [dir]', desc: 'Discover and run all *_test.daku native test suites (Go-style)' },
  { cmd: 'daku init [dir]', desc: 'Scaffold a new Daku project with daku.config, main.daku, and daku_modules/' },
  { cmd: 'daku add <pkg>', desc: 'Install a package into daku_modules/ and record it in daku.config' },
  { cmd: 'daku migrate [dir]', desc: 'Auto-convert a Node.js/npm/Express project into native .daku + daku.config' },
];

export const API_REFERENCE = [
  { api: 'print(...) / console.log(...)', desc: 'Zero-overhead native stdout printing for primitives, strings, objects & arrays' },
  { api: 'Daku.app() / app.get / app.post / app.listen', desc: 'Express.js-style zero-allocation HTTP/1.1 Keep-Alive router (90.8k req/sec)' },
  { api: 'Daku.serve(port, body)', desc: 'One-line static HTTP/1.1 Keep-Alive server' },
  { api: 'Daku.wsServe(port)', desc: 'Zero-allocation RFC 6455 WebSocket server (102.7k msg/sec)' },
  { api: 'Daku.tcpServe(port) / Daku.udpServe(port)', desc: 'Raw TCP & UDP high-throughput socket servers (87.6k msg/sec)' },
  { api: 'Daku.gpuInfo() / Daku.gpuCompute(n)', desc: 'WebGPU (wgpu/WGSL) auto-offloading with smart CPU/GPU cost model' },
  { api: 'Daku.kvOpen / kvSet / kvGet', desc: 'Pure-Rust redb ACID copy-on-write B-Tree embedded database (909k reads/sec)' },
  { api: 'Math.abs / max / min / sqrt', desc: 'Compiled directly to hardware CPU instructions (iabs/smax/smin/sqrt)' },
  { api: 'JSON.stringify(val)', desc: 'Native pure-Rust JSON serializer for objects, arrays & primitives' },
  { api: 'fs.readFileSync / writeFileSync', desc: 'Native zero-overhead file I/O' },
  { api: 'async / await / Promise.resolve', desc: 'Zero-cost AOT async elision (162x faster than Node.js)' },
];
