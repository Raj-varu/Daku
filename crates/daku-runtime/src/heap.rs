//! Lock-Free Single-Threaded GC Heap with Hidden Classes (Shapes) & Inline Caches.

use std::cell::UnsafeCell;
use std::collections::HashMap;

use crate::value::DakuValue;

pub type PropKey = u32;

/// Data-driven Monomorphic Inline Cache (stored per property access site).
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct PropIC {
    pub shape_id: u32,
    pub slot_idx: u32,
}

impl PropIC {
    pub const UNINIT_SHAPE: u32 = u32::MAX;
}

/// Hidden Class (Shape) mapping interned `PropKey` (u32) to dense slot indices.
#[derive(Debug, Clone)]
pub struct Shape {
    pub slots: HashMap<PropKey, usize>,
    pub transitions: HashMap<PropKey, usize>,
}

impl Shape {
    pub fn empty() -> Self {
        Self {
            slots: HashMap::new(),
            transitions: HashMap::new(),
        }
    }
}

#[derive(Debug)]
pub struct DakuObject {
    pub shape_id: usize,
    pub fields: Vec<DakuValue>,
    pub marked: bool,
}

#[derive(Debug)]
pub enum ArrayElements {
    PackedI64(Vec<i64>),
    Values(Vec<DakuValue>),
}

#[derive(Debug)]
pub struct DakuArray {
    pub elements: ArrayElements,
    pub marked: bool,
}

#[derive(Debug)]
pub struct DakuString {
    pub data: String,
    pub marked: bool,
}

pub struct Heap {
    pub shapes: Vec<Shape>,
    pub key_names: HashMap<PropKey, String>,
    pub objects: Vec<Option<DakuObject>>,
    pub arrays: Vec<Option<DakuArray>>,
    pub strings: Vec<Option<DakuString>>,
    pub alloc_count: usize,
    pub gc_threshold: usize,
}

impl Heap {
    pub fn new() -> Self {
        Self {
            shapes: vec![Shape::empty()],
            key_names: HashMap::new(),
            objects: Vec::new(),
            arrays: Vec::new(),
            strings: Vec::new(),
            alloc_count: 0,
            gc_threshold: 4096,
        }
    }

    #[inline]
    pub fn register_key_name(&mut self, key: PropKey, name: &str) {
        self.key_names.entry(key).or_insert_with(|| name.to_string());
    }

    #[inline]
    pub fn alloc_object(&mut self) -> u32 {
        self.alloc_count += 1;
        let id = self.objects.len() as u32;
        self.objects.push(Some(DakuObject {
            shape_id: 0,
            fields: Vec::with_capacity(4),
            marked: false,
        }));
        id
    }

    #[inline(always)]
    pub fn obj_set_ic(&mut self, handle: u32, key: PropKey, val: DakuValue, ic: &mut PropIC) {
        let Some(Some(obj)) = self.objects.get_mut(handle as usize) else {
            return;
        };
        // Fast path: monomorphic Inline Cache hit!
        if obj.shape_id as u32 == ic.shape_id {
            unsafe {
                *obj.fields.get_unchecked_mut(ic.slot_idx as usize) = val;
            }
            return;
        }
        self.obj_set_slow(handle, key, val, ic);
    }

    #[cold]
    fn obj_set_slow(&mut self, handle: u32, key: PropKey, val: DakuValue, ic: &mut PropIC) {
        let Some(Some(obj)) = self.objects.get(handle as usize) else {
            return;
        };
        let shape_id = obj.shape_id;

        if let Some(&slot) = self.shapes[shape_id].slots.get(&key) {
            if let Some(Some(obj)) = self.objects.get_mut(handle as usize) {
                obj.fields[slot] = val;
                ic.shape_id = shape_id as u32;
                ic.slot_idx = slot as u32;
            }
            return;
        }

        let next_shape_id = if let Some(&next) = self.shapes[shape_id].transitions.get(&key) {
            next
        } else {
            let mut new_shape = Shape {
                slots: self.shapes[shape_id].slots.clone(),
                transitions: HashMap::new(),
            };
            let new_slot = new_shape.slots.len();
            new_shape.slots.insert(key, new_slot);
            let new_id = self.shapes.len();
            self.shapes.push(new_shape);
            self.shapes[shape_id].transitions.insert(key, new_id);
            new_id
        };

        if let Some(Some(obj)) = self.objects.get_mut(handle as usize) {
            let slot = obj.fields.len();
            obj.shape_id = next_shape_id;
            obj.fields.push(val);
            ic.shape_id = next_shape_id as u32;
            ic.slot_idx = slot as u32;
        }
    }

    #[inline(always)]
    pub fn obj_get_ic(&self, handle: u32, key: PropKey, ic: &mut PropIC) -> DakuValue {
        let Some(Some(obj)) = self.objects.get(handle as usize) else {
            return DakuValue::undefined();
        };
        // Fast path: monomorphic Inline Cache hit!
        if obj.shape_id as u32 == ic.shape_id {
            return unsafe { *obj.fields.get_unchecked(ic.slot_idx as usize) };
        }
        self.obj_get_slow(obj, key, ic)
    }

    #[cold]
    fn obj_get_slow(&self, obj: &DakuObject, key: PropKey, ic: &mut PropIC) -> DakuValue {
        if let Some(&slot) = self.shapes[obj.shape_id].slots.get(&key) {
            ic.shape_id = obj.shape_id as u32;
            ic.slot_idx = slot as u32;
            obj.fields.get(slot).copied().unwrap_or(DakuValue::undefined())
        } else {
            DakuValue::undefined()
        }
    }

    #[inline]
    pub fn alloc_array(&mut self) -> u32 {
        self.alloc_count += 1;
        let id = self.arrays.len() as u32;
        self.arrays.push(Some(DakuArray {
            elements: ArrayElements::PackedI64(Vec::new()),
            marked: false,
        }));
        id
    }

    #[inline(always)]
    pub fn arr_push_i64(&mut self, handle: u32, val: i64) -> i64 {
        if let Some(Some(arr)) = self.arrays.get_mut(handle as usize) {
            match &mut arr.elements {
                ArrayElements::PackedI64(v) => {
                    v.push(val);
                    v.len() as i64
                }
                ArrayElements::Values(v) => {
                    v.push(DakuValue::from_i64(val));
                    v.len() as i64
                }
            }
        } else {
            0
        }
    }

    #[inline(always)]
    pub fn arr_push(&mut self, handle: u32, val: DakuValue) -> i64 {
        if let Some(Some(arr)) = self.arrays.get_mut(handle as usize) {
            match &mut arr.elements {
                ArrayElements::PackedI64(v) => {
                    if let Some(n) = val.as_i64() {
                        if !val.is_f64() {
                            v.push(n);
                            return v.len() as i64;
                        }
                    }
                    let mut boxed: Vec<DakuValue> =
                        v.iter().map(|&n| DakuValue::from_i64(n)).collect();
                    boxed.push(val);
                    let len = boxed.len() as i64;
                    arr.elements = ArrayElements::Values(boxed);
                    len
                }
                ArrayElements::Values(v) => {
                    v.push(val);
                    v.len() as i64
                }
            }
        } else {
            0
        }
    }

    #[inline(always)]
    pub fn arr_get_i64(&self, handle: u32, idx: i64) -> i64 {
        if idx < 0 {
            return 0;
        }
        if let Some(Some(arr)) = self.arrays.get(handle as usize) {
            match &arr.elements {
                ArrayElements::PackedI64(v) => v.get(idx as usize).copied().unwrap_or(0),
                ArrayElements::Values(v) => v
                    .get(idx as usize)
                    .and_then(|x| x.as_i64())
                    .unwrap_or(0),
            }
        } else {
            0
        }
    }

    #[inline(always)]
    pub fn arr_get(&self, handle: u32, idx: i64) -> DakuValue {
        if idx < 0 {
            return DakuValue::undefined();
        }
        if let Some(Some(arr)) = self.arrays.get(handle as usize) {
            match &arr.elements {
                ArrayElements::PackedI64(v) => v
                    .get(idx as usize)
                    .map(|&n| DakuValue::from_i64(n))
                    .unwrap_or(DakuValue::undefined()),
                ArrayElements::Values(v) => v
                    .get(idx as usize)
                    .copied()
                    .unwrap_or(DakuValue::undefined()),
            }
        } else {
            DakuValue::undefined()
        }
    }

    #[inline(always)]
    pub fn arr_set(&mut self, handle: u32, idx: i64, val: DakuValue) {
        if idx < 0 {
            return;
        }
        if let Some(Some(arr)) = self.arrays.get_mut(handle as usize) {
            let u = idx as usize;
            match &mut arr.elements {
                ArrayElements::PackedI64(v) => {
                    if let Some(n) = val.as_i64() {
                        if !val.is_f64() {
                            if u >= v.len() {
                                v.resize(u + 1, 0);
                            }
                            v[u] = n;
                            return;
                        }
                    }
                    let mut boxed: Vec<DakuValue> =
                        v.iter().map(|&n| DakuValue::from_i64(n)).collect();
                    if u >= boxed.len() {
                        boxed.resize(u + 1, DakuValue::undefined());
                    }
                    boxed[u] = val;
                    arr.elements = ArrayElements::Values(boxed);
                }
                ArrayElements::Values(v) => {
                    if u >= v.len() {
                        v.resize(u + 1, DakuValue::undefined());
                    }
                    v[u] = val;
                }
            }
        }
    }

    #[inline(always)]
    pub fn arr_push_range(&mut self, handle: u32, start: i64, end: i64) {
        if end <= start {
            return;
        }
        let count = (end - start) as usize;
        if let Some(Some(arr)) = self.arrays.get_mut(handle as usize) {
            if let ArrayElements::PackedI64(v) = &mut arr.elements {
                v.reserve(count);
                let base_len = v.len();
                unsafe {
                    let ptr = v.as_mut_ptr().add(base_len);
                    for k in 0..count {
                        *ptr.add(k) = start + k as i64;
                    }
                    v.set_len(base_len + count);
                }
            }
        }
    }

    #[inline(always)]
    pub fn arr_sum_i64(&self, handle: u32) -> i64 {
        if let Some(Some(arr)) = self.arrays.get(handle as usize) {
            match &arr.elements {
                ArrayElements::PackedI64(v) => {
                    // 4-way unrolled accumulator so LLVM auto-vectorizes with AVX2 vpaddq
                    let mut s0 = 0i64;
                    let mut s1 = 0i64;
                    let mut s2 = 0i64;
                    let mut s3 = 0i64;
                    let chunks = v.chunks_exact(4);
                    let rem = chunks.remainder();
                    for c in chunks {
                        s0 = s0.wrapping_add(c[0]);
                        s1 = s1.wrapping_add(c[1]);
                        s2 = s2.wrapping_add(c[2]);
                        s3 = s3.wrapping_add(c[3]);
                    }
                    let mut total = s0.wrapping_add(s1).wrapping_add(s2).wrapping_add(s3);
                    for &x in rem {
                        total = total.wrapping_add(x);
                    }
                    total
                }
                ArrayElements::Values(v) => v.iter().filter_map(|x| x.as_i64()).sum(),
            }
        } else {
            0
        }
    }

    #[inline(always)]
    pub fn arr_len(&self, handle: u32) -> i64 {
        if let Some(Some(arr)) = self.arrays.get(handle as usize) {
            match &arr.elements {
                ArrayElements::PackedI64(v) => v.len() as i64,
                ArrayElements::Values(v) => v.len() as i64,
            }
        } else {
            0
        }
    }

    pub fn alloc_string(&mut self, s: String) -> u32 {
        self.alloc_count += 1;
        let id = self.strings.len() as u32;
        self.strings.push(Some(DakuString {
            data: s,
            marked: false,
        }));
        id
    }

    pub fn format_value(&self, val: DakuValue) -> String {
        if let Some(n) = val.as_i64() {
            if !val.is_f64() {
                return n.to_string();
            }
        }
        if let Some(f) = val.as_f64() {
            return f.to_string();
        }
        if let Some(b) = val.as_bool() {
            return b.to_string();
        }
        if val.is_null() {
            return "null".into();
        }
        if val.is_undefined() {
            return "undefined".into();
        }
        if let Some(h) = val.as_str() {
            if let Some(Some(s)) = self.strings.get(h as usize) {
                return s.data.clone();
            }
        }
        if let Some(h) = val.as_arr() {
            if let Some(Some(a)) = self.arrays.get(h as usize) {
                let items: Vec<String> = match &a.elements {
                    ArrayElements::PackedI64(v) => v.iter().map(|n| n.to_string()).collect(),
                    ArrayElements::Values(v) => v.iter().map(|x| self.format_value(*x)).collect(),
                };
                return format!("[ {} ]", items.join(", "));
            }
        }
        if let Some(h) = val.as_obj() {
            if let Some(Some(o)) = self.objects.get(h as usize) {
                let shape = &self.shapes[o.shape_id];
                let mut pairs: Vec<(usize, PropKey)> =
                    shape.slots.iter().map(|(&k, &v)| (v, k)).collect();
                pairs.sort_by_key(|(slot, _)| *slot);
                let items: Vec<String> = pairs
                    .into_iter()
                    .map(|(slot, k)| {
                        let name = self
                            .key_names
                            .get(&k)
                            .map(|s| s.as_str())
                            .unwrap_or("?");
                        format!("{name}: {}", self.format_value(o.fields[slot]))
                    })
                    .collect();
                return format!("{{ {} }}", items.join(", "));
            }
        }
        "undefined".into()
    }
}

thread_local! {
    static LOCAL_HEAP: UnsafeCell<Heap> = UnsafeCell::new(Heap::new());
}

/// Lock-free single-threaded heap access (JS isolate is single-threaded).
#[inline(always)]
pub fn with_heap<R>(f: impl FnOnce(&mut Heap) -> R) -> R {
    LOCAL_HEAP.with(|cell| unsafe { f(&mut *cell.get()) })
}
