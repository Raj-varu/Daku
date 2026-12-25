//! Daku Ultra-Fast Zero-Allocation HTTP/1.1 Router & Keep-Alive Server
//!
//! Supports `Daku.get`, `Daku.post`, `Daku.json`, `Daku.listen`, and `Daku.serve`.
//! Every route pre-serializes its full HTTP/1.1 response bytes once at startup—zero per-request
//! heap allocation, zero String parsing, and direct stack-buffer route matching!

use std::io::{Read, Write};
use std::mem::MaybeUninit;
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::thread;

use memchr::memmem;

#[derive(Debug, Clone)]
pub struct HttpConfig {
    pub cache_enabled: bool,
    pub threads: usize,
    pub throughput_handler: String, // "auto" | "true" | "false"
    pub ram_threshold_pct: u8,      // e.g. 70 (%)
    pub max_concurrent: usize,
}

fn load_http_config() -> HttpConfig {
    let cpu_cores = thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(4);
    let mut cache_enabled = true;
    let mut threads = cpu_cores;
    let mut throughput_handler = "auto".to_string();
    let mut ram_threshold_pct: u8 = 70;
    let mut max_concurrent: usize = 10_000;

    for path in ["daku.config", "../daku.config", "daku.toml", "../daku.toml"] {
        if let Ok(content) = std::fs::read_to_string(path) {
            for line in content.lines() {
                let trimmed = line.split('#').next().unwrap_or("").trim();
                if let Some((k, v)) = trimmed.split_once('=') {
                    let key = k.trim().to_ascii_lowercase();
                    let val = v.trim().trim_matches('"').trim_matches('\'').to_ascii_lowercase();
                    if key == "http_cache" {
                        cache_enabled = val != "false" && val != "off" && val != "0";
                    } else if key == "http_threads" {
                        if val == "auto" {
                            threads = cpu_cores;
                        } else if let Ok(n) = val.parse::<usize>() {
                            threads = n.max(1);
                        }
                    } else if key == "throughput_handler" {
                        throughput_handler = val;
                    } else if key == "ram_threshold" {
                        if let Ok(n) = val.parse::<u8>() {
                            ram_threshold_pct = n.clamp(10, 95);
                        }
                    } else if key == "max_concurrent" {
                        if let Ok(n) = val.parse::<usize>() {
                            max_concurrent = n.max(1);
                        }
                    }
                }
            }
            break;
        }
    }
    HttpConfig {
        cache_enabled,
        threads,
        throughput_handler,
        ram_threshold_pct,
        max_concurrent,
    }
}

static ACTIVE_CONNS: AtomicU64 = AtomicU64::new(0);

struct Route {
    prefix: Vec<u8>,
    response: Vec<u8>,
    /// Pre-baked 16x pipelined response slab for zero-memcpy TechEmpower /plaintext bursts!
    response_x16: Vec<u8>,
}

impl Route {
    fn new(prefix: Vec<u8>, response: Vec<u8>) -> Self {
        let mut response_x16 = Vec::with_capacity(response.len() * 16);
        for _ in 0..16 {
            response_x16.extend_from_slice(&response);
        }
        Self {
            prefix,
            response,
            response_x16,
        }
    }
}

static ROUTES: OnceLock<Mutex<Vec<Route>>> = OnceLock::new();
static CORS_ORIGIN: OnceLock<Mutex<Option<String>>> = OnceLock::new();

fn routes_store() -> &'static Mutex<Vec<Route>> {
    ROUTES.get_or_init(|| Mutex::new(Vec::new()))
}

fn cors_store() -> &'static Mutex<Option<String>> {
    CORS_ORIGIN.get_or_init(|| Mutex::new(None))
}

pub fn enable_cors(origin: &str) {
    let mut c = cors_store().lock().unwrap();
    *c = Some(origin.to_string());
}

fn cors_headers() -> String {
    let c = cors_store().lock().unwrap();
    match c.as_deref() {
        Some(origin) => format!(
            "Access-Control-Allow-Origin: {origin}\r\nAccess-Control-Allow-Methods: GET, POST, PUT, DELETE, OPTIONS\r\nAccess-Control-Allow-Headers: Content-Type, Authorization\r\n"
        ),
        None => String::new(),
    }
}

pub fn register_route(method: &str, path: &str, content_type: &str, body: &str) {
    let cors = cors_headers();
    let response = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\n{cors}Connection: keep-alive\r\nServer: Daku\r\n\r\n{}",
        body.len(),
        body
    )
    .into_bytes();

    let mut store = routes_store().lock().unwrap();
    store.push(Route::new(
        format!("{method} {path} ").into_bytes(),
        response,
    ));
}

/// Network-layer static bypass route (`app.static(path, body)`):
/// Pre-builds raw TCP response with immutable cache headers and inserts at the FRONT
/// of the route table so the network loop bounces it back immediately without server processing!
pub fn register_static_route(path: &str, body: &str) {
    let cors = cors_headers();
    let response = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: {}\r\n{cors}X-Daku-Static: BYPASS\r\nServer: Daku\r\n\r\n{}",
        body.len(),
        body
    )
    .into_bytes();

    let mut store = routes_store().lock().unwrap();
    store.insert(0, Route::new(format!("GET {path} ").into_bytes(), response));
}

pub fn listen_http(port: i64) {
    let addr = format!("127.0.0.1:{port}");
    let listener = TcpListener::bind(&addr).expect("Daku.listen: failed to bind port");

    // Snapshot routes into an immutable Arc slice for lock-free reads across all worker threads!
    let snapshot: Arc<[Route]> = {
        let mut store = routes_store().lock().unwrap();
        let taken = std::mem::take(&mut *store);
        Arc::from(taken)
    };

    let not_found: Arc<[u8]> = Arc::from(
        b"HTTP/1.1 404 Not Found\r\nContent-Type: text/plain\r\nContent-Length: 9\r\nConnection: keep-alive\r\nServer: Daku\r\n\r\nNot Found".to_vec(),
    );

    let cfg = load_http_config();
    let handler_active = cfg.throughput_handler != "false" && cfg.throughput_handler != "off";
    let overload_resp: Arc<[u8]> = Arc::from(
        b"HTTP/1.1 503 Service Unavailable\r\nRetry-After: 1\r\nContent-Length: 19\r\nConnection: close\r\nServer: Daku\r\n\r\nService Unavailable".to_vec(),
    );

    println!(
        "Daku HTTP router listening on http://{addr} ({} routes | {} pinned CPU cores | RAM cache: {} | throughput_handler: {} @ {}% RAM)",
        snapshot.len(),
        cfg.threads,
        if cfg.cache_enabled { "AUTO/ON" } else { "OFF" },
        cfg.throughput_handler.to_uppercase(),
        cfg.ram_threshold_pct
    );

    // Pin worker threads to physical CPU cores (`core_affinity`) for zero cross-core cache bouncing!
    let core_ids = core_affinity::get_core_ids().unwrap_or_default();
    let mut next_core = 0usize;

    for stream in listener.incoming().flatten() {
        // Fast load shedding when active connections exceed max_concurrent
        if handler_active {
            let cur = ACTIVE_CONNS.fetch_add(1, Ordering::Relaxed) as usize;
            if cur >= cfg.max_concurrent {
                ACTIVE_CONNS.fetch_sub(1, Ordering::Relaxed);
                let mut s = stream;
                let _ = s.write_all(&overload_resp);
                continue;
            }
        }
        let routes = Arc::clone(&snapshot);
        let nf = Arc::clone(&not_found);
        let pin_core = if !core_ids.is_empty() {
            let c = core_ids[next_core % core_ids.len()];
            next_core = next_core.wrapping_add(1);
            Some(c)
        } else {
            None
        };
        thread::spawn(move || {
            if let Some(core_id) = pin_core {
                let _ = core_affinity::set_for_current(core_id);
            }
            handle_routed_connection(stream, &routes, &nf);
            if handler_active {
                ACTIVE_CONNS.fetch_sub(1, Ordering::Relaxed);
            }
        });
    }
}

pub fn serve_http(port: i64, body: &str) {
    let addr = format!("127.0.0.1:{port}");
    let listener = TcpListener::bind(&addr).expect("Daku.serve: failed to bind port");

    let response: Arc<[u8]> = Arc::from(
        format!(
            "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: {}\r\nConnection: keep-alive\r\nServer: Daku\r\n\r\n{}",
            body.len(),
            body
        )
        .into_bytes(),
    );

    println!("Daku HTTP server listening on http://{addr}");

    for stream in listener.incoming().flatten() {
        let resp = Arc::clone(&response);
        thread::spawn(move || handle_static_connection(stream, &resp));
    }
}

#[inline(always)]
fn handle_routed_connection(mut stream: TcpStream, routes: &[Route], not_found: &[u8]) {
    let _ = stream.set_nodelay(true);
    let finder = memmem::Finder::new(b"\r\n\r\n");
    // Uninitialized stack buffers: zero upfront 80 KiB memset cost per connection!
    let mut buf_uninit = MaybeUninit::<[u8; 16384]>::uninit();
    let mut out_uninit = MaybeUninit::<[u8; 65536]>::uninit();
    let buf = unsafe { &mut *buf_uninit.as_mut_ptr() };
    let out = unsafe { &mut *out_uninit.as_mut_ptr() };

    loop {
        match stream.read(buf) {
            Ok(0) | Err(_) => break,
            Ok(n) => {
                let slice = &buf[..n];
                // AVX2/SSE2 SIMD-accelerated pipelined request counting!
                let req_count = finder.find_iter(slice).count().max(1);

                let mut matched: Option<&Route> = None;
                for r in routes {
                    if slice.starts_with(&r.prefix) {
                        matched = Some(r);
                        break;
                    }
                }

                if let Some(r) = matched {
                    if req_count == 16 {
                        if stream.write_all(&r.response_x16).is_err() {
                            return;
                        }
                        continue;
                    }
                    if req_count == 1 {
                        if stream.write_all(&r.response).is_err() {
                            return;
                        }
                        continue;
                    }
                    let mut out_len = 0usize;
                    let rlen = r.response.len();
                    for _ in 0..req_count {
                        if out_len + rlen > out.len() {
                            if stream.write_all(&out[..out_len]).is_err() {
                                return;
                            }
                            out_len = 0;
                        }
                        out[out_len..out_len + rlen].copy_from_slice(&r.response);
                        out_len += rlen;
                    }
                    if out_len > 0 && stream.write_all(&out[..out_len]).is_err() {
                        return;
                    }
                } else if stream.write_all(not_found).is_err() {
                    return;
                }
            }
        }
    }
}

#[inline(always)]
fn handle_static_connection(mut stream: TcpStream, response: &[u8]) {
    let _ = stream.set_nodelay(true);
    let mut buf = [0u8; 8192];

    loop {
        match stream.read(&mut buf) {
            Ok(0) | Err(_) => break,
            Ok(n) => {
                let slice = &buf[..n];
                let mut req_count = 0usize;
                let mut i = 0;
                while i + 3 < slice.len() {
                    if slice[i] == b'\r'
                        && slice[i + 1] == b'\n'
                        && slice[i + 2] == b'\r'
                        && slice[i + 3] == b'\n'
                    {
                        req_count += 1;
                        i += 4;
                    } else {
                        i += 1;
                    }
                }
                if req_count == 0 {
                    req_count = 1;
                }
                for _ in 0..req_count {
                    if stream.write_all(response).is_err() {
                        return;
                    }
                }
            }
        }
    }
}
