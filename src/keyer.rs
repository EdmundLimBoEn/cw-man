use crate::morse;
use serde_json::{json, Value};

const MAX_MARKS: usize = 4096;

pub fn request(r: &Value) -> Value {
    match r["op"].as_str() {
        Some("decodeKey") => decode(r).unwrap_or_else(|error| json!({ "error": error })),
        Some("paddle") => json!(paddle(r)),
        _ => json!({ "error": "Unknown keyer operation" }),
    }
}

fn paddle(r: &Value) -> &'static str {
    let last = r["last"].as_str().unwrap_or_default();
    let dit = r["dit"] == true;
    let dah = r["dah"] == true;
    if r["squeezed"] == true && r["released"] == true && !dit && !dah {
        return match (r["mode"].as_str(), last) {
            (Some("B"), ".") => "-",
            (Some("B"), "-") => ".",
            _ => "",
        };
    }
    match (dit || r["ditMemory"] == true, dah || r["dahMemory"] == true) {
        (true, true) if last == "." => "-",
        (true, _) => ".",
        (_, true) => "-",
        _ => "",
    }
}

// A short median window follows gradual changes in fist without letting a
// single long hold move the next dit/dah threshold.
struct Speed {
    nominal: f64,
    unit: f64,
    samples: [f64; 9],
    count: usize,
}

impl Speed {
    fn new(wpm: f64) -> Self {
        let unit = 1200.0 / wpm;
        Self {
            nominal: unit,
            unit,
            samples: [unit; 9],
            count: 2,
        }
    }

    fn observe(&mut self, sample: f64) {
        if !(0.6..=1.6).contains(&(sample / self.nominal)) {
            return;
        }
        self.samples[self.count % self.samples.len()] = sample;
        self.count += 1;
        let mut sorted = self.samples;
        let n = self.count.min(sorted.len());
        sorted[..n].sort_unstable_by(f64::total_cmp);
        self.unit = (sorted[(n - 1) / 2] + sorted[n / 2]) / 2.0;
    }
}

fn decode(r: &Value) -> Result<Value, &'static str> {
    let wpm = r["wpm"].as_f64().unwrap_or(20.0).clamp(5.0, 60.0);
    let tolerance = r["tolerance"].as_f64().unwrap_or(0.5).clamp(0.2, 1.2);
    let marks = r["marks"]
        .as_array()
        .ok_or("Expected an array of key marks")?;
    if marks.len() > MAX_MARKS {
        return Err("Too many key marks");
    }
    let mut speed = Speed::new(wpm);
    let mut pattern = String::new();
    let mut complete = 0;
    let mut errors = Vec::new();
    let mut durations = [0.0; 2];
    let mut counts = [0; 2];
    let (mut gap_sum, mut gap_squares) = (0.0, 0.0);
    let mut end = 0.0;
    let nominal = speed.nominal;
    let off_time =
        |duration: f64, units: f64| (duration / (units * nominal) - 1.0).abs() > tolerance + 1e-9;

    for (i, mark) in marks.iter().enumerate() {
        let Some([start, stop]) = mark.as_array().map(Vec::as_slice) else {
            return Err("Expected a pair of key timestamps");
        };
        let (Some(start), Some(stop)) = (start.as_f64(), stop.as_f64()) else {
            return Err("Expected numeric key timestamps");
        };
        if start < 0.0 || stop - start < 0.001 || start < end || stop > 1e15 {
            return Err("Key marks must be ordered and non-overlapping");
        }
        if i > 0 {
            let gap = start - end;
            let units = if gap + 1e-7 >= 5.0 * speed.unit {
                complete = pattern.len();
                pattern.push_str(" / ");
                7.0
            } else if gap + 1e-7 >= 2.0 * speed.unit {
                complete = pattern.len();
                pattern.push(' ');
                3.0
            } else {
                1.0
            };
            let normalized = gap / units;
            gap_sum += normalized;
            gap_squares += normalized * normalized;
            if off_time(gap, units) && errors.last() != Some(&(i - 1)) {
                errors.push(i - 1);
            }
        }
        let duration = stop - start;
        let dash = duration + 1e-7 >= 2.0 * speed.unit;
        let units = if dash { 3.0 } else { 1.0 };
        pattern.push(if dash { '-' } else { '.' });
        counts[dash as usize] += 1;
        durations[dash as usize] += duration;
        if off_time(duration, units) {
            errors.push(i);
        }
        speed.observe(duration / units);
        end = stop;
    }
    if r["flush"] == true || r["now"].as_f64().unwrap_or(end) - end + 1e-7 >= 2.0 * speed.unit {
        complete = pattern.len();
    }
    let text = if complete > 0 {
        morse::decode(&pattern[..complete])
    } else {
        String::new()
    };
    let ratio = if counts.contains(&0) {
        3.0
    } else {
        (durations[1] / counts[1] as f64) / (durations[0] / counts[0] as f64)
    };
    let spacing = if gap_sum > 0.0 {
        ((marks.len() - 1) as f64 * gap_squares / gap_sum.powi(2) - 1.0)
            .max(0.0)
            .sqrt()
    } else {
        0.0
    };
    Ok(json!({
        "text": text, "pattern": pattern, "wpm": 1200.0 / speed.unit,
        "ratio": ratio, "spacing": spacing, "timingOk": errors.is_empty(), "errors": errors
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn send(text: &str, unit: f64, jitter: f64) -> Value {
        let mut marks = vec![];
        let mut t = 321.0;
        let mut gap = 0.0;
        for (i, symbol) in morse::encode(text).chars().enumerate() {
            let units = match symbol {
                '/' => {
                    gap = 7.0;
                    continue;
                }
                ' ' => {
                    if gap < 7.0 {
                        gap = 3.0;
                    }
                    continue;
                }
                '.' => 1.0,
                '-' => 3.0,
                _ => unreachable!(),
            };
            let scale = 1.0 + jitter * ((i * 13 % 11) as f64 - 5.0) / 5.0;
            t += gap * unit * scale;
            marks.push([t, t + unit * units * scale]);
            t = marks.last().unwrap()[1];
            gap = 1.0;
        }
        json!(marks)
    }

    #[test]
    fn synthetic_fists_round_trip_at_different_speeds() {
        let text = "CQ DE K0EDL/P 579 <SK>";
        for wpm in [5, 11, 20, 37, 45] {
            for jitter in [0.0, 0.12] {
                let marks = send(text, 1200.0 / wpm as f64, jitter);
                let d = request(
                    &json!({"op":"decodeKey","marks":marks,"wpm":wpm,"tolerance":0.2,"flush":true}),
                );
                assert_eq!(d["text"], text);
                assert_eq!(d["pattern"], morse::encode(text));
                assert_eq!(d["timingOk"], true);
                assert!(d["spacing"].as_f64().unwrap() <= jitter + 1e-6);
                assert!((d["ratio"].as_f64().unwrap() - 3.0).abs() < 0.2);
            }
        }
    }

    #[test]
    fn preview_excludes_partial_letters_until_gap_or_flush() {
        let mut r =
            json!({"op":"decodeKey","wpm":20,"marks":[[0,60],[240,300],[360,540]],"now":659});
        let d = request(&r);
        assert_eq!(d["pattern"], ". .-");
        assert_eq!(d["text"], "E");
        r["now"] = json!(660);
        assert_eq!(request(&r)["text"], "EA");
        r["now"] = json!(540);
        r["flush"] = json!(true);
        assert_eq!(request(&r)["text"], "EA");
    }

    #[test]
    fn speed_adapts_but_grading_stays_at_target() {
        let mut r = json!({"op":"decodeKey","marks":send("PARIS PARIS",75.0,0.0),
            "wpm":20,"tolerance":0.2,"flush":true});
        let d = request(&r);
        assert_eq!(d["wpm"], 16.0);
        assert_eq!(d["text"], "PARIS PARIS");
        assert_eq!(d["timingOk"], false);
        r["tolerance"] = json!(0.25);
        assert_eq!(request(&r)["timingOk"], true);
        r["marks"]
            .as_array_mut()
            .unwrap()
            .push(json!([10000, 20000]));
        assert_eq!(request(&r)["wpm"], 16.0);
    }

    #[test]
    fn errors_are_unique_mark_indices_and_spacing_is_normalized() {
        let mut r = json!({"op":"decodeKey","wpm":20,"marks":[[0,90],[180,330],[510,570]],"tolerance":0.2,"flush":true});
        let d = request(&r);
        assert_eq!(d["text"], "AE");
        assert_eq!(d["errors"], json!([0]));
        assert_eq!(d["ratio"], 2.0);
        assert!((d["spacing"].as_f64().unwrap() - 0.2).abs() < 1e-6);
        r["marks"][0][1] = json!(60);
        assert_eq!(request(&r)["errors"], json!([0]));
        r["tolerance"] = json!(1.2);
        assert_eq!(request(&r)["errors"], json!([]));
    }

    #[test]
    fn empty_and_invalid_marks() {
        let d = request(&json!({"op":"decodeKey","marks":[],"flush":true}));
        assert_eq!(d["text"], "");
        assert_eq!(d["spacing"], 0.0);
        assert_eq!(d["wpm"], 20.0);
        for invalid in [
            json!(null),
            json!([[1]]),
            json!([[-1, 1]]),
            json!([[1, 1]]),
            json!([[0, "bad"]]),
            json!([[1, 10], [9, 20]]),
            json!(vec![[0, 1]; MAX_MARKS + 1]),
        ] {
            assert!(request(&json!({"op":"decodeKey","marks":invalid}))["error"].is_string());
        }
    }

    #[test]
    fn paddles_alternate_remember_and_release() {
        for (last, opposite) in [(".", "-"), ("-", ".")] {
            for mode in ["A", "B"] {
                let mut r = json!({"op":"paddle","mode":mode,"dit":true,"dah":true,"last":last,"squeezed":true});
                assert_eq!(request(&r), opposite);
                r["dit"] = json!(false);
                r["dah"] = json!(false);
                r["released"] = json!(true);
                r["ditMemory"] = json!(last == "-");
                r["dahMemory"] = json!(last == ".");
                assert_eq!(request(&r), if mode == "B" { opposite } else { "" });
                r["squeezed"] = json!(false);
                assert_eq!(request(&r), opposite);
            }
        }
        assert_eq!(request(&json!({"op":"paddle","dit":true,"dah":true})), ".");
        assert_eq!(request(&json!({"op":"paddle","last":"-","dah":true})), "-");
        assert_eq!(request(&json!({"op":"paddle","last":"."})), "");
    }
}
