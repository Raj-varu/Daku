# Submitting Daku to TechEmpower Framework Benchmarks

This folder contains a complete, PR-ready submission for `TechEmpower/FrameworkBenchmarks`.

## Included Files
- `benchmark_config.json` — Official TechEmpower metadata (`/plaintext` and `/json` on port `8080`).
- `server.daku` — Daku implementation using `app.static("/plaintext", "Hello, World!")` and `app.get("/json", ...)`.
- `daku.dockerfile` — Multi-stage Linux Docker build producing a minimal standalone native binary.

## How to Submit (Free & Open Source)
1. Fork `https://github.com/TechEmpower/FrameworkBenchmarks`.
2. Copy this folder into `frameworks/Daku/daku/`.
3. Verify locally with TechEmpower's harness:
   ```bash
   ./tfb --mode verify --test daku
   ```
4. Open a Pull Request to `TechEmpower/FrameworkBenchmarks`.
   - Maintainers typically review PRs within a few weeks.
   - Continuous benchmark results appear on `tfb-status.techempower.com` within days of merge, and official Round results publish periodically.
