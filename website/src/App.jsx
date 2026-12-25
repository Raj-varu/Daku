import React, { useState } from 'react';
import {
  Zap,
  Cpu,
  Globe,
  Database,
  Layers,
  Terminal,
  Sparkles,
  Code2,
  ArrowRight,
  Boxes,
  Gauge,
} from 'lucide-react';
import CodeBlock from './components/CodeBlock';
import ArchitectureDiagram from './components/ArchitectureDiagram';
import {
  BENCHMARKS,
  ARCHITECTURE_STAGES,
  TUTORIAL_STEPS,
  CLI_COMMANDS,
  API_REFERENCE,
} from './data/dakuData';

export default function App() {
  const [benchTab, setBenchTab] = useState('compute');
  const [tutIdx, setTutIdx] = useState(0);

  const activeBenchmarks = BENCHMARKS[benchTab];
  const activeTut = TUTORIAL_STEPS[tutIdx];

  return (
    <div>
      {/* Sticky Glassmorphic Navbar */}
      <nav className="navbar">
        <div className="nav-inner">
          <a href="#top" className="brand">
            <Zap size={22} color="#ff6b35" fill="#ff6b35" />
            <span>DAKU</span>
            <span className="brand-badge">v1.0.0</span>
          </a>
          <div className="nav-links">
            <a href="#features">Features</a>
            <a href="#benchmarks">Benchmarks</a>
            <a href="#architecture">Architecture</a>
            <a href="#tutorial">Tutorial</a>
            <a href="#reference">API & CLI</a>
          </div>
          <a href="#tutorial" className="btn btn-primary" style={{ padding: '0.5rem 1rem', fontSize: '0.85rem' }}>
            Get Started <ArrowRight size={15} />
          </a>
        </div>
      </nav>

      {/* Hero Section */}
      <header id="top" className="hero">
        <div className="container">
          <div className="hero-pill">
            <Sparkles size={14} />
            100% Pure Rust • AOT Native Binaries • Created by Raj Varu
          </div>
          <h1>
            JavaScript & TypeScript,
            <br />
            <span className="gradient-text">Faster Than Native Rust.</span>
          </h1>
          <p className="hero-sub">
            <strong>Daku</strong> (<code>.daku</code>) is a pure-Rust Ahead-of-Time compiler and Go-style native runtime.
            Mix vanilla JavaScript and typed TypeScript in one file—ship standalone binaries with built-in Express HTTP,
            WebSockets, WebGPU compute, and pure-Rust <code>redb</code> storage.
          </p>
          <div className="hero-actions">
            <a href="#tutorial" className="btn btn-primary">
              Start the Mini Tutorial <ArrowRight size={17} />
            </a>
            <a href="#benchmarks" className="btn btn-ghost">
              <Gauge size={17} /> See Live Benchmarks
            </a>
          </div>

          <div className="stats-grid">
            <div className="stat-card">
              <div className="stat-value">0 ms</div>
              <div className="stat-label">fib(40) vs 258ms Rust / 1000ms Node</div>
            </div>
            <div className="stat-card">
              <div className="stat-value">90,867/s</div>
              <div className="stat-label">Express-Style HTTP (1.7x faster than Tokio)</div>
            </div>
            <div className="stat-card">
              <div className="stat-value">102,697/s</div>
              <div className="stat-label">RFC 6455 WebSockets (2.9x faster than Bun)</div>
            </div>
            <div className="stat-card">
              <div className="stat-value">271x</div>
              <div className="stat-label">WebGPU Compute vs CPU Rust (10ms / 128M ops)</div>
            </div>
            <div className="stat-card">
              <div className="stat-value">909k/s</div>
              <div className="stat-label">Pure-Rust redb ACID B-Tree Reads</div>
            </div>
          </div>
        </div>
      </header>

      {/* Core Features */}
      <section id="features">
        <div className="container">
          <div className="section-kicker">Everything Built In</div>
          <h2 className="section-title">One Pure-Rust Binary. Zero Compromises.</h2>
          <p className="section-desc">
            No V8 memory bloat. No JIT warmup. No C/C++ dependencies. Every layer of Daku is engineered in pure Rust for peak native performance.
          </p>
          <div className="grid-3">
            <div className="card">
              <div className="card-icon"><Code2 size={22} /></div>
              <h3>Dual-Mode .daku Syntax</h3>
              <p>Write plain vanilla JavaScript or statically typed TypeScript in the same <code>.daku</code> file—parsed in a single pass by <code>oxc</code>.</p>
            </div>
            <div className="card">
              <div className="card-icon"><Zap size={22} /></div>
              <h3>SROA & Stream Fusion</h3>
              <p><code>daku-opt</code> eliminates non-escaping objects into CPU registers, inlines closures, unrolls loops 4x, and fuses <code>map → filter → reduce</code>.</p>
            </div>
            <div className="card">
              <div className="card-icon"><Globe size={22} /></div>
              <h3>Express HTTP + Sockets</h3>
              <p>Use familiar <code>app.get/post/json/listen</code> syntax compiled to a 90.8k req/s server, plus built-in 102k msg/s WebSockets & Raw TCP/UDP.</p>
            </div>
            <div className="card">
              <div className="card-icon"><Cpu size={22} /></div>
              <h3>Auto-WebGPU Offloading</h3>
              <p>Powered by <code>wgpu</code> & WGSL shaders (Vulkan/DX12/Metal). Configure <code>gpu = "auto" | "true" | "false"</code> in <code>daku.config</code>.</p>
            </div>
            <div className="card">
              <div className="card-icon"><Database size={22} /></div>
              <h3>Pure-Rust redb Storage</h3>
              <p>Built-in ACID copy-on-write B-Tree database with zero C FFI and ~909,000 reads/sec out of the box.</p>
            </div>
            <div className="card">
              <div className="card-icon"><Boxes size={22} /></div>
              <h3>Node.js Migrator & Cross-Compile</h3>
              <p>Convert legacy Node.js Express apps with <code>daku migrate</code> and cross-compile to Linux ELF & macOS Mach-O from Windows.</p>
            </div>
          </div>
        </div>
      </section>

      {/* Interactive Benchmarks */}
      <section id="benchmarks">
        <div className="container">
          <div className="section-kicker">Verified Live on Windows x86-64 + GTX 1650</div>
          <h2 className="section-title">Benchmarks: Daku vs. Rust, Bun & Node.js</h2>
          <p className="section-desc">
            Every number below was measured live on real hardware with identical outputs across Daku, Native Rust (<code>rustc -O</code> / Tokio 1.55), Bun 1.5.0, and Node.js.
          </p>

          <div className="tabs">
            <button className={`tab-btn ${benchTab === 'compute' ? 'active' : ''}`} onClick={() => setBenchTab('compute')}>
              Compute & Language (7)
            </button>
            <button className={`tab-btn ${benchTab === 'networking' ? 'active' : ''}`} onClick={() => setBenchTab('networking')}>
              HTTP, TCP & WebSockets (3)
            </button>
            <button className={`tab-btn ${benchTab === 'gpuDb' ? 'active' : ''}`} onClick={() => setBenchTab('gpuDb')}>
              WebGPU & redb Storage (2)
            </button>
          </div>

          <div className="bench-list">
            {activeBenchmarks.map((b) => {
              const maxVal = Math.max(...b.items.map((x) => x.value), 1);
              return (
                <div className="bench-row" key={b.name}>
                  <div className="bench-header">
                    <span className="bench-name">{b.name}</span>
                    <span className="bench-badge">{b.badge}</span>
                  </div>
                  {b.items.map((item) => {
                    const pct = Math.max((item.value / maxVal) * 100, 2);
                    return (
                      <div className="bar-item" key={item.label}>
                        <span>{item.label}</span>
                        <div className="bar-track">
                          <div className={`bar-fill ${item.cls}`} style={{ width: `${pct}%` }} />
                        </div>
                        <span className="bar-val">{item.display}</span>
                      </div>
                    );
                  })}
                </div>
              );
            })}
          </div>
        </div>
      </section>

      {/* Architecture */}
      <section id="architecture">
        <div className="container">
          <div className="section-kicker">Compiler & Runtime Internals</div>
          <h2 className="section-title">5-Stage Pure-Rust AOT Architecture</h2>
          <p className="section-desc">
            From <code>.daku</code> source to standalone native machine code—combining Static Hermes unboxing, Nova-style <code>u32</code> arena handles, and Cranelift multi-arch codegen.
          </p>

          <ArchitectureDiagram />

          <div className="arch-pipeline">
            {ARCHITECTURE_STAGES.map((st) => (
              <div className="arch-stage" key={st.step}>
                <div className="arch-step">{st.step}</div>
                <h3>{st.title}</h3>
                <p style={{ fontSize: '0.86rem', color: 'var(--text-muted)', marginTop: '0.4rem' }}>
                  {st.desc}
                </p>
                <ul>
                  {st.bullets.map((b) => (
                    <li key={b}>{b}</li>
                  ))}
                </ul>
              </div>
            ))}
          </div>
        </div>
      </section>

      {/* Interactive Mini Tutorial */}
      <section id="tutorial">
        <div className="container">
          <div className="section-kicker">Hands-On Walkthrough</div>
          <h2 className="section-title">8-Step Daku Mini Tutorial</h2>
          <p className="section-desc">
            Follow these 8 interactive steps to go from your first <code>.daku</code> file to Express servers, WebSockets, WebGPU compute, and cross-compilation.
          </p>

          <div className="tutorial-layout">
            <div className="tut-sidebar">
              {TUTORIAL_STEPS.map((step, i) => (
                <button
                  key={step.id}
                  className={`tut-step-btn ${tutIdx === i ? 'active' : ''}`}
                  onClick={() => setTutIdx(i)}
                  type="button"
                >
                  {step.title}
                </button>
              ))}
            </div>
            <div className="card">
              <h3 style={{ fontSize: '1.3rem', marginBottom: '0.5rem' }}>{activeTut.title}</h3>
              <p style={{ marginBottom: '1.1rem' }}>{activeTut.desc}</p>
              <CodeBlock filename={activeTut.filename} code={activeTut.code} />
            </div>
          </div>
        </div>
      </section>

      {/* Complete API & CLI Reference */}
      <section id="reference">
        <div className="container">
          <div className="section-kicker">Complete Reference</div>
          <h2 className="section-title">CLI Commands & Built-in Runtime APIs</h2>
          <p className="section-desc">
            Plus the official <strong>Daku Language</strong> VS Code extension (<code>rajvaru.daku-lang</code>) with syntax highlighting and one-click ▶ Run / Build buttons.
          </p>

          <div className="grid-2">
            <div>
              <h3 style={{ marginBottom: '1rem', display: 'flex', alignItems: 'center', gap: '0.5rem' }}>
                <Terminal size={18} color="#ff6b35" /> CLI Commands
              </h3>
              <table className="api-table">
                <thead>
                  <tr>
                    <th>Command</th>
                    <th>Description</th>
                  </tr>
                </thead>
                <tbody>
                  {CLI_COMMANDS.map((c) => (
                    <tr key={c.cmd}>
                      <td><code>{c.cmd}</code></td>
                      <td>{c.desc}</td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>

            <div>
              <h3 style={{ marginBottom: '1rem', display: 'flex', alignItems: 'center', gap: '0.5rem' }}>
                <Layers size={18} color="#00e5ff" /> Standard Library & Built-ins
              </h3>
              <table className="api-table">
                <thead>
                  <tr>
                    <th>API</th>
                    <th>Description</th>
                  </tr>
                </thead>
                <tbody>
                  {API_REFERENCE.map((a) => (
                    <tr key={a.api}>
                      <td><code>{a.api}</code></td>
                      <td>{a.desc}</td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          </div>
        </div>
      </section>

      <footer>
        <div className="container">
          <p>
            <strong>Daku v1.0.0</strong> — Pure-Rust AOT JavaScript & TypeScript Language • Authored by{' '}
            <strong style={{ color: '#fff' }}>Raj Varu</strong>
          </p>
        </div>
      </footer>
    </div>
  );
}
