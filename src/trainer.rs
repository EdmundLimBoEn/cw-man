use crate::{calls, morse};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

#[derive(Serialize)]
struct Level {
    title: String,
    kind: &'static str,
    items: Vec<String>,
    challenge: bool,
}

impl Level {
    fn new(kind: &'static str, title: &str, items: &[&str]) -> Self {
        Self {
            title: title.into(),
            kind,
            items: items.iter().map(|s| s.to_string()).collect(),
            challenge: false,
        }
    }

    fn challenge(&self) -> Self {
        Self {
            title: format!("Challenge · {}", self.items.len()),
            kind: self.kind,
            items: self.items.clone(),
            challenge: true,
        }
    }
}

fn curriculum(koch: bool) -> &'static [Level] {
    static STAGED: OnceLock<Vec<Level>> = OnceLock::new();
    static KOCH: OnceLock<Vec<Level>> = OnceLock::new();
    let course = if koch { &KOCH } else { &STAGED };
    course.get_or_init(|| {
        let mut levels = Vec::new();
        let mut learned = Vec::new();
        let mut add = |new: &str, challenge: bool| {
            learned.extend(new.chars().map(|c| c.to_string()));
            let (kind, name) = match new.as_bytes()[0] {
                b'A'..=b'Z' => ("letters", "Letters"),
                b'0'..=b'9' => ("numbers", "Numbers"),
                _ => ("punctuation", "Punctuation"),
            };
            let name = if koch { "Koch" } else { name };
            let symbols = new
                .chars()
                .map(|c| c.to_string())
                .collect::<Vec<_>>()
                .join(" ");
            let level = Level {
                title: format!("{name} · {symbols}"),
                kind,
                items: learned.clone(),
                challenge: false,
            };
            let test = challenge.then(|| level.challenge());
            levels.push(level);
            levels.extend(test);
        };
        if koch {
            let order = "KMURESNAPTLWI.JZ=FOY,VG5/Q92H38B?47C1D60X+-@'():;\"!&_$";
            add(&order[..2], false);
            for end in 3..=order.len() {
                add(
                    &order[end - 1..end],
                    matches!(end, 10 | 20 | 30 | 41) || end == order.len(),
                );
            }
        } else {
            let order = "ETIANMSURWDKGOHVFLPJBXCYZQ1526374890";
            for end in (2..=order.len()).step_by(2) {
                add(&order[end - 2..end], matches!(end, 6 | 12 | 18 | 26 | 36));
            }
            add(".,?", false);
            add("/=", false);
            add("+-@", false);
            add("'()", false);
            add(":;\"", false);
            add("!&_$", true);
        }

        levels.extend([
            Level::new(
                "prosigns",
                "Prosigns",
                &["<AR>", "<SK>", "<BT>", "<KN>", "<BK>", "<AS>"],
            ),
            Level::new(
                "codes",
                "Q codes",
                &[
                    "QTH", "QRM", "QRN", "QRS", "QSB", "QSL", "QSO", "QRZ", "QSY", "QRP",
                ],
            ),
            Level::new(
                "codes",
                "Calling and replying",
                &["CQ", "DE", "K", "AGN", "PSE", "TU", "73"],
            ),
            Level::new(
                "codes",
                "Station details",
                &["RST", "UR", "NAME", "QTH", "RIG", "ANT", "WX", "PWR"],
            ),
            Level::new(
                "words",
                "Short words",
                &["THE", "AND", "FOR", "YOU", "ARE", "HOW", "GOOD", "COPY"],
            ),
            Level::new(
                "words",
                "On the air",
                &[
                    "RADIO", "SIGNAL", "DIPOLE", "WATTS", "SUNNY", "THANKS", "AGAIN", "MORNING",
                ],
            ),
            Level::new("groups", "Code groups", &["AH5NV", "MQ9ZP", "3UB2K"]),
            Level::new("callsigns", "Callsigns", &["K0EDL", "VK3ALT/P", "9V1CW"]),
            Level::new(
                "phrases",
                "Phrases",
                &[
                    "HOW COPY?",
                    "PSE QRS",
                    "UR RST 579",
                    "RIG 5 WATTS",
                    "WX SUNNY",
                    "TNX FER QSO",
                ],
            ),
            Level::new(
                "exchanges",
                "Short exchanges",
                &[
                    "CQ CQ DE 9V1CW K",
                    "9V1CW DE VK3ALT <KN>",
                    "R UR 599 NAME LEE",
                    "QTH PERTH HW?",
                    "TU 73 <SK>",
                ],
            ),
            Level::new(
                "review",
                "Adaptive review",
                if koch { &["K", "M"] } else { &["E", "T"] },
            ),
        ]);
        levels
    })
}

#[derive(Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Direction {
    Receive,
    Send,
}

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Progress {
    attempts: u64,
    hits: u64,
    receive: History,
    send: History,
}

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct History {
    passed: BTreeSet<(bool, usize)>,
    items: BTreeMap<String, Memory>,
}

#[derive(Default, Serialize, Deserialize)]
struct Memory {
    due: u64,
    step: u8,
    errors: u8,
    credit: u8,
}

const HISTORY_LIMIT: usize = 256;
const DAY: u64 = 86_400_000;
const INTERVALS: [u64; 7] = [0, 300_000, DAY, 3 * DAY, 7 * DAY, 14 * DAY, 30 * DAY];

impl History {
    fn valid(&self) -> bool {
        self.items.len() <= HISTORY_LIMIT
            && self.items.iter().all(|(s, m)| {
                !s.is_empty()
                    && s.len() <= 120
                    && m.credit <= 100
                    && usize::from(m.step) < INTERVALS.len()
                    && m.errors <= 8
            })
            && self
                .passed
                .iter()
                .all(|&(koch, level)| level < curriculum(koch).len())
    }

    fn review(&self, now: u64) -> Vec<String> {
        let mut due: Vec<_> = self.items.iter().filter(|(_, m)| m.due <= now).collect();
        due.sort_by_key(|(_, m)| (std::cmp::Reverse(m.errors), m.due));
        if due.is_empty() {
            // Allow an early review when the learner has caught up.
            due.extend(self.items.iter().min_by_key(|(_, m)| m.due));
        }
        due.into_iter().take(8).map(|(s, _)| s.clone()).collect()
    }

    fn record(&mut self, item: &str, now: u64, credit: u8, correct: bool, assisted: bool) {
        let m = self.items.entry(item.into()).or_default();
        m.credit = credit;
        if !correct || assisted {
            m.errors = m.errors.saturating_add(1).min(8);
            m.step = 0;
            m.due = now;
        } else if m.due <= now {
            // Only a corrected miss needs the five-minute follow-up. Repeats
            // before it comes due must not erase the error or advance the clock.
            m.step = if m.step == 0 && m.errors == 0 {
                2
            } else {
                (m.step + 1).min((INTERVALS.len() - 1) as u8)
            };
            if m.step > 1 {
                m.errors = m.errors.saturating_sub(1);
            }
            m.due = now.saturating_add(INTERVALS[usize::from(m.step)]);
        }
        // Generated groups and calls would otherwise grow local storage forever.
        if self.items.len() > HISTORY_LIMIT {
            let victim = self
                .items
                .iter()
                .filter(|(key, _)| key.as_str() != item)
                .min_by_key(|(_, m)| (m.errors, std::cmp::Reverse(m.due)))
                .map(|(key, _)| key.clone());
            if let Some(key) = victim {
                self.items.remove(&key);
            }
        }
    }
}

#[derive(Deserialize)]
struct Train {
    #[serde(default)]
    koch: bool,
    level: usize,
    seed: u32,
    now: u64,
    wpm: f64,
    direction: Direction,
    #[serde(default)]
    progress: Progress,
    session: Option<Session>,
    answer: Option<String>,
    #[serde(default)]
    elapsed: f64,
    #[serde(default)]
    hints: u8,
    #[serde(default)]
    replays: u32,
    #[serde(rename = "timingOk")]
    timing_ok: Option<bool>,
}

#[derive(Serialize, Deserialize)]
struct Session {
    koch: bool,
    level: usize,
    direction: Direction,
    items: Vec<String>,
    scores: Vec<u8>,
    current: usize,
    tries: u32,
    mistakes: u32,
    wpm: f64,
}

fn mix(mut seed: u32) -> u32 {
    seed = seed.wrapping_add(0x9e3779b9);
    seed = (seed ^ (seed >> 16)).wrapping_mul(0x85ebca6b);
    seed = (seed ^ (seed >> 13)).wrapping_mul(0xc2b2ae35);
    seed ^ (seed >> 16)
}

fn batch(level: &Level, history: &History, seed: u32, now: u64) -> Vec<String> {
    match level.kind {
        "review" if !history.items.is_empty() => history.review(now),
        "callsigns" | "groups" => {
            let mut items = Vec::new();
            let seed = mix(seed);
            for i in 0..32 {
                let mut n = mix(seed.wrapping_add(i));
                let item = if level.kind == "callsigns" {
                    calls::generate(n)
                } else {
                    const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";
                    (0..5)
                        .map(|_| {
                            let c = ALPHABET[(n % 36) as usize] as char;
                            n = mix(n);
                            c
                        })
                        .collect()
                };
                if !items.contains(&item) {
                    items.push(item);
                }
                if items.len() == 8 {
                    break;
                }
            }
            items
        }
        _ => level.items.clone(),
    }
}

impl Session {
    fn new(r: &Train, level: &Level, history: &History) -> Self {
        let items = batch(level, history, r.seed, r.now);
        let scores = items
            .iter()
            .map(|item| {
                if level.challenge || level.kind == "review" {
                    0
                } else {
                    history.items.get(item).map_or(0, |m| m.credit.min(50))
                }
            })
            .collect();
        let mut session = Self {
            koch: r.koch,
            level: r.level,
            direction: r.direction,
            items,
            scores,
            current: 0,
            tries: 0,
            mistakes: 0,
            wpm: r.wpm,
        };
        session.pick(history, r.seed, r.now);
        session
    }

    fn pick(&mut self, history: &History, seed: u32, now: u64) {
        let all_full = self.scores.iter().all(|&score| score == 100);
        let weights: Vec<u32> = self
            .items
            .iter()
            .zip(&self.scores)
            .map(|(s, &score)| {
                if score == 100 && !all_full {
                    return 0;
                }
                let extra = history
                    .items
                    .get(s)
                    .map_or(0, |m| 4 * u32::from(m.errors) + 2 * u32::from(m.due <= now));
                1 + u32::from(100 - score) / 20 + extra
            })
            .collect();
        let mut choice = mix(seed.wrapping_add(self.tries)) % weights.iter().sum::<u32>();
        for (i, weight) in weights.into_iter().enumerate() {
            if choice < weight {
                self.current = i;
                break;
            }
            choice -= weight;
        }
    }

    fn complete(&self, level: &Level) -> bool {
        let koch_test = self.koch
            && !level.challenge
            && matches!(level.kind, "letters" | "numbers" | "punctuation");
        self.scores.iter().all(|&score| score == 100)
            && (!koch_test || (self.tries >= 10 && self.mistakes <= self.tries / 10))
    }

    fn failed(&self, level: &Level) -> bool {
        level.challenge && self.mistakes >= 3
    }
}

fn matches_answer(target: &str, answer: &str, direction: Direction) -> bool {
    let answer = answer
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_ascii_uppercase();
    if answer == target {
        return true;
    }
    // The keyer decodes these shared patterns to the bracketed spelling.
    let alias = match target {
        "+" => "<AR>",
        "=" => "<BT>",
        "(" => "<KN>",
        "&" => "<AS>",
        "<AR>" => "+",
        "<BT>" => "=",
        "<KN>" => "(",
        "<AS>" => "&",
        _ => "",
    };
    (!alias.is_empty() && answer == alias)
        || (direction == Direction::Receive
            && target.contains('<')
            && answer == target.replace(['<', '>'], ""))
}

fn credit(r: &Train, target: &str, recent_error: bool) -> u8 {
    if r.hints == 3 {
        return 0;
    }
    let budget = 1_500.0 + 500.0 * target.len() as f64;
    let base = if r.elapsed <= budget {
        50
    } else if r.elapsed <= budget * 2.0 {
        35
    } else {
        20
    };
    let penalty = u32::from(r.hints) + r.replays.min(5) + u32::from(recent_error);
    (base / (1 + penalty)).max(5) as u8
}

fn train(mut r: Train) -> Result<Value, &'static str> {
    let level = curriculum(r.koch)
        .get(r.level)
        .ok_or("Unknown training level")?;
    if r.wpm <= 0.0 || r.hints > 3 || r.elapsed < 0.0 {
        return Err("Invalid training settings");
    }
    let mut progress = std::mem::take(&mut r.progress);
    if progress.hits > progress.attempts || !progress.receive.valid() || !progress.send.valid() {
        return Err("Invalid training history");
    }
    let history = match r.direction {
        Direction::Receive => &mut progress.receive,
        Direction::Send => &mut progress.send,
    };
    let mut s = r
        .session
        .take()
        .unwrap_or_else(|| Session::new(&r, level, history));
    if s.level != r.level
        || s.koch != r.koch
        || s.direction != r.direction
        || s.wpm <= 0.0
        || s.items.len() > 64
        || s.current >= s.items.len()
        || s.items.len() != s.scores.len()
        || s.items
            .iter()
            .any(|item| item.is_empty() || item.len() > 120)
        || s.scores.iter().any(|&score| score > 100)
        || s.mistakes > s.tries
    {
        return Err("Invalid training session");
    }
    if level.kind != "callsigns" {
        s.wpm = r.wpm;
    }
    let mut correct = None;
    if let Some(answer) = r
        .answer
        .as_deref()
        .filter(|_| !s.failed(level) && !s.complete(level))
    {
        let target = &s.items[s.current];
        let hit = !(level.challenge && r.hints != 0)
            && (r.direction == Direction::Receive || r.timing_ok != Some(false))
            && matches_answer(target, answer, r.direction);
        correct = Some(hit);
        s.tries = s.tries.saturating_add(1);
        progress.attempts = progress.attempts.saturating_add(1);
        let score = &mut s.scores[s.current];
        if hit {
            progress.hits = progress.hits.saturating_add(1);
            let recent_error = history.items.get(target).is_some_and(|m| m.errors > 0);
            let delta = if level.challenge {
                100
            } else {
                credit(&r, target, recent_error)
            };
            *score = (*score + delta).min(100);
        } else {
            s.mistakes = s.mistakes.saturating_add(1);
        }
        let assisted = r.hints != 0 || r.replays != 0;
        history.record(target, r.now, *score, hit, assisted);
        if level.kind == "callsigns" {
            s.wpm = (s.wpm + if hit { 1.0 } else { -1.0 }).clamp(5.0, 45.0);
        }
        if s.complete(level) {
            history.passed.insert((r.koch, r.level));
        } else if !s.failed(level) {
            s.pick(history, r.seed, r.now);
        }
    }
    let target = &s.items[s.current];
    let rings: BTreeMap<_, _> = s
        .items
        .iter()
        .zip(&s.scores)
        .map(|(s, score)| (s, f64::from(*score) / 100.0))
        .collect();
    Ok(json!({
        "progress": progress, "session": s, "target": target, "pattern": morse::encode(target),
        "items": s.items, "rings": rings, "correct": correct, "complete": s.complete(level),
        "failed": s.failed(level), "mistakes": s.mistakes, "wpm": s.wpm,
        "attempts": progress.attempts, "hits": progress.hits,
    }))
}

pub fn can_answer(progress: &Value) -> bool {
    let Ok(progress) = Progress::deserialize(progress) else {
        return false;
    };
    progress
        .receive
        .passed
        .union(&progress.send.passed)
        .any(|&(koch, level)| {
            curriculum(koch)
                .get(level)
                .is_some_and(|l| l.kind == "callsigns")
        })
}

pub fn request(r: &Value) -> Value {
    match r["op"].as_str() {
        Some("curriculum") => json!(curriculum(r["koch"].as_bool().unwrap_or(false))),
        Some("train") if r.get("progress").is_some_and(|p| !p.is_object()) => {
            json!({"error": "Invalid training history"})
        }
        Some("train") => Train::deserialize(r)
            .map_err(|_| "Invalid training request")
            .and_then(train)
            .unwrap_or_else(|error| json!({"error": error})),
        _ => json!({"error": "Unknown trainer operation"}),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn start(koch: bool, level: usize) -> Value {
        json!({"op": "train", "koch": koch, "level": level, "seed": 0, "now": 1_000,
            "direction": "receive", "wpm": 20, "progress": {}})
    }

    fn drill(kind: &str) -> Value {
        start(
            false,
            curriculum(false)
                .iter()
                .position(|l| l.kind == kind)
                .unwrap(),
        )
    }

    fn submit(r: &mut Value, last: &Value, right: bool) -> Value {
        r["progress"] = last["progress"].clone();
        r["session"] = last["session"].clone();
        r["answer"] = if right {
            last["target"].clone()
        } else {
            json!("")
        };
        let next = request(r);
        assert!(next.get("error").is_none(), "{next}");
        next
    }

    #[test]
    fn courses_build_up_the_whole_alphabet_then_teach_operating_skills() {
        for koch in [false, true] {
            let levels = request(&json!({"op": "curriculum", "koch": koch}));
            assert_eq!(
                levels[0]["items"],
                if koch {
                    json!(["K", "M"])
                } else {
                    json!(["E", "T"])
                }
            );
            let mut learned = Vec::new();
            let mut challenges = 0;
            let mut kinds = BTreeSet::new();
            for level in levels.as_array().unwrap() {
                let kind = level["kind"].as_str().unwrap();
                kinds.insert(kind);
                assert!(!level["title"].as_str().unwrap().is_empty());
                let items: Vec<_> = level["items"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|x| x.as_str().unwrap())
                    .collect();
                assert!(!items.is_empty());
                assert_eq!(items.len(), items.iter().collect::<BTreeSet<_>>().len());
                if level["challenge"] == true {
                    assert_eq!(items, learned);
                    challenges += 1;
                } else if matches!(kind, "letters" | "numbers" | "punctuation") {
                    assert!(items.starts_with(&learned));
                    assert!(items.len() > learned.len());
                    if koch && !learned.is_empty() {
                        assert_eq!(items.len(), learned.len() + 1);
                    }
                    learned = items;
                }
            }
            assert!(challenges >= 4);
            assert_eq!(learned.len(), 26 + 10 + 18);
            assert!("ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789"
                .chars()
                .all(|c| learned.contains(&c.to_string().as_str())));
            assert_eq!(
                kinds,
                BTreeSet::from([
                    "letters",
                    "numbers",
                    "punctuation",
                    "prosigns",
                    "codes",
                    "words",
                    "groups",
                    "callsigns",
                    "phrases",
                    "exchanges",
                    "review"
                ])
            );
        }
    }

    #[test]
    fn every_level_can_be_completed_with_decoded_morse() {
        for koch in [false, true] {
            for (index, level) in curriculum(koch).iter().enumerate() {
                let mut r = start(koch, index);
                r["direction"] = json!("send");
                r["seed"] = json!(u32::MAX);
                let mut round = request(&r);
                assert!(round["correct"].is_null());
                let items = round["items"].clone();
                let count = items.as_array().unwrap().len();
                for i in 0..(count * 2).max(10) {
                    assert_eq!(
                        round["pattern"],
                        morse::encode(round["target"].as_str().unwrap())
                    );
                    assert_eq!(round["items"], items);
                    r["session"] = round["session"].take();
                    r["progress"] = round["progress"].take();
                    r["answer"] = json!(morse::decode(round["pattern"].as_str().unwrap()));
                    r["seed"] = json!(i);
                    round = request(&r);
                    assert_eq!(round["correct"], true, "{}: {round}", level.title);
                    assert_eq!(round["attempts"], i + 1);
                    assert_eq!(round["hits"], i + 1);
                    if round["complete"] == true {
                        break;
                    }
                }
                assert_eq!(round["complete"], true, "{}: {round}", level.title);
                assert!(round["rings"]
                    .as_object()
                    .unwrap()
                    .values()
                    .all(|v| v.as_f64() == Some(1.0)));
                let again = submit(&mut r, &round, false);
                assert!(again["correct"].is_null());
                assert_eq!(again["progress"], round["progress"]);
            }
        }
    }

    #[test]
    fn grade_last_prompt_keep_session_and_count_answers_only() {
        let mut r = start(false, 0);
        let first = request(&r);
        assert_eq!(first, request(&r));
        assert_eq!(first["attempts"], 0);
        assert_eq!(first["mistakes"], 0);
        assert_eq!(first["rings"], json!({"E":0.0,"T":0.0}));
        r["session"] = first["session"].clone();
        r["seed"] = json!(12345);
        assert_eq!(first, request(&r));
        r["timingOk"] = json!(false);
        r["answer"] = json!(format!(
            "  {}\n",
            first["target"].as_str().unwrap().to_lowercase()
        ));
        let hit = request(&r);
        assert_eq!(hit["correct"], true);
        let key = first["target"].as_str().unwrap();
        assert_eq!(hit["rings"][key], 0.5);
        let miss = submit(&mut r, &hit, false);
        assert_eq!(miss["correct"], false);
        assert_eq!(miss["rings"], hit["rings"]);
        let mut next = start(false, 1);
        next["progress"] = miss["progress"].clone();
        assert_eq!(request(&next)["rings"][key], 0.5);
        next["direction"] = json!("send");
        let send = request(&next);
        assert_eq!(send["rings"][key], 0.0);
        next["timingOk"] = json!(false);
        let rejected = submit(&mut next, &send, true);
        assert_eq!(rejected["correct"], false);
        assert_eq!(rejected["attempts"], 3);
        assert_eq!(rejected["hits"], 1);
        assert_eq!(rejected["mistakes"], 1);
        next["timingOk"] = json!(true);
        assert_eq!(submit(&mut next, &rejected, true)["hits"], 2);
    }

    #[test]
    fn copy_accepts_spacing_and_prosign_names_but_keying_requires_joined_marks() {
        assert!(matches_answer(
            "TU 73 <SK>",
            " tu   73 sk ",
            Direction::Receive
        ));
        assert!(!matches_answer("TU 73 <SK>", "TU 73 SK", Direction::Send));
        assert!(matches_answer("+", "<AR>", Direction::Send));
        assert!(matches_answer("<BT>", "=", Direction::Receive));
        assert!(!matches_answer("?", "#", Direction::Send));
        assert!(!matches_answer("K0EDL/P", "K0EDL", Direction::Receive));
        assert!(!matches_answer("HOW COPY?", "HOWCOPY?", Direction::Receive));
    }

    #[test]
    fn speed_hints_replays_and_prior_misses_reduce_credit() {
        let mut r = start(false, 0);
        let first = request(&r);
        let key = first["target"].as_str().unwrap();
        let score = |elapsed, hints, replays| {
            let mut input = r.clone();
            input["elapsed"] = json!(elapsed);
            input["hints"] = json!(hints);
            input["replays"] = json!(replays);
            submit(&mut input, &first, true)["rings"][key]
                .as_f64()
                .unwrap()
        };
        let clean = score(300.5, 0, 0);
        assert!(clean > score(7000.0, 0, 0));
        assert!(clean > score(300.5, 1, 0));
        assert!(score(300.5, 1, 0) > score(300.5, 2, 0));
        assert_eq!(score(300.5, 3, 0), 0.0);
        assert!(clean > score(300.5, 0, 1));
        let miss = submit(&mut r, &first, false);
        r["progress"] = miss["progress"].clone();
        r["answer"] = first["target"].clone();
        let result = request(&r);
        assert!(result["rings"][key].as_f64().unwrap() < clean);
    }

    #[test]
    fn challenge_resets_rings_forbids_hints_and_stops_at_three_misses() {
        let index = curriculum(false).iter().position(|l| l.challenge).unwrap();
        let mut r = start(false, index);
        let first = request(&r);
        let hit = submit(&mut r, &first, true);
        assert_eq!(hit["rings"][first["target"].as_str().unwrap()], 1.0);
        assert_ne!(hit["target"], first["target"]);
        r["hints"] = json!(1);
        let one = submit(&mut r, &hit, true);
        assert_eq!(one["correct"], false);
        r["hints"] = json!(0);
        let two = submit(&mut r, &one, false);
        assert_eq!(two["failed"], false);
        let three = submit(&mut r, &two, false);
        assert_eq!(three["failed"], true);
        assert_eq!(three["complete"], false);
        assert_eq!(three["mistakes"], 3);
        assert_eq!(submit(&mut r, &three, true)["attempts"], 4);
        let mut retry = start(false, index);
        retry["progress"] = three["progress"].clone();
        let fresh = request(&retry);
        assert_eq!(fresh["mistakes"], 0);
        assert_eq!(fresh["attempts"], 4);
        assert!(fresh["rings"]
            .as_object()
            .unwrap()
            .values()
            .all(|v| v.as_f64() == Some(0.0)));
        retry["level"] = json!(index + 1);
        assert_eq!(request(&retry)["failed"], false);
    }

    #[test]
    fn koch_requires_ten_trials_and_at_least_ninety_percent() {
        for mistakes in [0, 1, 2] {
            let mut r = start(true, 0);
            let mut round = request(&r);
            let required = 10 * mistakes.max(1);
            for i in 0..required {
                assert_eq!(round["complete"], false);
                round = submit(&mut r, &round, i >= mistakes);
            }
            assert_eq!(round["complete"], true);
            assert_eq!(round["hits"], required - mistakes);
        }
    }

    #[test]
    fn generated_drills_are_seeded_and_only_callsigns_adjust_speed() {
        for kind in ["callsigns", "groups"] {
            let mut r = drill(kind);
            let first = request(&r);
            assert_eq!(first, request(&r));
            assert_eq!(first["items"].as_array().unwrap().len(), 8);
            for value in first["items"].as_array().unwrap() {
                let item = value.as_str().unwrap();
                if kind == "callsigns" {
                    assert!(calls::valid(item));
                } else {
                    assert_eq!(item.len(), 5);
                    assert!(item.chars().all(|c| c.is_ascii_alphanumeric()));
                }
            }
            r["seed"] = json!(900);
            assert_ne!(request(&r)["items"], first["items"]);
            let hit = submit(&mut r, &first, true);
            assert_eq!(hit["items"], first["items"]);
            assert_eq!(hit["wpm"], if kind == "callsigns" { 21.0 } else { 20.0 });
            let second = submit(&mut r, &hit, true);
            let miss = submit(&mut r, &second, false);
            assert_eq!(miss["wpm"], hit["wpm"]);
        }
        for (speed, right) in [(5.0, false), (45.0, true)] {
            let mut r = drill("callsigns");
            r["wpm"] = json!(speed);
            let first = request(&r);
            assert_eq!(submit(&mut r, &first, right)["wpm"], speed);
        }
        let mut r = drill("words");
        let first = request(&r);
        r["wpm"] = json!(18.5);
        assert_eq!(submit(&mut r, &first, false)["wpm"], 18.5);
    }

    #[test]
    fn review_prioritizes_recent_misses_and_spaces_successive_days() {
        let mut r = start(false, 0);
        let first = request(&r);
        let miss = submit(&mut r, &first, false);
        let mut review = drill("review");
        assert_eq!(request(&review)["items"], json!(["E", "T"]));
        review["progress"] = miss["progress"].clone();
        let round = request(&review);
        assert_eq!(round["items"], json!([first["target"]]));
        assert_eq!(round["target"], first["target"]);
        let hit = submit(&mut review, &round, true);
        let key = first["target"].as_str().unwrap();
        let due = |v: &Value| {
            v["progress"]["receive"]["items"][key]["due"]
                .as_u64()
                .unwrap()
        };
        assert_eq!(due(&hit), 1000 + 300_000);
        let repeat = submit(&mut review, &hit, true);
        assert_eq!(due(&repeat), due(&hit));
        assert_eq!(repeat["progress"]["receive"]["items"][key]["errors"], 1);
        review["now"] = json!(due(&hit));
        let next = submit(&mut review, &repeat, true);
        assert_eq!(due(&next), due(&hit) + DAY);
        assert_eq!(next["progress"]["receive"]["items"][key]["errors"], 0);
        review["now"] = json!(due(&next));
        let later = submit(&mut review, &next, true);
        assert_eq!(due(&later), due(&hit) + 4 * DAY);
        let mut history = History::default();
        for n in 0..12 {
            history.record(&n.to_string(), 1000 + n, 50, true, false);
        }
        assert_eq!(history.review(2000), ["0"]);
        history.record("8", 3000, 0, false, false);
        history.record("9", 4000, 0, false, false);
        history.record("9", 5000, 0, false, false);
        assert_eq!(history.review(5000), ["9", "8"]);
        assert_eq!(
            history.review(DAY + 2000),
            ["9", "8", "0", "1", "2", "3", "4", "5"]
        );
        for i in 12..500 {
            history.record(&i.to_string(), 5000, 50, true, false);
        }
        assert_eq!(history.items.len(), HISTORY_LIMIT);
        assert_eq!(history.review(5000), ["9", "8"]);
    }

    #[test]
    fn errors_increase_selection_weight() {
        let mut r = start(false, 0);
        let first = request(&r);
        let miss = submit(&mut r, &first, false);
        let mut new = start(false, 0);
        new["progress"] = miss["progress"].clone();
        let repeats = (0..200)
            .filter(|&seed| {
                new["seed"] = json!(seed);
                request(&new)["target"] == first["target"]
            })
            .count();
        assert!((115..180).contains(&repeats), "{repeats}");
    }

    #[test]
    fn invalid_inputs_and_stale_sessions_return_errors() {
        let mut r = start(false, 0);
        r["session"] = request(&r)["session"].take();
        for (key, value) in [
            ("level", json!(999)),
            ("level", json!(1)),
            ("direction", json!("send")),
            ("koch", json!(true)),
            ("hints", json!(4)),
            ("wpm", json!(0)),
            ("elapsed", json!(-1)),
            ("progress", json!([])),
            ("seed", json!(-1)),
        ] {
            let mut invalid = r.clone();
            invalid[key] = value;
            assert!(request(&invalid)["error"].is_string(), "{invalid}");
        }
        for (key, value) in [
            ("current", json!(2)),
            ("items", json!([])),
            ("scores", json!([101, 0])),
            ("scores", json!([0])),
            ("items", json!(["T", "E".repeat(121)])),
        ] {
            let mut invalid = r.clone();
            invalid["session"][key] = value;
            assert!(request(&invalid)["error"].is_string(), "{invalid}");
        }
    }
}
