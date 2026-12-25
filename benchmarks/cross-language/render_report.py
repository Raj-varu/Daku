#!/usr/bin/env python3
"""Merge the CPU suite and optional Daku GPU run into one readable report."""

from __future__ import annotations

import html
import json
from datetime import datetime
from pathlib import Path


SUITE = Path(__file__).resolve().parent
BUILD = SUITE / "build"
CPU_PATH = BUILD / "cpu-data.json"
GPU_PATH = BUILD / "gpu-data.json"
CANONICAL_JSON = SUITE / "REPORT.json"


def read_json(path: Path):
    if path.exists():
        return json.loads(path.read_text(encoding="utf-8-sig"))
    return None


def load_report_data():
    previous = read_json(CANONICAL_JSON) or {}
    cpu = read_json(CPU_PATH)
    gpu = read_json(GPU_PATH)

    if cpu is None:
        cpu = previous.get("cpu")
        if cpu is None and previous.get("schema") == "daku-cross-language-benchmark-v1":
            cpu = previous
    if gpu is None:
        gpu = previous.get("gpu")

    return {
        "schema": "daku-benchmark-report-v2",
        "generatedAt": datetime.now().astimezone().isoformat(timespec="seconds"),
        "cpuGeneratedAt": cpu.get("generatedAt") if cpu else None,
        "gpuGeneratedAt": gpu.get("generatedAt") if gpu else None,
        "host": (cpu or {}).get("host", {}),
        "gpuHost": (gpu or {}).get("host", {}),
        "tools": (cpu or {}).get("tools", {}),
        "cpu": cpu,
        "gpu": gpu,
    }


def esc(value) -> str:
    return html.escape(str(value), quote=True)


def fmt(value, digits=3) -> str:
    if value is None:
        return "—"
    return f"{value:,.{digits}f}"


def pct(value) -> str:
    if value is None:
        return "—"
    return f"{value:+.1f}%"


def daku_time_change(daku_ms, other_ms):
    if not daku_ms or not other_ms:
        return None
    return (other_ms - daku_ms) / other_ms * 100


def md_table(headers, rows):
    lines = ["| " + " | ".join(headers) + " |", "|" + "|".join(["---"] + ["---:"] * (len(headers) - 1)) + "|"]
    lines.extend("| " + " | ".join(str(cell) for cell in row) + " |" for row in rows)
    return "\n".join(lines)


def cpu_runtime_matrix(cpu):
    if not cpu:
        return [], []
    workloads = cpu.get("workloads", [])
    rows = cpu.get("runtime", [])
    implementations = []
    for row in rows:
        if row["Implementation"] not in implementations:
            implementations.append(row["Implementation"])
    by_key = {(r["Workload"], r["Implementation"]): r for r in rows}
    table = []
    for workload in workloads:
        table.append([workload] + [fmt(by_key.get((workload, impl), {}).get("MedianMs")) for impl in implementations])
    return implementations, table


def gpu_ratio(gpu):
    if not gpu:
        return None
    by_mode = {row["Mode"]: row for row in gpu.get("results", [])}
    if not by_mode.get("GPU") or not by_mode.get("CPU"):
        return None
    return by_mode["CPU"]["MedianMs"] / by_mode["GPU"]["MedianMs"]


def markdown_report(data):
    cpu, gpu = data["cpu"], data["gpu"]
    lines = [
        "# Daku benchmark report",
        "",
        f"Generated: {data['generatedAt']}",
        "",
        "This is the combined CPU, HTTP, and GPU report. The [interactive HTML version](REPORT.html) adds workload and implementation filters.",
        "",
    ]

    host = data.get("host", {})
    if host:
        lines += [
            "## Test machine",
            "",
            f"**CPU:** {host.get('CPU', 'unknown')} · **Cores:** {host.get('PhysicalCores', '?')} physical / {host.get('LogicalProcessors', '?')} logical · **RAM:** {host.get('RAM_GiB', '?')} GiB · **OS:** {host.get('OS', '?')} build {host.get('OSBuild', '?')}",
        ]
        if data.get("gpuHost", {}).get("GPU"):
            gpu_host = data["gpuHost"]
            lines[-1] += f" · **GPU:** {gpu_host['GPU']} ({gpu_host.get('GPUBackend', '?')})"
            if gpu_host.get("CPU") and gpu_host.get("CPU") != host.get("CPU"):
                lines.append(f"**GPU test CPU:** {gpu_host['CPU']}")
        lines += ["", f"**Measurement runs:** CPU suite {data.get('cpuGeneratedAt') or 'not run'} · GPU suite {data.get('gpuGeneratedAt') or 'not run'}"]
        lines += ["", "---", ""]

    if cpu:
        impls, matrix = cpu_runtime_matrix(cpu)
        lines += [
            "## CPU runtime snapshot",
            "",
            "Median whole-process time in milliseconds; lower is faster. Process launch is included.",
            "",
            md_table(["Workload"] + impls, matrix),
            "",
        ]
        by_key = {(r["Workload"], r["Implementation"]): r.get("MedianMs") for r in cpu.get("runtime", [])}
        daku_impl = next((name for name in impls if name == "Daku"), None)
        peers = [name for name in impls if name != daku_impl]
        if daku_impl and peers:
            change_rows = []
            for workload in cpu.get("workloads", []):
                daku_ms = by_key.get((workload, daku_impl))
                change_rows.append([workload] + [pct(daku_time_change(daku_ms, by_key.get((workload, peer)))) for peer in peers])
            lines += [
                "**Daku time change versus each implementation**",
                "Positive means Daku used less time; negative means Daku used more. Formula: `(other median − Daku median) / other median × 100`.",
                "",
                md_table(["Workload"] + peers, change_rows),
                "",
            ]
    else:
        lines += ["## CPU runtime snapshot", "", "Run `run.ps1` to collect the CPU, startup, memory, HTTP, and build results.", ""]

    if gpu:
        result_rows = gpu.get("results", [])
        ratio = gpu_ratio(gpu)
        lines += ["## GPU versus CPU fallback", ""]
        if result_rows:
            g = next((r for r in result_rows if r["Mode"] == "GPU"), {})
            c = next((r for r in result_rows if r["Mode"] == "CPU"), {})
            lines += [
                f"Same Daku kernel: **{gpu.get('workload', {}).get('elements', '?'):,} elements × {gpu.get('workload', {}).get('iterationsPerElement', '?')} iterations**. GPU mode median: **{fmt(g.get('MedianMs'))} ms**; CPU fallback median: **{fmt(c.get('MedianMs'))} ms**; GPU speedup: **{ratio:.2f}×**; GPU time change: **{pct(daku_time_change(g.get('MedianMs'), c.get('MedianMs')))}** (positive means less time)." if ratio else "GPU results are available below.",
                "",
                md_table(
                    ["Mode", "Median ms", "Mean ms", "Std dev ms", "Range ms", "Runs", "Checksum"],
                    [[r["Mode"], fmt(r.get("MedianMs")), fmt(r.get("MeanMs")), fmt(r.get("StdDevMs")), f"{fmt(r.get('MinMs'))}–{fmt(r.get('MaxMs'))}", r.get("Runs", "—"), r.get("Checksum", "—")] for r in result_rows],
                ),
                "",
                f"GPU: {data.get('gpuHost', {}).get('GPU', 'not recorded')} via {data.get('gpuHost', {}).get('GPUBackend', 'not recorded')}. Both modes returned the same checksum. This API uses Daku’s built-in kernel; it does not compile arbitrary Daku functions into GPU kernels.",
                "",
            ]
    else:
        lines += ["## GPU versus CPU fallback", "", "GPU timings have not been collected yet. Run `run_gpu.ps1` on a host with a supported GPU. The results will be merged into this same report.", ""]

    if cpu and cpu.get("http", {}).get("results"):
        http_rows = cpu["http"]["results"]
        lines += [
            "## HTTP server snapshot",
            "",
            "Median requests per second and p95 latency for one static plaintext route; this is not a full framework benchmark.",
            "",
            md_table(
                ["Implementation", "Median req/s", "p50 ms", "p95 ms", "p99 ms", "Errors"],
                [[r.get("implementation", "?"), fmt(r.get("rps_median"), 1), fmt(r.get("p50_median_ms")), fmt(r.get("p95_median_ms")), fmt(r.get("p99_median_ms")), r.get("errors", "?")] for r in http_rows],
            ),
            "",
        ]
        daku_http = next((r for r in http_rows if r.get("implementation") == "Daku AOT"), None)
        if daku_http:
            peer_rows = [r for r in http_rows if r is not daku_http]
            lines += [
                "**Daku HTTP percentage difference versus each implementation**",
                "Positive throughput means Daku served more requests per second. Positive p95 means Daku had lower p95 latency. Both use `(Daku − comparator) / comparator × 100` for throughput and `(comparator − Daku) / comparator × 100` for latency.",
                "",
                md_table(
                    ["Compared with", "Throughput change", "p95 time change"],
                    [[r.get("implementation", "?"), pct((daku_http.get("rps_median", 0) - r.get("rps_median", 0)) / r.get("rps_median", 1) * 100), pct((r.get("p95_median_ms", 0) - daku_http.get("p95_median_ms", 0)) / r.get("p95_median_ms", 1) * 100)] for r in peer_rows],
                ),
                "",
            ]

        lines += ["## More CPU-suite results", "", "<details>", "<summary>Startup, memory, build times, and per-run details</summary>", ""]
        startup = cpu.get("startup", [])
        if startup:
            lines += ["### Fresh-process startup", "", md_table(["Implementation", "Median ms", "p10 ms", "p90 ms", "Runs"], [[r["Implementation"], fmt(r.get("MedianMs")), fmt(r.get("P10Ms")), fmt(r.get("P90Ms")), r.get("Runs", "?")] for r in startup]), ""]
        memory = cpu.get("memory", [])
        if memory:
            lines += ["### Peak working set", "", md_table(["Workload", "Implementation", "Peak MiB", "Runs"], [[r["Workload"], r["Implementation"], fmt(r.get("MedianPeakWorkingSetMiB"), 2), r.get("Runs", "?")] for r in memory]), ""]
        builds = cpu.get("compileTimes", [])
        if builds:
            lines += ["### Build time", "", md_table(["Language", "Workload/source", "Milliseconds"], [[r["Language"], r["Workload"], fmt(r.get("Milliseconds"))] for r in builds]), ""]
        lines += ["### HTTP test setup", "", f"`oha` with {cpu['http'].get('workers', '?')} worker threads, {cpu['http'].get('warmupSeconds', '?')} s warmup, {cpu['http'].get('repeats', '?')} repeats of {cpu['http'].get('durationSeconds', '?')} s; 64 persistent connections.", "", "### Method details", "", f"CPU runs: {cpu.get('method', {}).get('RuntimeRuns', '?')} measured launches after {cpu.get('method', {}).get('WarmupProcesses', '?')} warmups per implementation; memory runs: {cpu.get('method', {}).get('MemoryRuns', '?')}. Checksums were verified. Rust flags: `{cpu.get('method', {}).get('RustFlags', '?')}`. C++ flags: `{cpu.get('method', {}).get('CppFlags', '?')}`.", "", "</details>", ""]

    lines += [
        "## How to read this comparison",
        "",
        "- CPU timings include process launch. They are not pure in-process operation costs.",
        "- The GPU test is Daku GPU mode versus Daku CPU fallback for the same built-in kernel, measured as a pair on the GPU host shown above. CPU-suite and GPU-suite captures can have different timestamps or machines. Other languages are not shown for GPU because equivalent programs are not part of this suite.",
        "- The GPU timing includes adapter initialization, pipeline creation, compute dispatch, synchronization, and readback. It measures end-to-end process behavior, not steady-state kernel throughput.",
        "- Workload and data representation choices differ by language. The HTTP test is one minimal static response, not a full web framework comparison.",
        "- These measurements describe this machine and these tool versions; they do not establish a universal language ranking.",
        "",
        "## Reproduce",
        "",
        "From the repository root on Windows, run `benchmarks\\cross-language\\run.ps1` for the CPU and HTTP suite, then `benchmarks\\cross-language\\run_gpu.ps1` for GPU versus CPU fallback. Both update this report.",
        "",
    ]
    return "\n".join(lines)


def html_report(data):
    payload = json.dumps(data, ensure_ascii=False, separators=(",", ":")).replace("</", "<\\/")
    return r'''<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>Daku benchmark report</title>
<style>
:root{color-scheme:light;--ink:#17212b;--muted:#5e6b76;--line:#dce3e8;--paper:#fff;--wash:#f4f7f9;--orange:#f04a00;--blue:#1769aa;--green:#198754}*{box-sizing:border-box}body{margin:0;background:var(--wash);color:var(--ink);font:16px/1.55 system-ui,-apple-system,Segoe UI,sans-serif}header{background:#17212b;color:white;padding:32px max(20px,calc((100vw - 1120px)/2))}header h1{margin:0;font-size:clamp(2rem,4vw,3rem)}header p{color:#d5dde3;margin:8px 0 0}.wrap{max-width:1120px;margin:24px auto;padding:0 18px}.nav{display:flex;gap:8px;flex-wrap:wrap;margin-bottom:18px}.nav a,.btn{border:1px solid var(--line);background:var(--paper);padding:8px 13px;border-radius:8px;color:var(--ink);text-decoration:none;cursor:pointer}.nav a:hover,.btn:hover{border-color:var(--orange)}section,.card{background:var(--paper);border:1px solid var(--line);border-radius:12px;padding:20px;margin:16px 0;box-shadow:0 2px 8px #17212b0a}h2{margin:0 0 10px;font-size:1.35rem}h3{font-size:1.05rem;margin:18px 0 8px}.muted{color:var(--muted)}.cards{display:grid;grid-template-columns:repeat(auto-fit,minmax(190px,1fr));gap:12px}.card{margin:0}.card b{display:block;font-size:1.45rem}.card span{color:var(--muted);font-size:.9rem}.controls{display:flex;flex-wrap:wrap;gap:12px;margin:14px 0}.controls label{font-size:.9rem;color:var(--muted)}select{display:block;margin-top:3px;padding:8px 10px;border:1px solid var(--line);border-radius:7px;background:white;color:var(--ink)}.table-scroll{overflow-x:auto}table{width:100%;border-collapse:collapse;font-variant-numeric:tabular-nums}th,td{text-align:right;padding:9px 10px;border-bottom:1px solid var(--line);white-space:nowrap}th{background:#eef3f6;color:#35424d;font-size:.88rem}th:first-child,td:first-child{text-align:left}tr:hover td{background:#fafcfd}.barrow{display:grid;grid-template-columns:minmax(70px,110px) 1fr 100px;align-items:center;gap:10px;margin:12px 0}.track{height:20px;border-radius:6px;background:#edf1f4;overflow:hidden}.bar{height:100%;border-radius:6px}.bar.gpu{background:var(--green)}.bar.cpu{background:var(--blue)}.note{border-left:4px solid var(--orange);padding:10px 14px;background:#fff7f2;color:#42352d;border-radius:4px}details{border-top:1px solid var(--line);padding:10px 0}summary{font-weight:650;cursor:pointer}footer{color:var(--muted);font-size:.9rem;padding:8px 0 30px}code{background:#eef3f6;padding:2px 5px;border-radius:4px}@media(max-width:600px){section{padding:15px}.barrow{grid-template-columns:64px 1fr 82px;gap:6px}}@media print{body{background:white}.nav,.controls{display:none}section,.card{box-shadow:none;break-inside:avoid}details{display:block}details>*{display:block}}
</style></head><body>
<header><h1>Daku benchmark report</h1><p id="generated"></p></header>
<main class="wrap">
<nav class="nav"><a href="#overview">Overview</a><a href="#gpu">GPU vs CPU</a><a href="#runtime">CPU workloads</a><a href="#http">HTTP</a><a href="#details">Details</a><a href="REPORT.json">Raw JSON</a><button class="btn" onclick="window.print()">Print / save PDF</button></nav>
<section id="overview"><h2>At a glance</h2><div class="cards" id="cards"></div><p class="muted" id="host"></p></section>
<section id="gpu"><h2>GPU and CPU fallback</h2><p id="gpuDesc" class="muted"></p><div id="gpuChart"></div><div class="note" id="gpuNote"></div></section>
<section id="runtime"><h2>CPU runtime by workload</h2><p class="muted">Median wall-clock process time in milliseconds, including launch. Positive percentage means Daku used less time than the selected comparator; negative means more.</p><div class="controls"><label>Workload<select id="workloadFilter"></select></label><label>Implementation<select id="implFilter"></select></label></div><div class="table-scroll"><table><thead id="cpuHead"></thead><tbody id="cpuBody"></tbody></table></div></section>
<section id="http"><h2>HTTP static response</h2><p class="muted">One minimal plaintext route. Throughput % is Daku's request-rate change; p95 % is Daku's latency reduction. Positive is better for both.</p><div class="table-scroll"><table><thead><tr><th>Implementation</th><th>Median req/s</th><th>p50 ms</th><th>p95 ms</th><th>p99 ms</th><th>Daku req/s change</th><th>Daku p95 reduction</th><th>Errors</th></tr></thead><tbody id="httpBody"></tbody></table></div></section>
<section id="details"><h2>Method and additional results</h2><details><summary>Fresh-process startup</summary><div class="table-scroll"><table id="startupTable"></table></div></details><details><summary>Peak working set</summary><div class="table-scroll"><table id="memoryTable"></table></div></details><details><summary>Build times</summary><div class="table-scroll"><table id="buildTable"></table></div></details><details><summary>Method and limits</summary><div id="methodText"></div></details></section>
<footer>Numbers are specific to the recorded machine, tools, and workloads. The Daku GPU API runs one built-in kernel; no equivalent GPU programs from other languages are included.<br>Self-contained report; no external libraries or network requests.</footer>
</main><script id="report-data" type="application/json">__DATA__</script>
<script>
const report=JSON.parse(document.getElementById('report-data').textContent),cpu=report.cpu,gpu=report.gpu;
const fmt=(n,d=3)=>n==null?'—':Number(n).toLocaleString(undefined,{minimumFractionDigits:0,maximumFractionDigits:d});
const cell=(tag,text)=>{const e=document.createElement(tag);e.textContent=text;return e};
document.getElementById('generated').textContent=`Combined report generated ${report.generatedAt} · CPU measurements ${report.cpuGeneratedAt||'not run'} · GPU measurements ${report.gpuGeneratedAt||'not run'}`;
const host=report.host||{},gh=report.gpuHost||{};
document.getElementById('host').textContent=[host.CPU,`${host.PhysicalCores||'?'} physical / ${host.LogicalProcessors||'?'} logical cores`,`${host.RAM_GiB||'?'} GiB RAM`,host.OS&&`${host.OS} build ${host.OSBuild||''}`,gh.GPU&&`${gh.GPU} (${gh.GPUBackend||'GPU'})`,gh.CPU&&gh.CPU!==host.CPU&&`GPU run CPU: ${gh.CPU}`].filter(Boolean).join(' · ');
const gRows=gpu?.results||[],g=gRows.find(x=>x.Mode==='GPU'),c=gRows.find(x=>x.Mode==='CPU');
const speed=g&&c?c.MedianMs/g.MedianMs:null;
const cards=document.getElementById('cards');
[[speed?`${fmt(speed,2)}×`:'Not run','GPU speedup vs Daku CPU fallback'],[g?`${fmt(g.MedianMs)} ms`:'—','GPU median, whole process'],[c?`${fmt(c.MedianMs)} ms`:'—','CPU fallback median'],[cpu?.http?.results?.length?`${fmt(cpu.http.results.find(x=>x.implementation==='Daku AOT')?.rps_median,0)} req/s`:'—','Daku HTTP median']].forEach(([v,l])=>{const d=document.createElement('div');d.className='card';d.append(cell('b',v),cell('span',l));cards.append(d)});
const gd=document.getElementById('gpuDesc'),gc=document.getElementById('gpuChart'),gn=document.getElementById('gpuNote');
if(g&&c){gd.textContent=`Same kernel: ${fmt(gpu.workload.elements,0)} elements × ${gpu.workload.iterationsPerElement} iterations. ${gpu.host.GPU} via ${gpu.host.GPUBackend}.`;
 const max=Math.max(g.MedianMs,c.MedianMs);[['GPU',g,'gpu'],['CPU fallback',c,'cpu']].forEach(([label,row,cls])=>{const line=document.createElement('div');line.className='barrow';line.append(cell('strong',label));const track=document.createElement('div');track.className='track';const bar=document.createElement('div');bar.className='bar '+cls;bar.style.width=`${Math.max(2,row.MedianMs/max*100)}%`;track.append(bar);line.append(track,cell('span',`${fmt(row.MedianMs)} ms`));gc.append(line)});
 const reduction=(c.MedianMs-g.MedianMs)/c.MedianMs*100;gn.textContent=`GPU mode was ${fmt(speed,2)}× faster and used ${fmt(reduction,1)}% less time by median whole-process time. Both modes returned checksum ${g.Checksum}; all ${g.Runs} measured runs per mode matched.`;
}else{gd.textContent='No GPU benchmark data yet. Run the GPU benchmark script to add it to this report.';gn.textContent='GPU result missing.'}
const run=cpu?.runtime||[],workloads=cpu?.workloads||[],impls=[...new Set(run.map(x=>x.Implementation))];
const wf=document.getElementById('workloadFilter'),inf=document.getElementById('implFilter');
[['All workloads','*'],...workloads.map(x=>[x,x])].forEach(([t,v])=>{const o=cell('option',t);o.value=v;wf.append(o)});
[['All implementations','*'],...impls.map(x=>[x,x])].forEach(([t,v])=>{const o=cell('option',t);o.value=v;inf.append(o)});
const head=document.getElementById('cpuHead');head.append(Object.assign(document.createElement('tr'),{innerHTML:'<th>Workload</th><th>Implementation</th><th>Median ms</th><th>Daku time change</th><th>Mean ms</th><th>Std dev ms</th><th>Checksum</th>'}));
function renderCpu(){const body=document.getElementById('cpuBody');body.replaceChildren();run.filter(x=>(wf.value==='*'||x.Workload===wf.value)&&(inf.value==='*'||x.Implementation===inf.value)).forEach(x=>{const daku=run.find(y=>y.Workload===x.Workload&&y.Implementation==='Daku');const change=x.Implementation==='Daku'||!daku?'—':`${((x.MedianMs-daku.MedianMs)/x.MedianMs*100)>=0?'+':''}${fmt((x.MedianMs-daku.MedianMs)/x.MedianMs*100,1)}%`;const tr=document.createElement('tr');[x.Workload,x.Implementation,fmt(x.MedianMs),change,fmt(x.MeanMs),fmt(x.StdDevMs),x.Checksum].forEach(v=>tr.append(cell('td',v)));body.append(tr)})}wf.onchange=inf.onchange=renderCpu;renderCpu();
const http=cpu?.http?.results||[],dakuHttp=http.find(x=>x.implementation==='Daku AOT');http.forEach(x=>{const throughput=x.implementation==='Daku AOT'||!dakuHttp?'—':`${((dakuHttp.rps_median-x.rps_median)/x.rps_median*100)>=0?'+':''}${fmt((dakuHttp.rps_median-x.rps_median)/x.rps_median*100,1)}%`;const latency=x.implementation==='Daku AOT'||!dakuHttp?'—':`${((x.p95_median_ms-dakuHttp.p95_median_ms)/x.p95_median_ms*100)>=0?'+':''}${fmt((x.p95_median_ms-dakuHttp.p95_median_ms)/x.p95_median_ms*100,1)}%`;const tr=document.createElement('tr');[x.implementation,fmt(x.rps_median,1),fmt(x.p50_median_ms),fmt(x.p95_median_ms),fmt(x.p99_median_ms),throughput,latency,x.errors].forEach(v=>tr.append(cell('td',v)));document.getElementById('httpBody').append(tr)});
function fillTable(id,headers,rows){const t=document.getElementById(id),h=document.createElement('tr');headers.forEach(v=>h.append(cell('th',v)));t.append(h);rows.forEach(row=>{const tr=document.createElement('tr');row.forEach(v=>tr.append(cell('td',v)));t.append(tr)})}
fillTable('startupTable',['Implementation','Median ms','p10 ms','p90 ms','Runs'],(cpu?.startup||[]).map(x=>[x.Implementation,fmt(x.MedianMs),fmt(x.P10Ms),fmt(x.P90Ms),x.Runs]));
fillTable('memoryTable',['Workload','Implementation','Peak MiB','Runs'],(cpu?.memory||[]).map(x=>[x.Workload,x.Implementation,fmt(x.MedianPeakWorkingSetMiB,2),x.Runs]));
fillTable('buildTable',['Language','Workload/source','Milliseconds'],(cpu?.compileTimes||[]).map(x=>[x.Language,x.Workload,fmt(x.Milliseconds)]));
document.getElementById('methodText').textContent=`CPU suite: ${cpu?.method?.RuntimeRuns||'?'} measured process launches after ${cpu?.method?.WarmupProcesses||'?'} warmups; startup is included. GPU suite: ${gpu?.method?.measuredProcessesPerMode||'?'} measured fresh processes per mode on the GPU host listed above; GPU time includes adapter initialization, pipeline creation, dispatch, synchronization, and readback. GPU API currently runs a built-in Daku kernel only. CPU/GPU results are not a cross-language GPU comparison. Array and object representations vary by language; HTTP measures one static response. Results are machine- and version-specific.`;
</script></body></html>'''.replace("__DATA__", payload)


def main():
    BUILD.mkdir(exist_ok=True)
    data = load_report_data()
    CANONICAL_JSON.write_text(json.dumps(data, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    (SUITE / "REPORT.md").write_text(markdown_report(data), encoding="utf-8")
    (SUITE / "REPORT.html").write_text(html_report(data), encoding="utf-8")
    print(f"Combined report: {SUITE / 'REPORT.md'}")
    print(f"Interactive report: {SUITE / 'REPORT.html'}")
    print(f"Combined raw data: {CANONICAL_JSON}")


if __name__ == "__main__":
    main()
