use serde_json::{json, Value};
use std::cell::RefCell;
use std::ffi::{c_char, CStr, CString};

thread_local! {
    static PCM: RefCell<Vec<f32>> = const { RefCell::new(Vec::new()) };
}

unsafe fn parse(ptr: *const c_char) -> Option<Value> {
    if ptr.is_null() {
        return None;
    }
    serde_json::from_slice(CStr::from_ptr(ptr).to_bytes()).ok()
}

/// # Safety
/// Input must be a valid NUL-terminated UTF-8 JSON string or null.
#[no_mangle]
pub unsafe extern "C" fn cw_request(ptr: *const c_char) -> *mut c_char {
    let response = match parse(ptr) {
        Some(r) => crate::request(&r),
        None => json!({"error":"Could not read practice data."}),
    };
    // JSON escapes embedded NULs.
    CString::new(response.to_string()).unwrap().into_raw()
}

/// # Safety
/// Pass an unchanged, live cw_request result once.
#[no_mangle]
pub unsafe extern "C" fn cw_free(ptr: *mut c_char) {
    if !ptr.is_null() {
        drop(CString::from_raw(ptr));
    }
}

/// # Safety
/// Input as for cw_request. Copy samples before calling cw_audio again on this thread.
#[no_mangle]
pub unsafe extern "C" fn cw_audio(ptr: *const c_char) -> *const f32 {
    let samples = parse(ptr)
        .map(|r| crate::dsp::render(&r))
        .unwrap_or_default();
    PCM.with(|pcm| {
        *pcm.borrow_mut() = samples;
        pcm.borrow().as_ptr()
    })
}

#[no_mangle]
pub extern "C" fn cw_audio_len() -> u32 {
    PCM.with(|pcm| pcm.borrow().len() as u32)
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn cw_alloc(len: usize) -> *mut u8 {
    Box::into_raw(vec![0u8; len].into_boxed_slice()).cast()
}

/// # Safety
/// Pass the original allocation with its exact length once.
#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub unsafe extern "C" fn cw_dealloc(ptr: *mut u8, len: usize) {
    drop(Box::from_raw(std::ptr::slice_from_raw_parts_mut(ptr, len)));
}
