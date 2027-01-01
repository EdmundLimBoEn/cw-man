use crate::calls;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

#[derive(Clone, Copy, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "lowercase")]
enum Preset {
    Answer,
    Ragchew,
    Pota,
    Sota,
    Contest,
    Skcc,
    Sg20,
}

#[derive(Clone, Copy, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "lowercase")]
enum Phase {
    Receive,
    Checked,
    Send,
    Done,
}

#[derive(Clone, Copy, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
enum Repeat {
    Full,
    Double,
    Call,
    Report,
    Name,
}

// Rebuild the exchange from the original settings. Never grade against a prompt
// supplied by the client, or change stations when the settings panel changes.
#[derive(Deserialize, Serialize)]
struct State {
    preset: Preset,
    seed: u32,
    call: String,
    name: String,
    wpm: f64,
    turn: usize,
    phase: Phase,
    repeat: Repeat,
}

struct Contact {
    partner: String,
    turns: Vec<(String, String)>,
    closing: String,
}

fn same_station(partner: &str, operator: &str) -> bool {
    let base = partner.split('/').next().unwrap_or_default();
    operator.split('/').any(|part| part == base)
}

impl State {
    fn start(r: &Value) -> Result<Self, &'static str> {
        let preset =
            serde_json::from_value(r["preset"].clone()).map_err(|_| "Choose a QSO preset.")?;
        let seed = r["seed"]
            .as_u64()
            .and_then(|n| u32::try_from(n).ok())
            .ok_or("Invalid QSO seed.")?;
        let max = if preset == Preset::Skcc { 12.0 } else { 45.0 };
        Ok(Self {
            preset,
            seed,
            call: normalized(&r["call"])?,
            name: normalized(&r["name"])?
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" "),
            wpm: r["wpm"].as_f64().unwrap_or(20.0).clamp(5.0, max),
            turn: 0,
            phase: Phase::Receive,
            repeat: Repeat::Full,
        })
    }

    fn validate(&self) -> Result<(), &'static str> {
        if self.call.len() > 20 || !self.call.is_ascii() || !calls::valid(&self.call) {
            return Err("Enter a valid call sign.");
        }
        if self.name.trim().is_empty()
            || self.name.len() > 24
            || !self
                .name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b' ' | b'-'))
        {
            return Err("Enter a name of up to 24 letters, digits, spaces or hyphens.");
        }
        if !(5.0..=45.0).contains(&self.wpm) {
            return Err("Invalid QSO speed.");
        }
        Ok(())
    }

    fn contact(&self) -> Contact {
        use Preset::*;
        let me = &self.call;
        let name = &self.name;
        let s = self.seed;
        let style = s % 3;
        let (rst, reply) = [
            ("579", "559"),
            ("599", "579"),
            ("559", "569"),
            ("569", "589"),
        ][s as usize % 4];
        let (partner, op, place) = self.station();
        let p = &partner;
        let mut turns = Vec::new();
        let mut exchange = |rx: String, tx: String| turns.push((rx, tx));
        let closing = match self.preset {
            Answer => {
                exchange(format!("CQ CQ DE {p} {p} K"), format!("{p} DE {me} K"));
                format!("{me} DE {p} R TU 73 <SK>")
            }
            Pota => {
                if style != 0 {
                    exchange(format!("CQ POTA CQ POTA DE {p} {p} K"), me.clone());
                }
                match style {
                    0 => exchange(
                        format!("{me} DE {p} UR {rst} {rst} IN {place} NAME {op} BK"),
                        format!("R TU UR {reply} {reply} NAME {name} BK"),
                    ),
                    1 => exchange(
                        format!("{me} TNX FER CALL UR {rst} REF {place} BK"),
                        format!("TU UR {reply} {reply} 73 BK"),
                    ),
                    _ => exchange(
                        format!("{me} UR {rst} {rst} POTA {place} OP {op} K"),
                        format!("R {op} UR {reply} TU FER PARK 73 K"),
                    ),
                }
                match style {
                    0 => "TU 73 E E".into(),
                    1 => format!("TU 73 QRZ POTA DE {p} K"),
                    _ => format!("73 GL DE {p} K"),
                }
            }
            Sota => {
                let cq = match style {
                    0 => format!("CQ SOTA DE {p} {p} K"),
                    1 => format!("CQ CQ SOTA DE {p} SOTA {place} K"),
                    _ => format!("CQ SOTA CQ SOTA DE {p} QRP K"),
                };
                exchange(cq, me.clone());
                match style {
                    0 => exchange(
                        format!("{me} DE {p} UR {rst} SOTA {place} BK"),
                        format!("R UR {reply} {reply} TU 73 BK"),
                    ),
                    1 => exchange(
                        format!("{me} GM UR {rst} {rst} FM {place} OP {op} K"),
                        format!("R GM {op} UR {reply} 73 K"),
                    ),
                    _ => exchange(
                        format!("{me} {rst} {rst} REF {place} {place} BK"),
                        format!("TU {reply} {reply} GL 73 BK"),
                    ),
                }
                format!("TU 73 DE {p} QRZ SOTA K")
            }
            Contest => {
                let cq = match style {
                    0 => format!("CQ TEST DE {p} {p} K"),
                    1 => format!("TEST {p} {p} TEST"),
                    _ => format!("CQ CQ TEST {p} K"),
                };
                exchange(cq, me.clone());
                let serial = |n: u32| format!("{n:03}").replace('0', "T");
                let sent = serial(1 + s % 999);
                let own = serial(1 + (s / 7) % 99);
                exchange(format!("{me} 5NN {sent}"), format!("R 5NN {own}"));
                format!("TU {p} TEST")
            }
            Skcc => {
                exchange(format!("CQ SKCC DE {p} {p} K"), format!("{p} DE {me} K"));
                let number = 10000 + s % 18000;
                let info = match style {
                    0 => format!("NAME {op} {op} QTH {place}"),
                    1 => format!("QTH {place} {place} OP {op}"),
                    _ => format!("OP {op} QTH {place} SKCC {number}"),
                };
                exchange(
                    format!("{me} DE {p} UR {rst} {rst} {info} K"),
                    format!("R {op} UR {reply} {reply} NAME {name} K"),
                );
                let key = ["STRAIGHT KEY", "BUG", "COOTIE"][style as usize];
                let extra = if style == 2 {
                    String::new()
                } else {
                    format!("SKCC {number} {number} ")
                };
                exchange(
                    format!("R {name} {extra}USING {key} BK"),
                    format!("TNX {op} SKCC NONE 73 DE {me} K"),
                );
                format!("73 {name} DE {p} <SK>")
            }
            Ragchew | Sg20 => {
                let sg = self.preset == Sg20;
                let cq = match (sg, style) {
                    (true, 0) => format!("CQ CQ 20M DE {p} {p} K"),
                    (true, 1) => format!("CQ DX CQ DX DE {p} {p} K"),
                    (true, _) => format!("CQ 20M CQ 20M DE {p} K"),
                    (false, 0) => format!("CQ CQ CQ DE {p} {p} K"),
                    (false, 1) => format!("CQ CQ DE {p} {p} {p} K"),
                    (false, _) => format!("CQ DE {p} CQ DE {p} K"),
                };
                exchange(cq, format!("{p} DE {me} {me} K"));
                let intro = match style {
                    0 => format!("GM UR RST {rst} {rst} NAME {op} QTH {place}"),
                    1 => format!("TNX FER CALL UR {rst} QTH {place} OP {op}"),
                    _ => format!("GE UR {rst} {rst} NAME {op} {op} IN {place}"),
                };
                exchange(
                    format!("{me} DE {p} {intro} K"),
                    format!("R {op} UR {reply} {reply} NAME {name} BK"),
                );
                let (chat, answer) = match (sg, style) {
                    (true, 0) => ("20M OPEN TO JA SIGS FB", "FB ON 20M"),
                    (true, 1) => ("QSB ON 20M RIG 50W VERT", "R QSB HR TOO"),
                    (true, _) => ("20M QUIET ANT YAGI PWR 100W", "FB SIG ON 20M"),
                    (false, 0) => ("RIG 50W ANT DIPOLE HW", "R RIG 5W ANT WIRE"),
                    (false, 1) => ("WX SUNNY TEMP 21C HW", "WX CLOUDY HR"),
                    (false, _) => ("PWR 5W ANT LOOP HW", "FB QRP RIG 50W"),
                };
                exchange(format!("R {name} {chat} BK"), format!("{answer} BK"));
                exchange(
                    format!("TNX FER QSO {name} 73 {me} DE {p} K"),
                    format!("73 {op} {p} DE {me} K"),
                );
                if style == 1 {
                    "TU 73 E E".into()
                } else {
                    format!("73 DE {p} <SK>")
                }
            }
        };
        Contact {
            partner,
            turns,
            closing,
        }
    }

    fn station(&self) -> (String, &'static str, &'static str) {
        use Preset::*;
        // Keep portable prefixes and references together. These are practice
        // identities and locations, independent of any live operator directory.
        let stations = match self.preset {
            Pota => [
                ("VK3ALT/P", "PETE", "AU-0123"),
                ("W4BQN/P", "JO", "US-2841"),
                ("G4NVT/P", "ANN", "GB-1084"),
                ("JA2VFL/P", "KEI", "JP-0147"),
                ("VE3JDM/P", "DAN", "CA-0325"),
            ],
            Sota => [
                ("W7JVR/P", "SAM", "W7W/LC-021"),
                ("G3QVL/P", "PAT", "G/LD-003"),
                ("DL2KVT/P", "JAN", "DL/AL-041"),
                ("JA1FQR/P", "AKI", "JA/KN-006"),
                ("VK2TMW/P", "MAX", "VK2/CT-032"),
            ],
            Sg20 => [
                ("9V1QJ", "LIN", "SINGAPORE"),
                ("JA3BTQ", "KEN", "OSAKA"),
                ("VK6LPD", "KIM", "PERTH"),
                ("9V1MV", "MEI", "SINGAPORE"),
                ("ZL1JMV", "BEN", "AUCKLAND"),
            ],
            Skcc => [
                ("K2JRW", "AL", "NY"),
                ("VE7BML", "SUE", "BC"),
                ("G4PMJ", "IAN", "UK"),
                ("N5QTR", "LEE", "TX"),
                ("W8JMH", "JIM", "OH"),
            ],
            Ragchew | Contest | Answer => [
                ("N7JMQ", "BOB", "BOISE"),
                ("DL3JMK", "EVA", "BERLIN"),
                ("G4KMT", "TOM", "YORK"),
                ("JA1VNT", "YUI", "TOKYO"),
                ("VE3TML", "KAY", "OTTAWA"),
            ],
        };
        if self.preset == Contest {
            let call = calls::generate(self.seed);
            if !same_station(&call, &self.call) {
                return (call, "", "");
            }
        }
        let index = self.seed as usize % stations.len();
        let (call, name, place) = stations[index];
        // Vary suffixes while retaining the location and portable designator.
        let mut variant = self.seed as usize / stations.len();
        let mut partner = call.as_bytes().to_vec();
        let end = call.find('/').unwrap_or(call.len());
        for ch in partner[..end]
            .iter_mut()
            .rev()
            .take_while(|ch| ch.is_ascii_uppercase())
        {
            *ch = b'A' + (*ch - b'A' + (variant % 26) as u8) % 26;
            variant /= 26;
        }
        let partner = String::from_utf8(partner).expect("ASCII call sign");
        if same_station(&partner, &self.call) || !calls::valid(&partner) {
            let (other, op, qth) = stations[(index + 1) % stations.len()];
            return (other.into(), op, qth);
        }
        (partner, name, place)
    }
}

fn normalized(value: &Value) -> Result<String, &'static str> {
    let text = value.as_str().unwrap_or_default();
    if text.len() > 512 {
        return Err("Use at most 512 bytes of Morse text.");
    }
    // Reserve the middle dot for alignment gaps. Unknown input must still
    // count as an error, even if the decoder could not identify the symbol.
    Ok(text
        .trim()
        .chars()
        .map(|c| {
            if c.is_ascii_graphic() || c == ' ' {
                c.to_ascii_uppercase()
            } else {
                '#'
            }
        })
        .collect())
}

impl Repeat {
    fn command(text: &str) -> Option<Self> {
        match text {
            "AGN" | "AGN?" | "?" | "RPT" => Some(Self::Full),
            "QSZ" => Some(Self::Double),
            "CALL?" | "RPT CALL" | "CALL AGN" => Some(Self::Call),
            "RST?" | "RPT RST" | "RST AGN" => Some(Self::Report),
            "NAME?" | "RPT NAME" | "NAME AGN" => Some(Self::Name),
            _ => None,
        }
    }

    fn render(self, original: &str, partner: &str) -> String {
        match self {
            Self::Full => original.to_owned(),
            Self::Double => original
                .split_whitespace()
                .flat_map(|word| [word, word])
                .collect::<Vec<_>>()
                .join(" "),
            Self::Call => format!("DE {partner} {partner} K"),
            Self::Report => match original.split_whitespace().find(|word| is_report(word)) {
                Some("5NN") => "5NN 5NN BK".into(),
                Some(rst) => format!("UR {rst} {rst} BK"),
                None => original.to_owned(),
            },
            Self::Name => {
                let mut words = original.split_whitespace();
                match words
                    .find(|w| matches!(*w, "NAME" | "OP"))
                    .and_then(|_| words.next())
                {
                    Some(op) => format!("NAME {op} {op} BK"),
                    None => original.to_owned(),
                }
            }
        }
    }
}

fn is_report(word: &str) -> bool {
    matches!(word.as_bytes(), b"5NN" | [b'5', b'1'..=b'9', b'9'])
}

#[derive(Default)]
struct Grade {
    accuracy: u32,
    yours: String,
    sent: String,
}

fn grade(copy: &str, target: &str) -> Grade {
    // Both strings are bounded ASCII. Retain the edit matrix so a missed
    // character doesn't mark every following character as incorrect.
    let (a, b) = (copy.as_bytes(), target.as_bytes());
    let cols = b.len() + 1;
    let mut cost = vec![0; (a.len() + 1) * cols];
    for i in 0..=a.len() {
        cost[i * cols] = i;
    }
    for (j, cell) in cost[..cols].iter_mut().enumerate() {
        *cell = j;
    }
    for (i, x) in a.iter().enumerate() {
        for (j, y) in b.iter().enumerate() {
            let k = i * cols + j;
            cost[k + cols + 1] =
                (cost[k] + usize::from(x != y)).min(1 + cost[k + 1].min(cost[k + cols]));
        }
    }

    let (mut i, mut j) = (a.len(), b.len());
    let len = i.max(j).max(1);
    let edits = cost[i * cols + j];
    let mut yours = Vec::new();
    let mut sent = Vec::new();
    while i > 0 || j > 0 {
        let k = i * cols + j;
        if i > 0 && j > 0 && cost[k] == cost[k - cols - 1] + usize::from(a[i - 1] != b[j - 1]) {
            i -= 1;
            j -= 1;
            yours.push(a[i] as char);
            sent.push(b[j] as char);
        } else if i > 0 && cost[k] == cost[k - cols] + 1 {
            i -= 1;
            yours.push(a[i] as char);
            sent.push('·');
        } else {
            j -= 1;
            yours.push('·');
            sent.push(b[j] as char);
        }
    }
    Grade {
        accuracy: ((100 * (len - edits) + len / 2) / len) as u32,
        yours: yours.into_iter().rev().collect(),
        sent: sent.into_iter().rev().collect(),
    }
}

impl Grade {
    fn feedback(&self, state: &State, partner: &str, target: &str) -> String {
        let mut fields = Vec::new();
        let words: Vec<_> = target.split(' ').collect();
        let mut index = 0;
        for (mine, sent) in self.yours.chars().zip(self.sent.chars()) {
            if mine != sent {
                let word = words[index];
                let prior = index.checked_sub(1).map(|i| words[i]);
                let label = match word {
                    _ if sent == ' ' || mine == ' ' => "spacing",
                    _ if word == state.call => "your call sign",
                    _ if word == partner => "call sign",
                    _ if prior == Some("NAME") || prior == Some("OP") => "name",
                    _ if word.contains('-') && word.contains('/') => "summit reference",
                    _ if state.preset == Preset::Pota && word.contains('-') => "park reference",
                    _ if prior == Some("5NN") && word != "5NN" => "serial number",
                    _ if is_report(word) => {
                        if prior == Some(word) {
                            "second report"
                        } else if words.get(index + 1) == Some(&word) {
                            "first report"
                        } else {
                            "report"
                        }
                    }
                    _ => word,
                };
                if !fields.contains(&label) {
                    fields.push(label);
                }
            }
            if sent == ' ' {
                index += 1;
            }
        }
        if fields.is_empty() {
            "All fields match".into()
        } else {
            format!("Review {}", fields.join(", "))
        }
    }
}

pub fn request(r: &Value) -> Value {
    respond(r).unwrap_or_else(|message| json!({"error": message}))
}

fn respond(r: &Value) -> Result<Value, &'static str> {
    use Phase::*;
    let action = r["action"].as_str().unwrap_or_default();
    let mut state = if action == "start" {
        State::start(r)?
    } else {
        State::deserialize(&r["state"]).map_err(|_| "Start a new contact.")?
    };
    state.validate()?;
    let contact = state.contact();
    let partner = &contact.partner;
    let mut result = Grade::default();
    let mut feedback = String::new();
    let mut accepted = false;
    if state.phase == Done {
        if state.turn != contact.turns.len() {
            return Err("Start a new contact.");
        }
        feedback = "Contact complete".into();
    } else {
        let (rx, tx) = contact
            .turns
            .get(state.turn)
            .ok_or("Start a new contact.")?;
        let text = normalized(&r["text"])?;
        let command = match action {
            "repeat" => "AGN",
            "slower" => "QRS",
            "double" => "QSZ",
            "call" => "RPT CALL",
            "send" if state.phase == Send => {
                let command = text.strip_prefix("PSE ").unwrap_or(&text);
                command
                    .strip_suffix(" K")
                    .or_else(|| command.strip_suffix(" BK"))
                    .unwrap_or(command)
            }
            _ => "",
        };
        if command == "QRS" {
            state.wpm = (state.wpm - 2.0).max(5.0);
            state.phase = Receive;
        } else if let Some(repeat) = Repeat::command(command) {
            state.repeat = repeat;
            state.phase = Receive;
        } else {
            match (action, state.phase) {
                ("start", _) => (),
                ("check", Receive) if text.is_empty() => feedback = "Type your copy first.".into(),
                ("check", Receive) => {
                    let target = state.repeat.render(rx, partner);
                    result = grade(&text, &target);
                    accepted = text == target;
                    feedback = result.feedback(&state, partner, &target);
                    state.phase = Checked;
                }
                ("send", Checked) if text.is_empty() => state.phase = Send,
                ("send", Send) if text == *tx => {
                    accepted = true;
                    result.accuracy = 100;
                    state.turn += 1;
                    state.repeat = Repeat::Full;
                    if state.turn == contact.turns.len() {
                        state.phase = Done;
                        feedback = "Contact complete".into();
                    } else {
                        state.phase = Receive;
                    }
                }
                ("send", Send) => {
                    result = grade(&text, tx);
                    let missed_call = [state.call.as_str(), partner.as_str()].iter().any(|&call| {
                        tx.split_whitespace().filter(|&w| w == call).count()
                            > text.split_whitespace().filter(|&w| w == call).count()
                    });
                    let prompt = if missed_call { "CALL?" } else { "AGN?" };
                    feedback = format!("{prompt} {}", result.feedback(&state, partner, tx));
                }
                ("send", Receive) => feedback = "Check your copy first.".into(),
                ("check" | "send", Checked) => feedback = "Continue to your reply.".into(),
                ("check", Send) => feedback = "Send your reply.".into(),
                _ => return Err("Unknown QSO action."),
            }
        }
    }
    let (rx, tx) = match contact.turns.get(state.turn) {
        Some((rx, tx)) => (state.repeat.render(rx, partner), tx.as_str()),
        None => (contact.closing, ""),
    };
    Ok(json!({
        "state": state, "phase": state.phase, "partner": partner, "rx": rx, "tx": tx,
        "wpm": state.wpm, "feedback": feedback, "accepted": accepted,
        "accuracy": result.accuracy, "yours": result.yours, "sent": result.sent
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::morse;
    use std::collections::HashSet;

    const SAMPLE: &str = "K0EDL DE VK3ALT/P UR 579 579 IN AU-0123 NAME PETE BK";
    const REPLY: &str = "R TU UR 559 559 NAME EDMUND BK";

    fn settings(preset: &str, seed: u32) -> Value {
        json!({"op":"qso", "action":"start", "preset":preset, "seed":seed, "call":"K0EDL",
            "name":"EDMUND", "air":true, "wpm":20, "text":""})
    }

    fn step(previous: &Value, action: &str, text: &str) -> Value {
        let mut r = settings("pota", 0);
        r["state"] = previous["state"].clone();
        r["action"] = json!(action);
        r["text"] = json!(text);
        let result = request(&r);
        assert!(result.get("error").is_none(), "{result}");
        result
    }

    fn ready(rx: &Value) -> Value {
        let checked = step(rx, "check", rx["rx"].as_str().unwrap());
        assert_eq!(checked["phase"], "checked");
        assert_eq!(checked["accuracy"], 100);
        assert_eq!(checked["accepted"], true);
        let send = step(&checked, "send", "");
        assert_eq!(send["phase"], "send");
        send
    }

    #[test]
    fn nocturne_example_marks_both_fields_then_allows_reply() {
        let rx = request(&settings("pota", 0));
        assert_eq!(rx["phase"], "receive");
        assert_eq!(rx["partner"], "VK3ALT/P");
        assert_eq!(rx["rx"], SAMPLE);
        assert_eq!(rx["tx"], REPLY);
        assert_eq!(rx["sent"], "");
        let copy = "K0EDL DE VK3AIT/P UR 597 579 IN AU-0123 NAME PETE BK";
        let checked = step(&rx, "check", copy);
        assert_eq!(checked["phase"], "checked");
        assert_eq!(checked["accepted"], false);
        assert_eq!(checked["accuracy"], 94);
        assert_eq!(checked["sent"], SAMPLE);
        assert_eq!(checked["yours"], copy);
        assert_eq!(checked["feedback"], "Review call sign, first report");
        let send = step(&checked, "send", "");
        let done = step(&send, "send", &REPLY.to_lowercase());
        assert_eq!(done["accepted"], true);
        assert_eq!(done["phase"], "done");
        assert_eq!(done["rx"], "TU 73 E E");
        assert_eq!(done["tx"], "");
        assert_eq!(step(&done, "repeat", "")["phase"], "done");
    }

    #[test]
    fn gaps_are_directional_and_spacing_is_graded() {
        for (copy, target, mine, sent, score) in [
            ("K0DL", "K0EDL", "K0·DL", "K0EDL", 80),
            ("VK3ALT/P", "VK3ALT", "VK3ALT/P", "VK3ALT··", 75),
            ("R TU", "RTU", "R TU", "R·TU", 75),
            ("XBC", "ABC", "XBC", "ABC", 67),
            ("", "ABC", "···", "ABC", 0),
            ("TU", "TU", "TU", "TU", 100),
        ] {
            let g = grade(copy, target);
            assert_eq!(g.yours, mine);
            assert_eq!(g.sent, sent);
            assert_eq!(g.accuracy, score);
        }
        let rx = request(&settings("pota", 0));
        let missing = step(&rx, "check", &SAMPLE.replace(" IN ", "IN "));
        assert_eq!(missing["feedback"], "Review spacing");
        let extra = step(&rx, "check", &format!("{}Z", SAMPLE));
        assert_eq!(extra["sent"], format!("{SAMPLE}·"));
    }

    #[test]
    fn a_decoded_reply_must_match_in_full_and_in_order() {
        let rx = request(&settings("pota", 0));
        assert_eq!(step(&rx, "send", REPLY)["phase"], "receive");
        assert_eq!(step(&rx, "check", " ")["phase"], "receive");
        let checked = step(&rx, "check", SAMPLE);
        assert_eq!(step(&checked, "send", REPLY)["phase"], "checked");
        let send = step(&checked, "send", "");
        for text in [
            "",
            "R TU",
            "R TU UR 559 559 NAME EDMUN BK",
            "R TU UR 579 559 NAME EDMUND BK",
            "R TU UR 559 559 NAME EDMUND BK ?",
        ] {
            let retry = step(&send, "send", text);
            assert_eq!(retry["phase"], "send");
            assert_eq!(retry["accepted"], false);
            assert_eq!(retry["tx"], REPLY);
            assert!(retry["feedback"].as_str().unwrap().starts_with("AGN?"));
            assert_eq!(step(&retry, "send", REPLY)["phase"], "done");
        }
    }

    #[test]
    fn repeat_requests_change_the_graded_audio_without_advancing() {
        let rx = request(&settings("pota", 0));
        let send = ready(&rx);
        for (action, text, target) in [
            ("call", "", "DE VK3ALT/P VK3ALT/P K"),
            ("send", "PSE RPT CALL K", "DE VK3ALT/P VK3ALT/P K"),
            ("send", "NAME?", "NAME PETE PETE BK"),
            ("send", "RPT RST", "UR 579 579 BK"),
            ("send", "?", SAMPLE),
            ("send", "AGN", SAMPLE),
        ] {
            let partial = step(&send, action, text);
            assert_eq!(partial["phase"], "receive");
            assert_eq!(partial["rx"], target);
            assert_eq!(partial["tx"], REPLY);
            assert_eq!(step(&partial, "repeat", "")["rx"], SAMPLE);
            assert_eq!(step(&ready(&partial), "send", REPLY)["phase"], "done");
        }
        let twice = step(&send, "send", "QSZ");
        assert!(twice["rx"]
            .as_str()
            .unwrap()
            .starts_with("K0EDL K0EDL DE DE VK3ALT/P VK3ALT/P"));
        assert_eq!(step(&twice, "double", "")["rx"], twice["rx"]);
        assert_eq!(step(&twice, "check", SAMPLE)["accepted"], false);
        assert_eq!(ready(&twice)["tx"], REPLY);
        let mut slow = step(&send, "send", "QRS");
        assert_eq!(slow["wpm"], 18.0);
        for _ in 0..12 {
            slow = step(&slow, "slower", "");
        }
        assert_eq!(slow["wpm"], 5.0);
        assert_eq!(slow["rx"], SAMPLE);
    }

    #[test]
    fn contest_caller_has_to_send_the_right_call_and_cut_serial() {
        let rx = request(&settings("contest", 0));
        let send = ready(&rx);
        assert_eq!(send["tx"], "K0EDL");
        let retry = step(&send, "send", "K0EDM");
        assert_eq!(retry["accepted"], false);
        assert!(retry["feedback"].as_str().unwrap().starts_with("CALL?"));
        let report = step(&retry, "send", "K0EDL");
        assert_eq!(report["rx"], "K0EDL 5NN TT1");
        assert_eq!(report["tx"], "R 5NN TT1");
        let tx = ready(&report);
        assert_eq!(step(&tx, "send", "R 5NN TT2")["phase"], "send");
        assert_eq!(step(&tx, "send", "R 5NN TT1")["phase"], "done");
    }

    #[test]
    fn ragchew_keeps_the_original_identity_through_signoff() {
        let mut r = settings("ragchew", 1);
        r["call"] = json!("k0edl/p");
        r["name"] = json!("Ed");
        let rx = request(&r);
        assert_eq!(rx["rx"], "CQ CQ DE DL3JMK DL3JMK DL3JMK K");
        let tx = ready(&step(&rx, "slower", ""));
        let report = step(&tx, "send", "DL3JMK DE K0EDL/P K0EDL/P K");
        assert_eq!(report["wpm"], 18.0);
        assert_eq!(
            report["rx"],
            "K0EDL/P DE DL3JMK TNX FER CALL UR 599 QTH BERLIN OP EVA K"
        );
        let chat = step(&ready(&report), "send", "R EVA UR 579 579 NAME ED BK");
        assert_eq!(chat["rx"], "R ED WX SUNNY TEMP 21C HW BK");
        let bye = step(&ready(&chat), "send", "WX CLOUDY HR BK");
        assert_eq!(bye["rx"], "TNX FER QSO ED 73 K0EDL/P DE DL3JMK K");
        assert_eq!(
            step(&ready(&bye), "send", "73 EVA DL3JMK DE K0EDL/P K")["phase"],
            "done"
        );
    }

    #[test]
    fn presets_have_distinct_content_and_speed() {
        let sg = request(&settings("sg20", 0));
        assert_eq!(sg["rx"], "CQ CQ 20M DE 9V1QJ 9V1QJ K");
        let sk = request(&settings("skcc", 0));
        assert_eq!(sk["wpm"], 12.0);
        assert_eq!(sk["rx"], "CQ SKCC DE K2JRW K2JRW K");
        let sota = request(&settings("sota", 0));
        let summit = step(&ready(&sota), "send", "K0EDL");
        assert_eq!(summit["rx"], "K0EDL DE W7JVR/P UR 579 SOTA W7W/LC-021 BK");
        let mut r = settings("pota", 0);
        r["call"] = json!("vk3alt");
        assert_ne!(request(&r)["partner"], "VK3ALT/P");
    }

    #[test]
    fn every_script_is_deterministic_keyable_and_finite() {
        for preset in ["ragchew", "sg20", "skcc", "pota", "sota", "contest"] {
            let mut partners = HashSet::new();
            for seed in (0..16).chain([u32::MAX]) {
                let r = settings(preset, seed);
                let mut current = request(&r);
                assert_eq!(request(&r), current);
                let partner = current["partner"].as_str().unwrap().to_owned();
                assert!(calls::valid(&partner), "{partner}");
                partners.insert(partner.clone());
                for _ in 0..5 {
                    assert_eq!(current["partner"], partner);
                    for key in ["rx", "tx"] {
                        let text = current[key].as_str().unwrap();
                        assert_eq!(morse::decode(&morse::encode(text)), text);
                    }
                    if current["phase"] == "done" {
                        break;
                    }
                    let send = ready(&current);
                    current = step(&send, "send", send["tx"].as_str().unwrap());
                }
                assert_eq!(current["phase"], "done");
                assert!(!current["rx"].as_str().unwrap().is_empty());
            }
            assert!(partners.len() >= 10, "{preset}");
        }
    }

    #[test]
    fn partial_repeat_handles_unlabelled_reports_and_resets_on_next_turn() {
        let first = request(&settings("sota", 2));
        let report = step(&ready(&first), "send", "K0EDL");
        assert!(report["rx"]
            .as_str()
            .unwrap()
            .starts_with("K0EDL 559 559 REF "));
        let partial = step(&ready(&report), "send", "RST?");
        assert_eq!(partial["rx"], "UR 559 559 BK");
        let rag = request(&settings("ragchew", 0));
        let twice = step(&ready(&rag), "double", "");
        let tx = ready(&twice);
        let next = step(&tx, "send", "N7JMQ DE K0EDL K0EDL K");
        assert_eq!(
            next["rx"],
            "K0EDL DE N7JMQ GM UR RST 579 579 NAME BOB QTH BOISE K"
        );
    }

    #[test]
    fn malformed_inputs_are_bounded_and_recoverable() {
        let mut r = settings("pota", 0);
        let rx = request(&r);
        for (key, value) in [
            ("preset", json!("unknown")),
            ("call", json!("NOCALL")),
            ("seed", json!(-1)),
            ("name", json!("<SK>")),
        ] {
            let mut bad = r.clone();
            bad[key] = value;
            assert!(request(&bad)["error"].is_string());
        }
        r["action"] = json!("check");
        assert!(request(&r)["error"].is_string());
        r["state"] = rx["state"].clone();
        r["text"] = json!("X".repeat(513));
        assert!(request(&r)["error"].is_string());
        r["text"] = json!("·🙂");
        assert_eq!(request(&r)["accepted"], false);
        r["state"]["turn"] = json!(50000);
        assert!(request(&r)["error"].is_string());
    }
}
