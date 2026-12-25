import concurrent.futures
import http.client
import json
import random
import socket
import subprocess
import sys
import time
from pathlib import Path

CONFIG = json.loads(Path(sys.argv[1]).read_text(encoding="utf-8-sig"))
HOST, PORT = "127.0.0.1", 38080
OHA = CONFIG["oha"]
WORKERS, WARMUP_S, DURATION_S, REPEATS = 64, 1, 4, 3

def wait_ready(proc):
    deadline = time.perf_counter() + 10
    while time.perf_counter() < deadline:
        if proc.poll() is not None:
            raise RuntimeError(f"server exited early: {proc.returncode}")
        try:
            with socket.create_connection((HOST, PORT), timeout=0.1):
                return
        except OSError:
            time.sleep(0.02)
    raise RuntimeError("server did not start listening")

def check_response():
    conn = http.client.HTTPConnection(HOST, PORT, timeout=2)
    conn.request("GET", "/plaintext", headers={"Connection": "keep-alive"})
    response = conn.getresponse()
    body = response.read()
    conn.close()
    if response.status != 200 or body != b"Hello, World!":
        raise RuntimeError(f"wrong response: status={response.status}, body={body!r}")

def run_oha():
    cmd = [OHA, "-z", f"{DURATION_S}s", "-c", str(WORKERS), "-w", "--no-tui",
           "--output-format", "json", "--worker-threads", "4", "--http-version", "1.1",
           "http://127.0.0.1:38080/plaintext"]
    proc = subprocess.run(cmd, capture_output=True, text=True, encoding="utf-8", errors="replace", timeout=DURATION_S + 20)
    if proc.returncode:
        raise RuntimeError(f"oha failed ({proc.returncode}): {proc.stderr}\n{proc.stdout}")
    data = json.loads(proc.stdout)
    if data["metrics"]["success_rate"] != 1.0 or data.get("errorDistribution"):
        raise RuntimeError(f"HTTP request failures: {data.get('errorDistribution')}")
    if set(data.get("statusCodeDistribution", {})) != {"200"}:
        raise RuntimeError(f"unexpected status codes: {data.get('statusCodeDistribution')}")
    return data

entries = list(CONFIG["servers"])
runs = {entry["name"]: [] for entry in entries}
for _ in range(REPEATS):
    random.shuffle(entries)
    for entry in entries:
        server = subprocess.Popen(entry["command"], cwd=CONFIG["cwd"], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        try:
            wait_ready(server)
            check_response()
            warm = [OHA, "-z", f"{WARMUP_S}s", "-c", str(WORKERS), "-w", "--no-tui", "--output-format", "quiet",
                    "--worker-threads", "4", "--http-version", "1.1", "http://127.0.0.1:38080/plaintext"]
            warm_result = subprocess.run(warm, capture_output=True, text=True, timeout=WARMUP_S + 20)
            if warm_result.returncode:
                raise RuntimeError(f"oha warmup failed: {warm_result.stderr}\n{warm_result.stdout}")
            runs[entry["name"]].append(run_oha())
        finally:
            server.terminate()
            try:
                server.wait(timeout=3)
            except subprocess.TimeoutExpired:
                server.kill()
                server.wait()

results = []
for name, samples in runs.items():
    throughput = sorted(sample["metrics"]["requests_per_sec"] for sample in samples)
    p50 = sorted(sample["metrics"]["latency_ms"]["p50"] for sample in samples)
    p95 = sorted(sample["metrics"]["latency_ms"]["p95"] for sample in samples)
    p99 = sorted(sample["metrics"]["latency_ms"]["p99"] for sample in samples)
    request_count = sum(sum(int(count) for count in s.get("statusCodeDistribution", {}).values()) for s in samples)
    results.append({"implementation": name, "rps_median": throughput[1], "rps_runs": [s["metrics"]["requests_per_sec"] for s in samples],
                    "p50_median_ms": p50[1], "p95_median_ms": p95[1], "p99_median_ms": p99[1],
                    "requests": request_count, "errors": 0})
print(json.dumps({"loadGenerator": Path(OHA).name, "workers": WORKERS, "workerThreads": 4,
                  "duration_s": DURATION_S, "warmup_s": WARMUP_S, "repeats": REPEATS,
                  "response": "Hello, World!", "results": results}, indent=2))
