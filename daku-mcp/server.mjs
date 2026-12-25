#!/usr/bin/env node
/**
 * Daku v0.1.0 — Experimental Backend Language MCP Server
 * Authored for Daku (by Raj Varu).
 *
 * Exposes Daku's complete language docs, API reference, working examples,
 * and live native `daku run` / `daku build` execution over standard MCP stdio (JSON-RPC 2.0).
 */

import fs from 'node:fs';
import path from 'node:path';
import os from 'node:os';
import { execFileSync } from 'node:child_process';
import readline from 'node:readline';

const DAKU_ROOT = path.resolve(path.dirname(new URL(import.meta.url).pathname.replace(/^\/([A-Za-z]:)/, '$1')), '..');
const DAKU_EXE = path.join(DAKU_ROOT, 'target', 'release', process.platform === 'win32' ? 'daku.exe' : 'daku');

const API_REFERENCE = `# Daku v0.1.0 — Experimental Backend Language Reference

Daku is a Rust-based native backend language with JavaScript/TypeScript-inspired syntax. It is not a frontend or browser language and has no DOM runtime. The language and APIs are experimental; consult the source and examples for the supported subset.

## File Extension & Syntax
- Extension: \`.daku\` (optional in CLI: \`daku run hello\` auto-resolves \`hello.daku\`)
- Dual-Mode: Mix plain vanilla JavaScript (\`function add(a, b) { return a + b; }\`) and statically typed TypeScript (\`function add(a: number, b: number): number { ... }\`) in the same file.
- Supports: \`let\`, \`const\`, \`function\`, arrow functions \`(x) => x * 2\`, closures, \`if/else\`, \`for\`, \`while\`, objects \`{ a: 1 }\`, arrays \`[1, 2]\`, \`.push()\`, \`.length\`, \`.map()\`, \`.filter()\`, \`.reduce()\`, \`async/await\`, ES \`import/export\`, bare package imports from \`daku_modules/\`.

## Built-in Runtime APIs
- Output: \`print(...)\`, \`console.log(...)\`
- Backend HTTP:
  - \`const app = Daku.app();\`
  - \`app.static("/hello", "Hello!");\` — constant text response route
  - \`app.get("/path", (req, res) => { res.send("ok"); });\`
  - \`app.get("/api", (req, res) => { res.json({ ok: true }); });\`
  - \`app.post("/submit", (req, res) => { res.send("done"); });\`
  - \`app.listen(3000);\`
- Raw Sockets & WebSockets:
  - \`Daku.wsServe(4002)\` — basic WebSocket server helper
  - \`Daku.tcpServe(4001)\` — basic TCP server helper
  - \`Daku.udpServe(4005)\` — Raw UDP datagram server
- WebGPU Compute (\`wgpu\` + WGSL):
  - \`Daku.gpuInfo()\` — Active GPU adapter & mode
  - \`Daku.gpuCompute(n)\` — built-in compute workload with CPU fallback; no arbitrary user shaders
- Embedded key/value storage (\`redb\`):
  - \`let db = Daku.kvOpen("app.redb");\`
  - \`Daku.kvSet(db, "key", "value");\`
  - \`Daku.kvGet(db, "key");\`
- Core Built-ins:
  - \`JSON.parse(str)\` — JSON parsing
  - \`JSON.stringify(val)\`
  - \`Math.abs(x)\`, \`Math.max(a, b)\`, \`Math.min(a, b)\`, \`Math.sqrt(x)\`
  - \`Date.now()\`, \`sleep(ms)\`, \`Promise.resolve(val)\`
  - \`fs.writeFileSync(path, content)\`, \`fs.readFileSync(path)\`

## Pure-Daku Packages (\`daku_modules/\`)
- \`import { connect, create, findById } from "mongoose";\` — Pure-Daku Mongoose ODM
- \`import { cors } from "cors";\` — Zero-cost startup-baked CORS (\`cors("*");\`)
- \`import { config, get } from "dotenv";\` — Lock-free \`.env\` loader

## Project Config (\`daku.config\`)
\`\`\`toml
gpu = "auto"              # "auto" | "true" | "false"
http_cache = "auto"       # "auto" | "true" | "false"
http_threads = "auto"     # "auto" | integer core count
throughput_handler = "auto"
ram_threshold = 70        # 10..95 (%)
max_concurrent = 10000
\`\`\`

## CLI Commands
- \`daku run <file>\` — Compile & run natively
- \`daku build <file> [--target linux-x64|macos-arm64|windows-x64]\` — Build standalone binary / cross-target object
- \`daku test [dir]\` — Run all \`*_test.daku\` suites
- \`daku init [dir]\` — Scaffold new Daku project
- \`daku add <pkg>\` — Install package into \`daku_modules/\`
- \`daku migrate [dir]\` — best-effort migration helper with limited coverage
`;

const TOOLS = [
  {
    name: 'daku_get_docs',
    description: 'Get the Daku v0.1.0 experimental backend language architecture, benchmark context, and project notes.',
    inputSchema: { type: 'object', properties: {} },
  },
  {
    name: 'daku_get_api_reference',
    description: 'Get the current syntax subset, backend runtime APIs, daku.config options, and CLI commands.',
    inputSchema: { type: 'object', properties: {} },
  },
  {
    name: 'daku_get_examples',
    description: 'List all working .daku example files or read a specific example file by name (e.g. "fib.daku", "express_style.daku").',
    inputSchema: {
      type: 'object',
      properties: {
        filename: { type: 'string', description: 'Optional example filename to read (omit to list all examples)' },
      },
    },
  },
  {
    name: 'daku_run_code',
    description: 'Compile and execute a snippet of Daku (.daku) code natively using the Daku v0.1.0 backend compiler and return its output.',
    inputSchema: {
      type: 'object',
      properties: {
        code: { type: 'string', description: 'Daku source code to compile and run' },
      },
      required: ['code'],
    },
  },
  {
    name: 'daku_build_file',
    description: 'Compile a .daku file into a standalone native binary (with optional cross-compilation target like linux-x64 or macos-arm64).',
    inputSchema: {
      type: 'object',
      properties: {
        file: { type: 'string', description: 'Path to the .daku file' },
        target: { type: 'string', description: 'Optional target (linux-x64, macos-arm64, windows-x64)' },
      },
      required: ['file'],
    },
  },
];

function handleToolCall(name, args = {}) {
  if (name === 'daku_get_docs') {
    const ctxPath = path.join(DAKU_ROOT, 'PROJECT_CONTEXT.md');
    const text = fs.existsSync(ctxPath) ? fs.readFileSync(ctxPath, 'utf8') : API_REFERENCE;
    return [{ type: 'text', text }];
  }

  if (name === 'daku_get_api_reference') {
    return [{ type: 'text', text: API_REFERENCE }];
  }

  if (name === 'daku_get_examples') {
    const exDir = path.join(DAKU_ROOT, 'examples');
    if (args.filename) {
      const target = path.join(exDir, path.basename(args.filename));
      if (!fs.existsSync(target)) {
        return [{ type: 'text', text: `Example not found: ${args.filename}` }];
      }
      return [{ type: 'text', text: fs.readFileSync(target, 'utf8') }];
    }
    const files = fs.readdirSync(exDir).filter((f) => f.endsWith('.daku')).sort();
    return [{ type: 'text', text: `Available Daku examples:\n${files.map((f) => `- ${f}`).join('\n')}` }];
  }

  if (name === 'daku_run_code') {
    const tmpFile = path.join(os.tmpdir(), `daku_mcp_${Date.now()}.daku`);
    fs.writeFileSync(tmpFile, args.code || '', 'utf8');
    try {
      const out = execFileSync(DAKU_EXE, ['run', tmpFile], {
        cwd: DAKU_ROOT,
        encoding: 'utf8',
        timeout: 15000,
      });
      return [{ type: 'text', text: out || '(no output)' }];
    } catch (err) {
      return [{ type: 'text', text: `Execution error:\n${err.stderr || err.message}` }];
    } finally {
      try { fs.unlinkSync(tmpFile); } catch {}
      try { fs.unlinkSync(tmpFile.replace(/\.daku$/, '.exe')); } catch {}
    }
  }

  if (name === 'daku_build_file') {
    const cliArgs = ['build', args.file];
    if (args.target) cliArgs.push('--target', args.target);
    try {
      const out = execFileSync(DAKU_EXE, cliArgs, {
        cwd: DAKU_ROOT,
        encoding: 'utf8',
        timeout: 30000,
      });
      return [{ type: 'text', text: out }];
    } catch (err) {
      return [{ type: 'text', text: `Build error:\n${err.stderr || err.message}` }];
    }
  }

  return [{ type: 'text', text: `Unknown tool: ${name}` }];
}

// --- Standard MCP JSON-RPC 2.0 over stdio ---
const rl = readline.createInterface({ input: process.stdin, terminal: false });

function send(msg) {
  process.stdout.write(JSON.stringify(msg) + '\n');
}

rl.on('line', (line) => {
  if (!line.trim()) return;
  let req;
  try {
    req = JSON.parse(line);
  } catch {
    return;
  }
  const { id, method, params } = req;

  if (method === 'initialize') {
    send({
      jsonrpc: '2.0',
      id,
      result: {
        protocolVersion: '2024-11-05',
        capabilities: { tools: {} },
        serverInfo: { name: 'daku-mcp', version: '1.0.0' },
      },
    });
  } else if (method === 'notifications/initialized') {
    // No response required for notifications
  } else if (method === 'tools/list') {
    send({ jsonrpc: '2.0', id, result: { tools: TOOLS } });
  } else if (method === 'tools/call') {
    const content = handleToolCall(params?.name, params?.arguments);
    send({ jsonrpc: '2.0', id, result: { content } });
  } else if (id !== undefined) {
    send({
      jsonrpc: '2.0',
      id,
      error: { code: -32601, message: `Method not found: ${method}` },
    });
  }
});
