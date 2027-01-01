use cw_man_core::{dsp, request};
use serde_json::{json, Value};
use std::ffi::{c_char, CStr, CString};

// Exercise the symbols a native client links against, without exposing the Rust FFI module.
unsafe extern "C" {
    fn cw_request(input: *const c_char) -> *mut c_char;
    fn cw_free(response: *mut c_char);
    fn cw_audio(input: *const c_char) -> *const f32;
    fn cw_audio_len() -> u32;
}

#[test]
fn c_responses_are_independently_owned_even_after_a_parse_error() {
    let input = json!({"op": "encode", "text": "73 <SK>"});
    let encoded = CString::new(input.to_string()).unwrap();
    // Both inputs are NUL-terminated. Keep both results live and release each exactly once.
    unsafe {
        let first = cw_request(encoded.as_ptr());
        let second = cw_request(c"{".as_ptr());
        assert!(!first.is_null() && !second.is_null());
        assert_ne!(first, second);
        let error: Value = serde_json::from_slice(CStr::from_ptr(second).to_bytes()).unwrap();
        cw_free(second);
        assert!(error["error"].is_string());
        let result: Value = serde_json::from_slice(CStr::from_ptr(first).to_bytes()).unwrap();
        cw_free(first);
        assert_eq!(result, request(&input));
        assert_eq!(result, "--... ...-- / ...-.-");
    }
}

#[test]
fn c_audio_returns_the_same_samples_as_the_rust_renderer() {
    for (text, air) in [("CQ DE 9V1AB", true), ("E", false)] {
        let audio = json!({
            "op": "audio", "text": text, "wpm": 20, "effective": 15, "rate": 24000,
            "pitch": 600, "spacing": 0, "seed": 3, "air": air, "difficulty": 2,
            "band": 20, "filter": 500
        });
        let expected = dsp::render(&audio);
        assert!(expected.iter().any(|sample| sample.abs() > 0.01));
        let encoded = CString::new(audio.to_string()).unwrap();
        // Borrow the PCM only until the next cw_audio call on this thread.
        unsafe {
            let samples = cw_audio(encoded.as_ptr());
            assert!(!samples.is_null());
            assert_eq!(cw_audio_len() as usize, expected.len());
            assert_eq!(
                std::slice::from_raw_parts(samples, expected.len()),
                expected
            );
        }
    }
}
