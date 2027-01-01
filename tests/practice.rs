use cw_man_core::request;
use serde_json::{json, Value};
use std::collections::HashSet;

fn ask(input: Value) -> Value {
    let result = request(&input);
    assert!(result.get("error").is_none(), "{input} -> {result}");
    result
}

fn timeline(text: &str, wpm: u32, effective: u32, spacing: u32) -> Vec<[f64; 2]> {
    let marks = ask(json!({
        "op": "timeline", "text": text, "wpm": wpm, "effective": effective,
        "spacing": spacing, "seed": 0, "air": false, "pitch": 600, "rate": 24000,
        "filter": 500, "difficulty": 1, "band": 20
    }));
    serde_json::from_value(marks).unwrap()
}

fn decode_marks(marks: &[[f64; 2]], wpm: u32) -> Value {
    ask(json!({
        "op": "decodeKey", "marks": marks, "wpm": wpm, "tolerance": 0.35,
        "now": marks.last().unwrap()[1] + 1000.0, "flush": true
    }))
}

#[test]
fn timing_uses_itu_units_and_farnsworth_stretches_only_spacing() {
    let marks = timeline("ET E", 20, 20, 0);
    assert_eq!(marks.len(), 3);
    let origin = marks[0][0];
    for ([start, end], [down, up]) in marks.iter().zip([[0., 60.], [240., 420.], [840., 900.]]) {
        assert!((start - origin - down).abs() < 0.01);
        assert!((end - origin - up).abs() < 0.01);
    }

    // PARIS plus its trailing word gap defines one standard word (14 marks).
    for effective in [20, 15, 10] {
        let paris = timeline("PARIS PARIS", 20, effective, 0);
        assert_eq!(paris.len(), 28);
        let word_ms = paris[14][0] - paris[0][0];
        assert!((word_ms - 60000.0 / f64::from(effective)).abs() < 0.1);
        assert!((paris[0][1] - paris[0][0] - 60.0).abs() < 0.01);
        assert!((paris[1][0] - paris[0][1] - 60.0).abs() < 0.01);
        assert!((paris[1][1] - paris[1][0] - 180.0).abs() < 0.01);
    }
    let extra = timeline("ET E", 20, 20, 2);
    assert_eq!(extra[..2], marks[..2]);
    assert!((extra[2][0] - marks[2][0] - 120.0).abs() < 0.01);
}

#[test]
fn decoder_recovers_text_and_speed_from_a_synthetic_fist() {
    let text = "CQ CQ DE K0EDL 599 TU";
    let pattern = ask(json!({"op": "encode", "text": text}));
    for (wpm, initial_estimate) in [(12, 11), (20, 18), (32, 29)] {
        let mut marks = timeline(text, wpm, wpm, 0);
        for (i, mark) in marks.iter_mut().enumerate() {
            let [start, end] = *mark;
            let scale = [0.94, 1.03, 0.98, 1.06, 1.0][i % 5];
            *mark = [start + 421.5, start + 421.5 + (end - start) * scale];
        }
        let decoded = decode_marks(&marks, initial_estimate);
        assert_eq!(decoded["text"], text, "{decoded}");
        assert_eq!(decoded["pattern"], pattern);
        assert_eq!(decoded["timingOk"], true, "{decoded}");
        assert_eq!(decoded["errors"], json!([]));
        assert!((decoded["wpm"].as_f64().unwrap() / f64::from(wpm) - 1.).abs() < 0.07);
        assert!((decoded["ratio"].as_f64().unwrap() - 3.).abs() < 0.4);
    }
}

#[test]
fn generated_calls_are_reproducible_valid_and_sendable() {
    let mut calls = HashSet::new();
    for seed in (0..64).chain([u32::MAX]) {
        let input = json!({"op": "call", "seed": seed});
        let call = ask(input.clone());
        assert_eq!(ask(input), call);
        assert_eq!(ask(json!({"op": "valid", "call": call})), true, "{call}");
        let text = call.as_str().unwrap();
        let decoded = decode_marks(&timeline(text, 20, 20, 0), 20);
        assert_eq!(decoded["text"], call, "seed {seed}");
        calls.insert(call);
    }
    assert!(calls.len() > 1);
    for invalid in ["", "CQ", "1234", "K0EDL?", "K0EDL DE VK3ALT"] {
        assert_eq!(ask(json!({"op": "valid", "call": invalid})), false);
    }
}

fn drill(koch: bool, direction: &str, level: usize) -> Value {
    json!({
        "op": "train", "koch": koch, "level": level, "direction": direction,
        "progress": {}, "wpm": 20, "seed": 17, "now": 1_800_000_000_000_u64,
        "elapsed": 800, "hints": 0, "replays": 0
    })
}

#[test]
fn grading_tracks_the_answered_item_across_sessions_and_obeys_send_timing() {
    for (koch, direction) in [(false, "receive"), (true, "send")] {
        let levels = ask(json!({"op": "curriculum", "koch": koch}));
        let mut input = drill(koch, direction, 0);
        let first = ask(input.clone());
        let target = first["target"].as_str().unwrap();
        assert!(levels[0]["items"]
            .as_array()
            .unwrap()
            .contains(&first["target"]));
        assert_eq!(first["correct"], Value::Null);
        assert_eq!(
            first["pattern"],
            ask(json!({"op": "encode", "text": target}))
        );
        input["session"] = first["session"].clone();
        input["progress"] = first["progress"].clone();
        input["answer"] = first["target"].clone();
        if direction == "send" {
            let mut marks = timeline(target, 20, 20, 0);
            let last = marks.last_mut().unwrap();
            last[1] += 0.5 * (last[1] - last[0]);
            let decoded = decode_marks(&marks, 20);
            assert_eq!(decoded["text"], target);
            assert_eq!(decoded["timingOk"], false);
            input["timingOk"] = decoded["timingOk"].clone();
            let mistimed = ask(input.clone());
            assert_eq!(mistimed["correct"], false);
            assert_eq!(mistimed["hits"], 0);
            input["timingOk"] = json!(true);
        }
        let graded = ask(input);
        assert_eq!(graded["correct"], true);
        assert_eq!(graded["attempts"], 1);
        assert_eq!(graded["hits"], 1);
        let credit = graded["rings"][target].as_f64().unwrap();
        assert!(credit > first["rings"][target].as_f64().unwrap() && credit <= 1.);

        let mut restart = drill(koch, direction, 0);
        restart["progress"] = graded["progress"].clone();
        let resumed = ask(restart);
        assert_eq!(resumed["attempts"], 1);
        assert_eq!(resumed["hits"], 1);
    }
}

#[test]
fn challenge_fails_on_third_miss_and_can_be_retried() {
    let levels = ask(json!({"op": "curriculum", "koch": false}));
    let index = levels
        .as_array()
        .unwrap()
        .iter()
        .position(|l| l["challenge"] == true)
        .unwrap();
    let mut input = drill(false, "receive", index);
    let mut turn = ask(input.clone());
    for misses in 1..=3 {
        input["session"] = turn["session"].clone();
        input["progress"] = turn["progress"].clone();
        input["answer"] = json!("WRONG");
        turn = ask(input.clone());
        assert_eq!(turn["correct"], false);
        assert_eq!(turn["mistakes"], misses);
        assert_eq!(turn["failed"], misses == 3);
        assert_eq!(turn["complete"], false);
    }
    let mut retry = drill(false, "receive", index);
    retry["progress"] = turn["progress"].clone();
    let fresh = ask(retry);
    assert_eq!(fresh["mistakes"], 0);
    assert_eq!(fresh["failed"], false);
    assert_eq!(fresh["attempts"], 3);
}

fn pota(previous: &Value, action: &str, text: &str) -> Value {
    let mut input = json!({
        "op": "qso", "preset": "pota", "call": "K0EDL", "name": "EDMUND",
        "seed": 0, "air": false, "wpm": 20, "action": action, "text": text
    });
    if let Some(state) = previous.get("state") {
        input["state"] = state.clone();
    }
    ask(input)
}

const RX: &str = "K0EDL DE VK3ALT/P UR 579 579 IN AU-0123 NAME PETE BK";
const TX: &str = "R TU UR 559 559 NAME EDMUND BK";

#[test]
fn copy_check_aligns_missing_extra_and_substituted_characters() {
    let start = pota(&Value::Null, "start", "");
    assert_eq!(start["phase"], "receive");
    assert_eq!(start["rx"], RX);
    for (typed, yours, sent) in [
        ("PTE", "P·TE", "PETE"),
        ("PEXTE", "PEXTE", "PE·TE"),
        ("PATE", "PATE", "PETE"),
    ] {
        let graded = pota(&start, "check", &RX.replace("PETE", typed));
        assert_eq!(graded["phase"], "checked");
        assert_eq!(graded["yours"], RX.replace("PETE", yours));
        assert_eq!(graded["sent"], RX.replace("PETE", sent));
        let score = graded["accuracy"].as_f64().unwrap();
        assert!(score > 90. && score < 100., "{graded}");
    }
}

#[test]
fn contact_grades_copy_then_validates_decoded_reply() {
    let start = pota(&Value::Null, "start", "");
    let checked = pota(&start, "check", RX);
    assert_eq!(checked["accuracy"].as_f64(), Some(100.));
    assert_eq!(checked["phase"], "checked");
    let prompt = pota(&checked, "send", "");
    assert_eq!(prompt["phase"], "send");
    assert_eq!(prompt["tx"], TX);
    let wrong = pota(&prompt, "send", "DE K1ABC");
    assert_eq!(wrong["accepted"], false);
    assert_eq!(wrong["phase"], "send");
    let decoded = decode_marks(&timeline(TX, 20, 20, 0), 20);
    assert_eq!(decoded["text"], TX);
    let reply = pota(&wrong, "send", decoded["text"].as_str().unwrap());
    assert_eq!(reply["accepted"], true, "{reply}");
    assert!(reply["phase"] == "receive" || reply["phase"] == "done");
    assert_eq!(reply["partner"], start["partner"]);
}

#[test]
fn passing_the_call_drill_unlocks_a_checked_cq_and_answer() {
    let levels = ask(json!({"op":"curriculum","koch":false}));
    let index = levels
        .as_array()
        .unwrap()
        .iter()
        .position(|l| l["kind"] == "callsigns")
        .unwrap();
    let mut input = drill(false, "receive", index);
    let mut turn = ask(input.clone());
    assert_eq!(
        ask(json!({"op":"canAnswer","progress":turn["progress"]})),
        false
    );
    for _ in 0..24 {
        input["answer"] = turn["target"].clone();
        input["session"] = turn["session"].clone();
        input["progress"] = turn["progress"].clone();
        turn = ask(input.clone());
        if turn["complete"] == true {
            break;
        }
    }
    assert_eq!(
        ask(json!({"op":"canAnswer","progress":turn["progress"]})),
        true
    );
    let mut q = json!({"op":"qso","action":"start","call":"K0EDL","name":"EDMUND","seed":0,"preset":"answer","wpm":20,"text":""});
    let cq = ask(q.clone());
    assert_eq!(cq["rx"], "CQ CQ DE N7JMQ N7JMQ K");
    q["state"] = cq["state"].clone();
    q["action"] = json!("check");
    q["text"] = cq["rx"].clone();
    let copy = ask(q.clone());
    assert_eq!(copy["accuracy"], 100);
    q["state"] = copy["state"].clone();
    q["action"] = json!("send");
    q["text"] = json!("");
    let prompt = ask(q.clone());
    assert_eq!(prompt["tx"], "N7JMQ DE K0EDL K");
    q["state"] = prompt["state"].clone();
    q["text"] = json!("N7JMQ DE K0EDL K");
    assert_eq!(ask(q)["phase"], "done");
}
