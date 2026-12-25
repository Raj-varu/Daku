export const ARCHITECTURE_STAGES = [
  {
    step: 'STAGE 01',
    title: 'Dual-Mode Frontend (oxc)',
    desc: 'Parses the supported JavaScript and TypeScript-inspired backend language subset in a `.daku` source file.',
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
    title: '4. Backend HTTP Server',
    desc: 'Write supported Express-style routes and compile them AOT into a native HTTP service. Current benchmark numbers and limitations are published in the benchmark report.',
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
    desc: 'Explore the built-in TCP, UDP, and WebSocket server helpers. These are basic server APIs, not a general asynchronous networking framework.',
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
    title: '6. GPU Compute & daku.config',
    desc: 'Run Daku’s built-in data-parallel compute workload through wgpu when configured and available, with a CPU fallback. Arbitrary Daku functions are not compiled into custom GPU shaders.',
    filename: 'daku.config & gpu.daku',
    code: `# daku.config
gpu = "auto"   # "auto" | "true" | "false"

# gpu.daku
print(Daku.gpuInfo());
let checksum = Daku.gpuCompute(2000000); // built-in kernel; GPU or CPU fallback
print("GPU Checksum:", checksum);`,
  },
  {
    id: 'db',
    title: '7. Pure-Rust Embedded DB (redb)',
    desc: 'Embedded key/value persistence backed by the Rust redb store. See the benchmark report for workload-specific measurements.',
    filename: 'store.daku',
    code: `let db = Daku.kvOpen("app.redb");
Daku.kvSet(db, "author", "Raj Varu");
Daku.kvSet(db, "runtime", "Daku backend");

print(Daku.kvGet(db, "author"));
print(Daku.kvGet(db, "runtime"));`,
  },
  {
    id: 'migrate',
    title: '8. Migrate Node.js & Cross-Compile',
    desc: 'Try the current best-effort Node project migration helper and supported target build options. This is not a drop-in Node.js migration.',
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
  { cmd: 'daku add <pkg>', desc: 'Add a local module or create a package stub in daku_modules/ (no public registry yet)' },
  { cmd: 'daku migrate [dir]', desc: 'Try the current best-effort Node.js project migration helper' },
];

export const API_REFERENCE = [
  { api: 'print(...) / console.log(...)', desc: 'Zero-overhead native stdout printing for primitives, strings, objects & arrays' },
  { api: 'Daku.app() / app.get / app.post / app.listen', desc: 'Supported Express-style backend route registration and HTTP listener' },
  { api: 'Daku.serve(port, body)', desc: 'One-line static HTTP/1.1 Keep-Alive server' },
  { api: 'Daku.wsServe(port)', desc: 'Built-in basic WebSocket server helper' },
  { api: 'Daku.tcpServe(port) / Daku.udpServe(port)', desc: 'Basic raw TCP and UDP server helpers' },
  { api: 'Daku.gpuInfo() / Daku.gpuCompute(n)', desc: 'GPU info and a built-in compute workload with CPU fallback; not arbitrary user shaders' },
  { api: 'Daku.kvOpen / kvSet / kvGet', desc: 'Embedded Rust redb key/value storage' },
  { api: 'Math.abs / max / min / sqrt', desc: 'Compiled directly to hardware CPU instructions (iabs/smax/smin/sqrt)' },
  { api: 'JSON.stringify(val)', desc: 'Native pure-Rust JSON serializer for objects, arrays & primitives' },
  { api: 'fs.readFileSync / writeFileSync', desc: 'Native zero-overhead file I/O' },
  { api: 'async / await / Promise.resolve', desc: 'Selected async syntax support; behavior depends on the current compiler subset' },
];
