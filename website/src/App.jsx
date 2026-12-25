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
  ARCHITECTURE_STAGES,
  TUTORIAL_STEPS,
  CLI_COMMANDS,
  API_REFERENCE,
} from './data/dakuData';

export default function App() {
  const [tutIdx, setTutIdx] = useState(0);

  const activeTut = TUTORIAL_STEPS[tutIdx];

  return (
    <div>
      {/* Sticky Glassmorphic Navbar */}
      <nav className="navbar">
        <div className="nav-inner">
          <a href="#top" className="brand">
            <Zap size={22} color="#ff6b35" fill="#ff6b35" />
            <span>DAKU</span>
            <span className="brand-badge">v0.1.0</span>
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
            BACKEND LANGUAGE • RUST AOT COMPILER • CREATED BY RAJ VARU
          </div>
          <h1>
            Backend programs,
            <br />
            <span className="gradient-text">compiled to native code.</span>
          </h1>
          <p className="hero-sub">
            <strong>Daku</strong> (<code>.daku</code>) is an experimental <strong>backend programming language</strong> with JavaScript and TypeScript inspired syntax.
            Its Rust-based AOT compiler builds native server-side programs. Daku is not a frontend language: it has no browser DOM or browser UI runtime.
            The current runtime includes selected HTTP, socket, file, storage, JSON, and built-in GPU compute APIs.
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
              <div className="stat-value">23.4 ms</div>
              <div className="stat-label">Daku integer loop · median process time</div>
            </div>
            <div className="stat-card">
              <div className="stat-value">76k/s</div>
              <div className="stat-label">Minimal HTTP route · local median</div>
            </div>
            <div className="stat-card">
              <div className="stat-value">3.48×</div>
              <div className="stat-label">GPU mode vs Daku CPU fallback</div>
            </div>
            <div className="stat-card">
              <div className="stat-value">5</div>
              <div className="stat-label">CPU workloads in the published comparison</div>
            </div>
            <div className="stat-card">
              <div className="stat-value">.daku</div>
              <div className="stat-label">native backend source files</div>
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
              <p>Selected server-side HTTP routes, static text responses, and basic TCP/UDP/WebSocket helpers. These are backend runtime APIs, not a browser frontend stack.</p>
            </div>
            <div className="card">
              <div className="card-icon"><Cpu size={22} /></div>
              <h3>Auto-WebGPU Offloading</h3>
              <p>The current API runs a built-in data-parallel kernel through <code>wgpu</code> and WGSL, with CPU fallback. It does not compile arbitrary Daku functions into custom GPU shaders.</p>
            </div>
            <div className="card">
              <div className="card-icon"><Database size={22} /></div>
              <h3>Pure-Rust redb Storage</h3>
              <p>Embedded key/value storage backed by redb. See the published benchmark report for the measured workload and environment.</p>
            </div>
            <div className="card">
              <div className="card-icon"><Boxes size={22} /></div>
              <h3>Backend Tooling</h3>
              <p><code>daku migrate</code> is an experimental, best-effort helper. Check the current command docs for supported build targets and migration limits.</p>
            </div>
          </div>
        </div>
      </section>

      {/* Published benchmark snapshot */}
      <section id="benchmarks">
        <div className="container">
          <div className="section-kicker">One Windows host · Intel i5-11300H · GTX 1650 / Vulkan</div>
          <h2 className="section-title">Backend performance, with context</h2>
          <p className="section-desc">
            These are local measurements from the published Daku benchmark suite. CPU timings include process startup; the GPU result compares Daku’s built-in compute kernel with Daku’s CPU fallback. They are not universal language rankings.
          </p>
          <div className="grid-3">
            <div className="card"><h3>CPU workload medians · milliseconds</h3><p>Five workloads: integer loop, calls, array, object, and map/filter/reduce. Full per-language rows and percentage comparisons are in the report.</p><a className="btn btn-ghost" href="https://github.com/Raj-varu/Daku/blob/main/benchmarks/cross-language/REPORT.md">Open complete CPU results ↗</a></div>
            <div className="card"><h3>HTTP snapshot · 76k req/s</h3><p>Daku handled a median 75,996.6 requests/s for one minimal static plaintext route. Rust and C++ were slightly higher in this run.</p><a className="btn btn-ghost" href="https://github.com/Raj-varu/Daku/blob/main/benchmarks/cross-language/REPORT.md#http-server-snapshot">See HTTP latency and comparisons ↗</a></div>
            <div className="card"><h3>GPU · 3.48× vs Daku CPU</h3><p>For the same built-in kernel, GPU mode used 71.3% less median whole-process time on the GTX 1650. Both paths returned the same checksum.</p><a className="btn btn-ghost" href="https://github.com/Raj-varu/Daku/blob/main/benchmarks/cross-language/REPORT.md#gpu-versus-cpu-fallback">Read GPU method and limits ↗</a></div>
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
            <strong>Daku v0.1.0</strong> — Experimental Native Backend Language • Authored by{' '}
            <strong style={{ color: '#fff' }}>Raj Varu</strong>
          </p>
        </div>
      </footer>
    </div>
  );
}
