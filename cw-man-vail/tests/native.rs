use cw_man_vail::*;
use std::{f64::consts::TAU, ffi::CStr};

#[test]
fn independent_streams_and_final_letter() {
    let tone = cw_vail_new();
    let silence = cw_vail_new();
    assert!(!tone.is_null() && !silence.is_null());

    let units = format!(
        "0000000{}11101010001",
        "1110101110100011101110101110000000".repeat(3)
    );
    let samples: Vec<i16> = units
        .bytes()
        .flat_map(|unit| {
            (0..480).map(move |i| match unit {
                b'1' => (12000.0 * (TAU * 600.0 * i as f64 / 8000.0).sin()) as i16,
                _ => 0,
            })
        })
        .collect();

    unsafe {
        for chunk in samples.chunks(85) {
            let input = std::slice::from_raw_parts_mut(cw_vail_input(tone), 85);
            input.fill(0);
            input[..chunk.len()].copy_from_slice(chunk);
            cw_vail_feed(tone);
            cw_vail_feed(silence);
        }
        cw_vail_finish(tone);
        cw_vail_finish(silence);
        let text = CStr::from_ptr(cw_vail_text(tone).cast()).to_str().unwrap();
        assert_eq!(text.trim(), "CQ CQ CQ DE");
        assert!((cw_vail_pitch(tone) - 600).abs() < 10);
        assert!((cw_vail_wpm(tone) - 20).abs() <= 1);
        assert!(CStr::from_ptr(cw_vail_text(silence).cast()).is_empty());
        cw_vail_free(tone);
        cw_vail_free(silence);
    }
}
