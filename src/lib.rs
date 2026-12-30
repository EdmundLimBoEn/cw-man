pub mod calls;
pub mod dsp;
pub mod keyer;
pub mod morse;
pub mod qso;
pub mod trainer;

mod ffi;

use serde_json::{json, Value};

pub fn request(r: &Value) -> Value {
    let text = |field: &str| r[field].as_str().unwrap_or_default();
    match text("op") {
        "encode" => json!(morse::encode(text("text"))),
        "decode" => json!(morse::decode(text("pattern"))),
        "valid" => json!(calls::valid(text("call"))),
        "call" => json!(calls::generate(
            r["seed"].as_u64().unwrap_or_default() as u32
        )),
        "curriculum" | "train" => trainer::request(r),
        "canAnswer" => json!(trainer::can_answer(&r["progress"])),
        "qso" => qso::request(r),
        "decodeKey" | "paddle" => keyer::request(r),
        "timeline" => dsp::request(r),
        _ => json!({"error":"Unknown practice request."}),
    }
}
