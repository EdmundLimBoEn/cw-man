//! Optional C ABI for one 8 kHz stream. See CWVail.h for pointer and lifetime rules.
#![cfg_attr(target_arch = "wasm32", no_std)]

use core::{ffi::c_void, mem::size_of, ptr};

#[cfg(target_arch = "wasm32")]
#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    core::arch::wasm32::unreachable()
}

type Handle = *mut c_void;
const HOP: usize = 85;
const FE_DELAY: i32 = 6;

extern "C" {
    fn calloc(count: usize, size: usize) -> Handle;
    fn free(ptr: Handle);
    fn API_New() -> Handle;
    fn API_Free(api: Handle);
    fn API_FeedBins(api: Handle, bins: *const f32, outside: f32) -> i32;
    fn API_Flush(api: Handle, silent: i32) -> i32;
    fn API_Wpm(api: Handle) -> i32;
    fn API_Pitch(api: Handle) -> i32;
    fn vail_fe_new() -> Handle;
    fn vail_fe_free(fe: Handle);
    fn vail_fe_process(fe: Handle, samples: *const i16) -> *const f32;
    fn vail_fe_bins(fe: Handle) -> *const f32;
    fn vail_fe_outside(fe: Handle) -> f32;
    fn vail_current_text(api: Handle, text: *mut u8, capacity: i32) -> i32;
}

pub struct Decoder {
    api: Handle,
    fe: Handle,
    input: [i16; HOP],
    text: [u8; 1536], // 500 message entries with up to two spaces each and a terminator
}

#[no_mangle]
pub extern "C" fn cw_vail_new() -> *mut Decoder {
    // The first API_New builds shared tables. Each worklet has its own WASM instance.
    #[cfg(not(target_arch = "wasm32"))]
    let _guard = {
        static INIT: std::sync::Mutex<()> = std::sync::Mutex::new(());
        INIT.lock().unwrap()
    };
    unsafe {
        let d = calloc(1, size_of::<Decoder>()).cast::<Decoder>();
        if !d.is_null() {
            (*d).api = API_New();
            (*d).fe = vail_fe_new();
            if (*d).api.is_null() || (*d).fe.is_null() {
                cw_vail_free(d);
                return ptr::null_mut();
            }
        }
        d
    }
}

/// # Safety
/// Use a live, exclusively held handle. Write only the next 85 samples.
#[no_mangle]
pub unsafe extern "C" fn cw_vail_input(d: *mut Decoder) -> *mut i16 {
    (*d).input.as_mut_ptr()
}

/// # Safety
/// Use a live, exclusively held handle with a complete input frame.
#[no_mangle]
pub unsafe extern "C" fn cw_vail_feed(d: *mut Decoder) {
    let fe = (*d).fe;
    vail_fe_process(fe, (*d).input.as_ptr());
    API_FeedBins((*d).api, vail_fe_bins(fe), vail_fe_outside(fe));
}

/// # Safety
/// Call once on a live, exclusively held handle at end of stream.
#[no_mangle]
pub unsafe extern "C" fn cw_vail_finish(d: *mut Decoder) {
    (*d).input = [0; HOP];
    for _ in 0..FE_DELAY {
        cw_vail_feed(d);
    }
    API_Flush((*d).api, FE_DELAY);
}

/// # Safety
/// Use a live, exclusively held handle. Copy the result before the next call.
#[no_mangle]
pub unsafe extern "C" fn cw_vail_text(d: *mut Decoder) -> *const u8 {
    let text = &mut (*d).text;
    vail_current_text((*d).api, text.as_mut_ptr(), text.len() as i32);
    text.as_ptr()
}

/// # Safety
/// Use a live, exclusively held handle.
#[no_mangle]
pub unsafe extern "C" fn cw_vail_wpm(d: *mut Decoder) -> i32 {
    API_Wpm((*d).api)
}

/// # Safety
/// Use a live, exclusively held handle.
#[no_mangle]
pub unsafe extern "C" fn cw_vail_pitch(d: *mut Decoder) -> i32 {
    API_Pitch((*d).api)
}

/// # Safety
/// Pass null or a live, exclusively held handle. Discard all borrowed pointers.
#[no_mangle]
pub unsafe extern "C" fn cw_vail_free(d: *mut Decoder) {
    if !d.is_null() {
        API_Free((*d).api);
        vail_fe_free((*d).fe);
        free(d.cast());
    }
}
