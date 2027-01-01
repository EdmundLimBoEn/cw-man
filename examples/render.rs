use cw_man_core::dsp;
use serde_json::json;
use std::env;
use std::fs::{self, File};
use std::io::{self, BufWriter, Write};
use std::path::Path;

const RATE: u32 = 24000;

fn write_wav(path: &Path, pcm: &[f32]) -> io::Result<()> {
    let bytes = pcm.len() as u32 * 2;
    let mut out = BufWriter::new(File::create(path)?);
    out.write_all(b"RIFF")?;
    out.write_all(&(36 + bytes).to_le_bytes())?;
    out.write_all(b"WAVEfmt ")?;
    out.write_all(&16_u32.to_le_bytes())?;
    out.write_all(&1_u16.to_le_bytes())?; // PCM
    out.write_all(&1_u16.to_le_bytes())?; // Mono
    out.write_all(&RATE.to_le_bytes())?;
    out.write_all(&(RATE * 2).to_le_bytes())?;
    out.write_all(&2_u16.to_le_bytes())?;
    out.write_all(&16_u16.to_le_bytes())?;
    out.write_all(b"data")?;
    out.write_all(&bytes.to_le_bytes())?;
    for &sample in pcm {
        out.write_all(&((sample * 32767.).round() as i16).to_le_bytes())?;
    }
    out.flush()
}

fn main() -> io::Result<()> {
    let dir = env::args_os().nth(1).ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            "usage: cargo run --example render -- OUTPUT_DIR",
        )
    })?;
    fs::create_dir_all(&dir)?;
    for (name, air) in [("clean.wav", false), ("on-air.wav", true)] {
        let pcm = dsp::render(&json!({
            "op": "audio", "text": "CQ CQ DE 9V1CW 9V1CW K", "air": air, "seed": 42,
            "rate": RATE, "wpm": 20, "effective": 15, "pitch": 600, "filter": 500,
            "band": 20, "difficulty": 2
        }));
        let path = Path::new(&dir).join(name);
        write_wav(&path, &pcm)?;
        println!(
            "{} ({:.3} s)",
            path.display(),
            pcm.len() as f64 / RATE as f64
        );
    }
    Ok(())
}
