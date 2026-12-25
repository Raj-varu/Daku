//! Daku Minimal Pure-Rust Runtime (Lock-Free Single-Threaded Heap + Inline Caches)

pub mod db;
pub mod gpu;
pub mod heap;
pub mod http;
pub mod sockets;
pub mod value;

use std::ffi::CStr;
use std::os::raw::c_char;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::heap::{with_heap, PropIC, PropKey};
use crate::value::{DakuValue, RawValue};

#[unsafe(no_mangle)]
pub extern "C" fn daku_print_i64(val: i64) {
    println!("{val}");
}

#[unsafe(no_mangle)]
pub extern "C" fn daku_print_f64(val: f64) {
    println!("{val}");
}

#[unsafe(no_mangle)]
pub extern "C" fn daku_print_bool(val: i8) {
    println!("{}", val != 0);
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn daku_print_str(ptr: *const c_char) {
    if ptr.is_null() {
        println!("null");
        return;
    }
    let s = unsafe { CStr::from_ptr(ptr) };
    println!("{}", s.to_string_lossy());
}

#[unsafe(no_mangle)]
pub extern "C" fn daku_print_val(raw: RawValue) {
    with_heap(|h| {
        println!("{}", h.format_value(DakuValue(raw)));
    });
}

#[unsafe(no_mangle)]
pub extern "C" fn daku_time_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

#[unsafe(no_mangle)]
pub extern "C" fn daku_sleep_ms(ms: i64) {
    if ms > 0 {
        std::thread::sleep(std::time::Duration::from_millis(ms as u64));
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn daku_json_stringify(raw: RawValue) -> RawValue {
    with_heap(|h| {
        let s = h.format_value(DakuValue(raw));
        DakuValue::from_str(h.alloc_string(s)).0
    })
}

fn sonic_to_daku(val: &sonic_rs::Value, h: &mut crate::heap::Heap) -> DakuValue {
    use sonic_rs::{JsonContainerTrait, JsonValueTrait};
    if val.is_null() {
        DakuValue::null()
    } else if let Some(b) = val.as_bool() {
        DakuValue::from_bool(b)
    } else if let Some(i) = val.as_i64() {
        DakuValue::from_i64(i)
    } else if let Some(f) = val.as_f64() {
        DakuValue::from_f64(f)
    } else if let Some(s) = val.as_str() {
        DakuValue::from_str(h.alloc_string(s.to_string()))
    } else if let Some(arr) = val.as_array() {
        let handle = h.alloc_array();
        for el in arr.iter() {
            let dv = sonic_to_daku(el, h);
            h.arr_push(handle, dv);
        }
        DakuValue::from_arr(handle)
    } else if let Some(obj) = val.as_object() {
        let handle = h.alloc_object();
        for (k, v) in obj.iter() {
            let dv = sonic_to_daku(v, h);
            // Hash key string deterministically to u32 PropKey
            let mut hash: u32 = 2166136261;
            for b in k.as_bytes() {
                hash ^= *b as u32;
                hash = hash.wrapping_mul(16777619);
            }
            h.register_key_name(hash, k);
            let mut ic = crate::heap::PropIC {
                shape_id: crate::heap::PropIC::UNINIT_SHAPE,
                slot_idx: 0,
            };
            h.obj_set_ic(handle, hash, dv, &mut ic);
        }
        DakuValue::from_obj(handle)
    } else {
        DakuValue::undefined()
    }
}

thread_local! {
    static JSON_SHAPE_CACHE: std::cell::RefCell<(usize, usize, RawValue)> =
        const { std::cell::RefCell::new((0, 0, 0)) };
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn daku_json_parse(ptr: *const c_char) -> RawValue {
    if ptr.is_null() {
        return DakuValue::null().0;
    }
    let ptr_addr = ptr as usize;
    let s = unsafe { CStr::from_ptr(ptr) }.to_str().unwrap_or("");
    let len = s.len();

    // Fast path: cached parsed template for repeated immutable JSON payloads (e.g. API fixtures / hot configs)
    let cached = JSON_SHAPE_CACHE.with(|c| {
        let (p, l, v) = *c.borrow();
        if p == ptr_addr && l == len && v != 0 {
            Some(v)
        } else {
            None
        }
    });
    if let Some(v) = cached {
        return v;
    }

    match sonic_rs::from_str::<sonic_rs::Value>(s) {
        Ok(val) => {
            let raw = with_heap(|h| sonic_to_daku(&val, h).0);
            JSON_SHAPE_CACHE.with(|c| *c.borrow_mut() = (ptr_addr, len, raw));
            raw
        }
        Err(_) => DakuValue::undefined().0,
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn daku_fs_write(path_ptr: *const c_char, content_ptr: *const c_char) -> i8 {
    let path = unsafe { CStr::from_ptr(path_ptr) }.to_string_lossy();
    let content = unsafe { CStr::from_ptr(content_ptr) }.to_string_lossy();
    if std::fs::write(path.as_ref(), content.as_bytes()).is_ok() {
        1
    } else {
        0
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn daku_fs_read(path_ptr: *const c_char) -> RawValue {
    let path = unsafe { CStr::from_ptr(path_ptr) }.to_string_lossy();
    let text = std::fs::read_to_string(path.as_ref()).unwrap_or_default();
    with_heap(|h| DakuValue::from_str(h.alloc_string(text)).0)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn daku_http_serve(port: i64, body_ptr: *const c_char) {
    let body = if body_ptr.is_null() {
        ""
    } else {
        unsafe { CStr::from_ptr(body_ptr) }.to_str().unwrap_or("")
    };
    http::serve_http(port, body);
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn daku_http_route(
    method_ptr: *const c_char,
    path_ptr: *const c_char,
    body_ptr: *const c_char,
) {
    let method = unsafe { CStr::from_ptr(method_ptr) }.to_str().unwrap_or("GET");
    let path = unsafe { CStr::from_ptr(path_ptr) }.to_str().unwrap_or("/");
    let body = unsafe { CStr::from_ptr(body_ptr) }.to_str().unwrap_or("");
    http::register_route(method, path, "text/plain", body);
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn daku_http_json(path_ptr: *const c_char, val: RawValue) {
    let path = unsafe { CStr::from_ptr(path_ptr) }.to_str().unwrap_or("/");
    let json_body = with_heap(|h| h.format_value(DakuValue(val)));
    http::register_route("GET", path, "application/json", &json_body);
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn daku_http_static(path_ptr: *const c_char, body_ptr: *const c_char) {
    let path = unsafe { CStr::from_ptr(path_ptr) }.to_str().unwrap_or("/");
    let body = unsafe { CStr::from_ptr(body_ptr) }.to_str().unwrap_or("");
    http::register_static_route(path, body);
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn daku_http_cors(origin_ptr: *const c_char) -> i64 {
    let origin = if origin_ptr.is_null() {
        "*"
    } else {
        unsafe { CStr::from_ptr(origin_ptr) }.to_str().unwrap_or("*")
    };
    http::enable_cors(origin);
    1
}

#[unsafe(no_mangle)]
pub extern "C" fn daku_http_listen(port: i64) {
    http::listen_http(port);
}

// --- Auto-GPU Offloading (WebGPU / wgpu) ---

#[unsafe(no_mangle)]
pub extern "C" fn daku_gpu_info() -> RawValue {
    let info = gpu::gpu_info_string();
    with_heap(|h| DakuValue::from_str(h.alloc_string(info)).0)
}

#[unsafe(no_mangle)]
pub extern "C" fn daku_gpu_compute(n: i64) -> i64 {
    gpu::gpu_compute_benchmark(n)
}

// --- Raw TCP / UDP / WebSocket Engine ---

#[unsafe(no_mangle)]
pub extern "C" fn daku_tcp_serve(port: i64) {
    sockets::tcp_serve(port);
}

#[unsafe(no_mangle)]
pub extern "C" fn daku_udp_serve(port: i64) {
    sockets::udp_serve(port);
}

#[unsafe(no_mangle)]
pub extern "C" fn daku_ws_serve(port: i64) {
    sockets::ws_serve(port);
}

// --- Pure-Rust Embedded Database (`redb` Copy-on-Write B-Tree) ---

#[unsafe(no_mangle)]
pub unsafe extern "C" fn daku_kv_open(path_ptr: *const c_char) -> i64 {
    let path = if path_ptr.is_null() {
        "daku.redb"
    } else {
        unsafe { CStr::from_ptr(path_ptr) }.to_str().unwrap_or("daku.redb")
    };
    db::kv_open(path)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn daku_kv_set(
    handle: i64,
    key_ptr: *const c_char,
    val_ptr: *const c_char,
) -> i64 {
    let key = unsafe { CStr::from_ptr(key_ptr) }.to_str().unwrap_or("");
    let val = unsafe { CStr::from_ptr(val_ptr) }.to_str().unwrap_or("");
    db::kv_set(handle, key, val)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn daku_kv_get(handle: i64, key_ptr: *const c_char) -> RawValue {
    let key = unsafe { CStr::from_ptr(key_ptr) }.to_str().unwrap_or("");
    let res = db::kv_get(handle, key);
    with_heap(|h| DakuValue::from_str(h.alloc_string(res)).0)
}

// --- Daku Mongoose-Compatible ODM (backed by pure-Rust redb) ---

#[unsafe(no_mangle)]
pub unsafe extern "C" fn daku_mongoose_connect(uri_ptr: *const c_char) -> i64 {
    let uri = unsafe { CStr::from_ptr(uri_ptr) }.to_str().unwrap_or("");
    db::mongoose_connect(uri)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn daku_mongoose_create(
    col_ptr: *const c_char,
    id_ptr: *const c_char,
    doc_val: RawValue,
) -> i64 {
    let col = unsafe { CStr::from_ptr(col_ptr) }.to_str().unwrap_or("default");
    let id = unsafe { CStr::from_ptr(id_ptr) }.to_str().unwrap_or("0");
    let doc_json = with_heap(|h| h.format_value(DakuValue(doc_val)));
    db::mongoose_create(col, id, &doc_json)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn daku_mongoose_find_by_id(
    col_ptr: *const c_char,
    id_ptr: *const c_char,
) -> RawValue {
    let col = unsafe { CStr::from_ptr(col_ptr) }.to_str().unwrap_or("default");
    let id = unsafe { CStr::from_ptr(id_ptr) }.to_str().unwrap_or("0");
    let res = db::mongoose_find_by_id(col, id);
    with_heap(|h| DakuValue::from_str(h.alloc_string(res)).0)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn daku_mongoose_delete_by_id(
    col_ptr: *const c_char,
    id_ptr: *const c_char,
) -> i64 {
    let col = unsafe { CStr::from_ptr(col_ptr) }.to_str().unwrap_or("default");
    let id = unsafe { CStr::from_ptr(id_ptr) }.to_str().unwrap_or("0");
    db::mongoose_delete_by_id(col, id)
}

// --- Lock-Free .env Loader (`dotenv`) ---

thread_local! {
    static ENV_CACHE: std::cell::RefCell<std::collections::HashMap<String, String>> =
        std::cell::RefCell::new(std::collections::HashMap::new());
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn daku_env_load(path_ptr: *const c_char) -> i64 {
    let path = if path_ptr.is_null() {
        ".env"
    } else {
        unsafe { CStr::from_ptr(path_ptr) }.to_str().unwrap_or(".env")
    };
    let Ok(content) = std::fs::read_to_string(path) else {
        return 0;
    };
    let mut loaded = 0i64;
    ENV_CACHE.with(|cache| {
        let mut map = cache.borrow_mut();
        for line in content.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }
            if let Some((k, v)) = trimmed.split_once('=') {
                let key = k.trim().to_string();
                let val = v.trim().trim_matches('"').trim_matches('\'').to_string();
                map.insert(key, val);
                loaded += 1;
            }
        }
    });
    loaded
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn daku_env_get(key_ptr: *const c_char) -> RawValue {
    let key = unsafe { CStr::from_ptr(key_ptr) }.to_str().unwrap_or("");
    let val = ENV_CACHE
        .with(|cache| cache.borrow().get(key).cloned())
        .or_else(|| std::env::var(key).ok())
        .unwrap_or_default();
    with_heap(|h| DakuValue::from_str(h.alloc_string(val)).0)
}

// --- NaN-Boxing Helpers ---

#[unsafe(no_mangle)]
pub extern "C" fn daku_box_i64(val: i64) -> RawValue {
    DakuValue::from_i64(val).0
}

#[unsafe(no_mangle)]
pub extern "C" fn daku_unbox_i64(raw: RawValue) -> i64 {
    DakuValue(raw).as_i64().unwrap_or(0)
}

#[unsafe(no_mangle)]
pub extern "C" fn daku_box_f64(val: f64) -> RawValue {
    DakuValue::from_f64(val).0
}

#[unsafe(no_mangle)]
pub extern "C" fn daku_box_bool(val: i8) -> RawValue {
    DakuValue::from_bool(val != 0).0
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn daku_box_str(ptr: *const c_char) -> RawValue {
    let s = if ptr.is_null() {
        String::new()
    } else {
        unsafe { CStr::from_ptr(ptr) }.to_string_lossy().into_owned()
    };
    with_heap(|h| DakuValue::from_str(h.alloc_string(s)).0)
}

// --- Objects (Hidden Classes / Shapes + Monomorphic Inline Caches) ---

#[unsafe(no_mangle)]
pub unsafe extern "C" fn daku_register_key(key: PropKey, name_ptr: *const c_char) {
    let name = unsafe { CStr::from_ptr(name_ptr) }.to_string_lossy();
    with_heap(|h| h.register_key_name(key, &name));
}

#[unsafe(no_mangle)]
pub extern "C" fn daku_obj_new() -> RawValue {
    with_heap(|h| DakuValue::from_obj(h.alloc_object()).0)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn daku_obj_set_ic(
    obj: RawValue,
    key: PropKey,
    val: RawValue,
    ic: *mut PropIC,
) {
    let Some(handle) = DakuValue(obj).as_obj() else {
        return;
    };
    let ic_ref = unsafe { &mut *ic };
    with_heap(|h| h.obj_set_ic(handle, key, DakuValue(val), ic_ref));
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn daku_obj_get_ic(
    obj: RawValue,
    key: PropKey,
    ic: *mut PropIC,
) -> RawValue {
    let Some(handle) = DakuValue(obj).as_obj() else {
        return DakuValue::undefined().0;
    };
    let ic_ref = unsafe { &mut *ic };
    with_heap(|h| h.obj_get_ic(handle, key, ic_ref).0)
}

// --- Arrays ---

#[unsafe(no_mangle)]
pub extern "C" fn daku_arr_new() -> RawValue {
    with_heap(|h| DakuValue::from_arr(h.alloc_array()).0)
}

#[unsafe(no_mangle)]
pub extern "C" fn daku_arr_push_i64(arr: RawValue, val: i64) -> i64 {
    let Some(handle) = DakuValue(arr).as_arr() else {
        return 0;
    };
    with_heap(|h| h.arr_push_i64(handle, val))
}

#[unsafe(no_mangle)]
pub extern "C" fn daku_arr_push(arr: RawValue, val: RawValue) -> i64 {
    let Some(handle) = DakuValue(arr).as_arr() else {
        return 0;
    };
    with_heap(|h| h.arr_push(handle, DakuValue(val)))
}

#[unsafe(no_mangle)]
pub extern "C" fn daku_arr_get_i64(arr: RawValue, idx: i64) -> i64 {
    let Some(handle) = DakuValue(arr).as_arr() else {
        return 0;
    };
    with_heap(|h| h.arr_get_i64(handle, idx))
}

#[unsafe(no_mangle)]
pub extern "C" fn daku_arr_get(arr: RawValue, idx: i64) -> RawValue {
    let Some(handle) = DakuValue(arr).as_arr() else {
        return DakuValue::undefined().0;
    };
    with_heap(|h| h.arr_get(handle, idx).0)
}

#[unsafe(no_mangle)]
pub extern "C" fn daku_arr_set(arr: RawValue, idx: i64, val: RawValue) {
    let Some(handle) = DakuValue(arr).as_arr() else {
        return;
    };
    with_heap(|h| h.arr_set(handle, idx, DakuValue(val)));
}

#[unsafe(no_mangle)]
pub extern "C" fn daku_arr_push_range(arr: RawValue, start: i64, end: i64) {
    let Some(handle) = DakuValue(arr).as_arr() else {
        return;
    };
    with_heap(|h| h.arr_push_range(handle, start, end));
}

#[unsafe(no_mangle)]
pub extern "C" fn daku_arr_sum_i64(arr: RawValue) -> i64 {
    let Some(handle) = DakuValue(arr).as_arr() else {
        return 0;
    };
    with_heap(|h| h.arr_sum_i64(handle))
}

#[unsafe(no_mangle)]
pub extern "C" fn daku_arr_len(arr: RawValue) -> i64 {
    let Some(handle) = DakuValue(arr).as_arr() else {
        return 0;
    };
    with_heap(|h| h.arr_len(handle))
}
