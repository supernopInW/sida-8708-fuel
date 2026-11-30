pub mod baht;
pub mod sida_rules;

use std::alloc::{alloc, dealloc, Layout};
use std::slice;

/// จองหน่วยความจำใน WASM สำหรับส่งสตริงจาก JS เข้า Rust
#[no_mangle]
pub extern "C" fn wasm_alloc(len: usize) -> *mut u8 {
    if len == 0 {
        return std::ptr::null_mut();
    }
    let layout = match Layout::from_size_align(len, 1) {
        Ok(l) => l,
        Err(_) => return std::ptr::null_mut(),
    };
    unsafe { alloc(layout) }
}

/// คืนหน่วยความจำใน WASM
#[no_mangle]
pub extern "C" fn wasm_dealloc(ptr: *mut u8, len: usize) {
    if ptr.is_null() || len == 0 {
        return;
    }
    if let Ok(layout) = Layout::from_size_align(len, 1) {
        unsafe { dealloc(ptr, layout) };
    }
}

/// แพ็ก (ptr, len) เป็น u64 เพื่อส่งสตริงกลับไปให้ JS อ่านแล้วคืนหน่วยความจำ
fn pack_string(s: String) -> u64 {
    let bytes = s.into_bytes();
    let len = bytes.len();
    let ptr = wasm_alloc(len);
    if ptr.is_null() {
        return 0;
    }
    unsafe {
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), ptr, len);
    }
    ((ptr as u64) << 32) | (len as u64)
}

fn read_str(ptr: *const u8, len: usize) -> String {
    if ptr.is_null() || len == 0 {
        return String::new();
    }
    let bytes = unsafe { slice::from_raw_parts(ptr, len) };
    String::from_utf8_lossy(bytes).into_owned()
}

fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 4);
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out
}

/// คืนเวอร์ชัน Rust Core Engine
#[no_mangle]
pub extern "C" fn rust_version() -> u64 {
    pack_string("sida_core 1.0.0 (Rust/WASM)".to_string())
}

/// คำนวณค่าน้ำมันเชื้อเพลิง (ปัดกม.ลงเสมอ)
#[no_mangle]
pub extern "C" fn rust_calc_fuel(km: f64, rate: f64) -> f64 {
    baht::calc_fuel_amount(km, rate)
}

/// คำนวณเบี้ยเลี้ยงพร้อมเพดานงบ
#[no_mangle]
pub extern "C" fn rust_calc_allowance(days: f64, rate: f64, cap: f64) -> f64 {
    baht::calc_allowance(days, rate, cap)
}

/// แปลงจำนวนเงินเป็นคำอ่านภาษาไทยมาตรฐานราชการ
#[no_mangle]
pub extern "C" fn rust_to_thai_baht_text(amount: f64) -> u64 {
    pack_string(baht::to_thai_baht_text(amount))
}

/// ตรวจสอบพิกัดจริงของกิจกรรมใน อ.สีดา
/// Input: UTF-8 string รูปแบบ "activity\x1fdetail\x1ftambon\x1fseed\x1fvisit_csv"
/// Output: JSON string `{"locationRaw":"...","targetCount":"...","detail":"..."}` หรือ `null`
#[no_mangle]
pub extern "C" fn rust_resolve_sida_place(ptr: *const u8, len: usize) -> u64 {
    let raw = read_str(ptr, len);
    let parts: Vec<&str> = raw.split('\x1f').collect();
    let act = parts.first().copied().unwrap_or("");
    let det = parts.get(1).copied().unwrap_or("");
    let tam = parts.get(2).copied().unwrap_or("");
    let seed: u64 = parts.get(3).and_then(|s| s.parse().ok()).unwrap_or(0);
    let mut visits = vec![0u32; 16];
    if let Some(v_csv) = parts.get(4) {
        for (i, item) in v_csv.split(',').enumerate() {
            if i < visits.len() {
                if let Ok(v) = item.trim().parse::<u32>() {
                    visits[i] = v;
                }
            }
        }
    }

    match sida_rules::resolve_sida_locked_place(act, det, tam, seed, &visits) {
        Some(lp) => {
            let det_json = match lp.detail {
                Some(d) => format!("\"{}\"", json_escape(&d)),
                None => "null".to_string(),
            };
            let json = format!(
                "{{\"locationRaw\":\"{}\",\"targetCount\":\"{}\",\"detail\":{}}}",
                json_escape(&lp.location_raw),
                json_escape(&lp.target_count),
                det_json
            );
            pack_string(json)
        }
        None => pack_string("null".to_string()),
    }
}
