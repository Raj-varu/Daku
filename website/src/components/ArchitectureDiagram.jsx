import React from 'react';

export default function ArchitectureDiagram() {
  return (
    <div style={{ display: 'grid', gap: '1.5rem', marginBottom: '2.5rem' }}>
      {/* Main Compiler & Runtime Pipeline SVG */}
      <div className="card" style={{ padding: '1.5rem', overflowX: 'auto' }}>
        <div style={{ fontSize: '0.8rem', fontFamily: 'var(--font-mono)', color: '#00e5ff', marginBottom: '1rem' }}>
          FIG 1.0 — END-TO-END PURE-RUST AOT COMPILATION & RUNTIME PIPELINE
        </div>
        <svg viewBox="0 0 1120 310" width="100%" style={{ minWidth: '780px', display: 'block' }}>
          <defs>
            <linearGradient id="gOrange" x1="0%" y1="0%" x2="100%" y2="100%">
              <stop offset="0%" stopColor="#ff6b35" stopOpacity="0.28" />
              <stop offset="100%" stopColor="#ff6b35" stopOpacity="0.06" />
            </linearGradient>
            <linearGradient id="gCyan" x1="0%" y1="0%" x2="100%" y2="100%">
              <stop offset="0%" stopColor="#00e5ff" stopOpacity="0.24" />
              <stop offset="100%" stopColor="#00e5ff" stopOpacity="0.05" />
            </linearGradient>
            <linearGradient id="gPurple" x1="0%" y1="0%" x2="100%" y2="100%">
              <stop offset="0%" stopColor="#a855f7" stopOpacity="0.28" />
              <stop offset="100%" stopColor="#a855f7" stopOpacity="0.05" />
            </linearGradient>
            <linearGradient id="gGreen" x1="0%" y1="0%" x2="100%" y2="100%">
              <stop offset="0%" stopColor="#22c55e" stopOpacity="0.25" />
              <stop offset="100%" stopColor="#22c55e" stopOpacity="0.05" />
            </linearGradient>
            <marker id="arrow" viewBox="0 0 10 10" refX="8" refY="5" markerWidth="6" markerHeight="6" orient="auto-start-reverse">
              <path d="M 0 1 L 10 5 L 0 9 z" fill="#00e5ff" />
            </marker>
          </defs>

          {/* Stage 1: Frontend */}
          <rect x="12" y="30" width="190" height="240" rx="14" fill="url(#gOrange)" stroke="#ff6b35" strokeOpacity="0.6" />
          <text x="28" y="58" fill="#ff8a5b" fontSize="11" fontFamily="JetBrains Mono" fontWeight="700">01. FRONTEND</text>
          <text x="28" y="80" fill="#ffffff" fontSize="15" fontWeight="800">oxc Dual Parser</text>
          <rect x="28" y="98" width="158" height="34" rx="8" fill="#0b0c12" stroke="rgba(255,255,255,0.12)" />
          <text x="40" y="119" fill="#e2e8f0" fontSize="12" fontFamily="JetBrains Mono">.daku (JS + TS)</text>
          <rect x="28" y="144" width="158" height="34" rx="8" fill="#0b0c12" stroke="rgba(255,255,255,0.12)" />
          <text x="40" y="165" fill="#e2e8f0" fontSize="12" fontFamily="JetBrains Mono">ES import/export</text>
          <rect x="28" y="190" width="158" height="34" rx="8" fill="#0b0c12" stroke="rgba(255,255,255,0.12)" />
          <text x="40" y="211" fill="#e2e8f0" fontSize="12" fontFamily="JetBrains Mono">daku_modules/</text>

          <line x1="202" y1="150" x2="236" y2="150" stroke="#00e5ff" strokeWidth="2" markerEnd="url(#arrow)" />

          {/* Stage 2: daku-opt */}
          <rect x="242" y="20" width="235" height="260" rx="14" fill="url(#gPurple)" stroke="#a855f7" strokeOpacity="0.6" />
          <text x="258" y="48" fill="#c084fc" fontSize="11" fontFamily="JetBrains Mono" fontWeight="700">02. DAKU-OPT (IR)</text>
          <text x="258" y="70" fill="#ffffff" fontSize="15" fontWeight="800">Whole-Program Optimizer</text>
          {[
            'SROA Escape Analysis',
            'HOF Stream Fusion',
            'Loop-Idiom + 4x Unroll',
            'Closure Inlining & Lifting',
            'Express AOT Pre-Serialize',
          ].map((label, i) => (
            <g key={label}>
              <rect x="258" y={88 + i * 36} width="203" height="28" rx="7" fill="#0b0c12" stroke="rgba(168,85,247,0.3)" />
              <text x="270" y={106 + i * 36} fill="#e2e8f0" fontSize="11.5" fontFamily="JetBrains Mono">{label}</text>
            </g>
          ))}

          <line x1="477" y1="150" x2="511" y2="150" stroke="#00e5ff" strokeWidth="2" markerEnd="url(#arrow)" />

          {/* Stage 3: Cranelift */}
          <rect x="517" y="30" width="215" height="240" rx="14" fill="url(#gCyan)" stroke="#00e5ff" strokeOpacity="0.6" />
          <text x="533" y="58" fill="#00e5ff" fontSize="11" fontFamily="JetBrains Mono" fontWeight="700">03. AOT CODEGEN</text>
          <text x="533" y="80" fill="#ffffff" fontSize="15" fontWeight="800">Cranelift Multi-Arch</text>
          <rect x="533" y="98" width="183" height="34" rx="8" fill="#0b0c12" stroke="rgba(0,229,255,0.25)" />
          <text x="545" y="119" fill="#e2e8f0" fontSize="11.5" fontFamily="JetBrains Mono">x86-64 Win / Linux ELF</text>
          <rect x="533" y="144" width="183" height="34" rx="8" fill="#0b0c12" stroke="rgba(0,229,255,0.25)" />
          <text x="545" y="165" fill="#e2e8f0" fontSize="11.5" fontFamily="JetBrains Mono">ARM64 macOS Mach-O</text>
          <rect x="533" y="190" width="183" height="34" rx="8" fill="#0b0c12" stroke="rgba(0,229,255,0.25)" />
          <text x="545" y="211" fill="#e2e8f0" fontSize="11.5" fontFamily="JetBrains Mono">Hardware Math + PropIC</text>

          <line x1="732" y1="150" x2="766" y2="150" stroke="#00e5ff" strokeWidth="2" markerEnd="url(#arrow)" />

          {/* Stage 4: Standalone Binary + Runtime */}
          <rect x="772" y="16" width="336" height="270" rx="14" fill="url(#gGreen)" stroke="#22c55e" strokeOpacity="0.6" />
          <text x="788" y="44" fill="#4ade80" fontSize="11" fontFamily="JetBrains Mono" fontWeight="700">04. STANDALONE NATIVE BINARY</text>
          <text x="788" y="66" fill="#ffffff" fontSize="15" fontWeight="800">daku-runtime (100% Pure Rust)</text>
          <rect x="788" y="82" width="146" height="44" rx="8" fill="#0b0c12" stroke="rgba(34,197,94,0.3)" />
          <text x="798" y="101" fill="#4ade80" fontSize="11" fontFamily="JetBrains Mono" fontWeight="700">NaN-Boxed Heap</text>
          <text x="798" y="117" fill="#9ca3af" fontSize="10.5">Shapes + PackedI64</text>

          <rect x="946" y="82" width="146" height="44" rx="8" fill="#0b0c12" stroke="rgba(34,197,94,0.3)" />
          <text x="956" y="101" fill="#4ade80" fontSize="11" fontFamily="JetBrains Mono" fontWeight="700">HTTP Router</text>
          <text x="956" y="117" fill="#9ca3af" fontSize="10.5">backend route runtime</text>

          <rect x="788" y="138" width="146" height="44" rx="8" fill="#0b0c12" stroke="rgba(34,197,94,0.3)" />
          <text x="798" y="157" fill="#4ade80" fontSize="11" fontFamily="JetBrains Mono" fontWeight="700">TCP / UDP / WS</text>
          <text x="798" y="173" fill="#9ca3af" fontSize="10.5">basic server helpers</text>

          <rect x="946" y="138" width="146" height="44" rx="8" fill="#0b0c12" stroke="rgba(34,197,94,0.3)" />
          <text x="956" y="157" fill="#4ade80" fontSize="11" fontFamily="JetBrains Mono" fontWeight="700">WebGPU (wgpu)</text>
          <text x="956" y="173" fill="#9ca3af" fontSize="10.5">built-in kernel + CPU fallback</text>

          <rect x="788" y="194" width="304" height="44" rx="8" fill="#0b0c12" stroke="rgba(34,197,94,0.3)" />
          <text x="800" y="213" fill="#4ade80" fontSize="11" fontFamily="JetBrains Mono" fontWeight="700">Embedded redb ACID B-Tree</text>
          <text x="800" y="229" fill="#9ca3af" fontSize="10.5">Embedded key/value store • daku.config</text>
        </svg>
      </div>

      {/* 64-Bit NaN-Boxing Memory Layout SVG */}
      <div className="card" style={{ padding: '1.5rem', overflowX: 'auto' }}>
        <div style={{ fontSize: '0.8rem', fontFamily: 'var(--font-mono)', color: '#ff8a5b', marginBottom: '1rem' }}>
          FIG 2.0 — 64-BIT NaN-BOXING VALUE LAYOUT (ZERO RAW-POINTER UB)
        </div>
        <svg viewBox="0 0 1120 115" width="100%" style={{ minWidth: '720px', display: 'block' }}>
          <rect x="12" y="16" width="260" height="58" rx="10" fill="rgba(255,107,53,0.18)" stroke="#ff6b35" />
          <text x="26" y="40" fill="#ff8a5b" fontSize="12" fontFamily="JetBrains Mono" fontWeight="700">Bits 63..48 (16-bit Tag)</text>
          <text x="26" y="60" fill="#e2e8f0" fontSize="11" fontFamily="JetBrains Mono">0x7FF9..0x7FFF (Quiet NaN)</text>

          <rect x="284" y="16" width="824" height="58" rx="10" fill="rgba(0,229,255,0.12)" stroke="#00e5ff" />
          <text x="302" y="40" fill="#00e5ff" fontSize="12" fontFamily="JetBrains Mono" fontWeight="700">Bits 47..0 (48-bit Safe Payload)</text>
          <text x="302" y="60" fill="#e2e8f0" fontSize="11" fontFamily="JetBrains Mono">
            TAG_INT: i32 | TAG_BOOL: 0/1 | TAG_OBJ / TAG_ARR / TAG_STR: u32 Arena Handle | Non-NaN: Raw IEEE-754 f64
          </text>

          <text x="12" y="100" fill="#9ca3af" fontSize="11.5" fontFamily="JetBrains Mono">
            Result: 8-byte uniform dynamic Value • 2x cache-line density • Immune to 57-bit VA pointer truncation • 100% Safe Rust handles
          </text>
        </svg>
      </div>
    </div>
  );
}
