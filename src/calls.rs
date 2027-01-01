//! Synthetic practice calls. A format match says nothing about licence status.
//! See docs/CALLSIGNS.md for coverage and examples.

const ALL: &[u8] = b"0123456789";

// Each row is equally likely. Suffix lengths here are generation preferences.
type Family = (&'static [&'static str], &'static [u8], &'static [usize]);
const FAMILIES: &[Family] = &[
    (&["K", "W", "N"], ALL, &[2]),
    (&["K", "W", "N"], ALL, &[3]),
    (
        &["AA", "AB", "AC", "AD", "AE", "AF", "AG", "AI", "AK"],
        ALL,
        &[1, 2],
    ),
    (
        &["KA", "KB", "KC", "KD", "KE", "KF", "KG", "KI", "KJ", "KK"],
        ALL,
        &[3],
    ),
    (&["NA", "NB", "WA", "WB", "WD", "WE", "KX"], ALL, &[1, 2]),
    (&["VE", "VA"], b"12345679", &[2, 3]),
    (&["G", "GM", "GW"], b"0345678", &[3]),
    (&["M"], b"01367", &[3]),
    (&["DL", "DJ", "DK", "DF"], b"123456789", &[2, 3]),
    (&["F"], b"14568", &[3]),
    (&["EA", "I", "IK", "IZ"], b"123456789", &[2, 3]),
    (
        &["PA", "ON", "OE", "OH", "SM", "SP", "OK"],
        b"123456789",
        &[2, 3],
    ),
    (&["HB"], b"9", &[2, 3]),
    (&["9V"], b"1", &[2]),
    (&["9M"], b"268", &[2, 3]),
    (&["9W"], b"2368", &[3]),
    (
        &["JA", "JE", "JF", "JG", "JH", "JI", "JJ", "JK", "JR"],
        ALL,
        &[2, 3],
    ),
    (&["7K", "7L", "7M", "7N"], b"1234", &[3]),
    (&["HL", "DS"], b"12345789", &[2, 3]),
    (&["BA", "BD", "BG", "BV"], b"123456789", &[2, 3]),
    (&["VR"], b"2", &[2, 3]),
    (&["VU"], b"23", &[2, 3]),
    (&["HS", "E2"], ALL, &[3]),
    (&["YB", "YC", "YD", "DU"], b"123456789", &[2, 3]),
    (&["VK"], b"12345678", &[2, 3]),
    (&["ZL"], b"1234", &[2, 3]),
    (&["PY", "LU", "CX", "CE"], b"123456789", &[2, 3]),
    (&["ZS"], b"123456", &[2, 3]),
];

// Additional prefixes for user input, including contest and regional variants.
const OTHER: &[&str] = &[
    "VO", "VY", "XE", "XA", "TI", "TG", "HP", "CO", "CM", "HI", "HK", "YV", "OA", "PP", "PU", "PT",
    "GD", "GI", "GJ", "GU", "GB", "MD", "MI", "MJ", "MM", "MU", "MW", "2E", "2D", "2I", "2J", "2M",
    "2U", "2W", "DA", "DB", "DC", "DD", "DG", "DH", "DI", "DM", "DN", "DO", "DP", "DQ", "DR", "CT",
    "CU", "EB", "EC", "ED", "EI", "ES", "HA", "IS", "IT", "IV", "IW", "LX", "LY", "LA", "LB", "OM",
    "OZ", "PB", "PC", "PD", "PE", "PG", "PH", "PI", "R", "RA", "RK", "RU", "RW", "UA", "UR", "UT",
    "S5", "SA", "SQ", "SV", "TF", "YL", "YO", "YU", "9A", "9H", "Z3", "JB", "JC", "JD", "JL", "JM",
    "JN", "JO", "JP", "JQ", "JS", "7J", "8J", "8N", "BI", "BH", "BY", "BX", "BM", "BW", "6K", "6L",
    "DT", "DW", "DX", "DV", "YE", "YF", "YG", "YH", "XU", "XW", "XV", "3W", "9N", "4S", "AP", "S2",
    "A4", "A6", "A7", "A9", "4X", "4Z", "5B", "TA", "HZ", "3D", "V8", "ZM", "AX", "FK", "FO", "5Z",
    "CN", "SU", "V5", "7Q", "5H", "3B",
];

fn us_prefix(prefix: &str) -> bool {
    matches!(
        prefix.as_bytes(),
        [b'K' | b'N' | b'W'] | [b'K' | b'N' | b'W', b'A'..=b'Z'] | [b'A', b'A'..=b'L']
    )
}

fn known_prefix(prefix: &str, digit: Option<u8>) -> bool {
    // Keep common regional restrictions, but allow more districts than we drill.
    match prefix {
        "9V" => digit == Some(b'1'),
        "9M" => matches!(digit, None | Some(b'2' | b'4' | b'6' | b'8')),
        "9W" => matches!(digit, None | Some(b'2' | b'3' | b'6' | b'8')),
        "VR" => digit == Some(b'2'),
        "HB" => matches!(digit, None | Some(b'0' | b'3' | b'4' | b'9')),
        "7K" | "7L" | "7M" | "7N" => matches!(digit, None | Some(b'1'..=b'4')),
        "3D" => digit == Some(b'2'),
        "V8" => digit == Some(b'5'),
        _ => {
            us_prefix(prefix)
                || OTHER.contains(&prefix)
                || FAMILIES
                    .iter()
                    .any(|(prefixes, _, _)| prefixes.contains(&prefix))
        }
    }
}

fn location(s: &str) -> bool {
    if known_prefix(s, None) {
        return true;
    }
    match s.as_bytes() {
        [prefix @ .., digit @ b'0'..=b'9'] => known_prefix(&s[..prefix.len()], Some(*digit)),
        _ => false,
    }
}

fn home_call(call: &str) -> bool {
    let Some(index) = call.rfind(|ch: char| ch.is_ascii_digit()) else {
        return false;
    };
    let (prefix, rest) = call.split_at(index);
    let digit = rest.as_bytes()[0];
    let suffix = &rest[1..];
    if !(1..=3).contains(&suffix.len()) || !suffix.bytes().all(|b| b.is_ascii_uppercase()) {
        return false;
    }
    if us_prefix(prefix) {
        return match (prefix.len(), suffix.len()) {
            (1, 1) => suffix != "X",
            (2, 3) => prefix.starts_with(['K', 'W']) || matches!(prefix, "NH" | "NL" | "NP"),
            _ => true,
        };
    }
    known_prefix(prefix, Some(digit))
}

/// Accept a home call, an optional leading operating location and one suffix.
pub fn valid(call: &str) -> bool {
    if !(3..=14).contains(&call.len()) || !call.is_ascii() {
        return false;
    }
    let call = call.to_ascii_uppercase();
    let mut parts = call.split('/');
    let first = parts.next().unwrap_or_default();
    let has_home = home_call(first) || (location(first) && parts.next().is_some_and(home_call));
    if !has_home {
        return false;
    }
    let suffix_ok = match parts.next() {
        None | Some("P" | "M" | "MM" | "AM" | "A" | "QRP") => true,
        Some(s) => matches!(s.as_bytes(), [b'0'..=b'9']),
    };
    suffix_ok && parts.next().is_none()
}

/// Deterministic across native and wasm32. Pick from the upper half of a
/// wrapping 64-bit LCG so adjacent lesson seeds don't share low-bit cycles.
pub fn generate(seed: u32) -> String {
    let mut state = u64::from(seed);
    let mut pick = |n: usize| {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((state >> 32) as usize) % n
    };
    let (prefixes, digits, lengths) = FAMILIES[pick(FAMILIES.len())];
    let mut call = String::with_capacity(10);
    call.push_str(prefixes[pick(prefixes.len())]);
    call.push(digits[pick(digits.len())] as char);
    let length = lengths[pick(lengths.len())];
    for i in 0..length {
        // Keep three-letter suffixes distinct from Q-codes in drills.
        let letters: &[u8] = if i == 0 && length == 3 {
            b"ABCDEFGHIJKLMNOPRSTUVWXYZ"
        } else {
            b"ABCDEFGHIJKLMNOPQRSTUVWXYZ"
        };
        call.push(letters[pick(letters.len())] as char);
    }
    call.push_str(match pick(20) {
        0 | 1 => "/P",
        2 => "/M",
        3 => "/QRP",
        _ => "",
    });
    call
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::morse;
    use std::collections::HashSet;

    #[test]
    fn us_formats_and_territories() {
        for call in [
            "K0EDL", "w1aw", "N7A", "AA1B", "AI5QR", "KB9XYZ", "KL7ABC", "KH6AA", "WP4XYZ",
        ] {
            assert!(valid(call), "{call}");
        }
        for call in [
            "K0X", "A1XY", "AM1AB", "AZ6AAA", "AK1ABC", "NW1ABC", "W12ABC", "K1ABCD",
        ] {
            assert!(!valid(call), "{call}");
        }
    }

    #[test]
    fn international_calls_and_portable_operation() {
        for call in [
            "9v1ab",
            "9V1ABC/P",
            "9V1/K0EDL",
            "9V1/JA3ABC/QRP",
            "9M2AB",
            "9M6ABC",
            "9W8XY",
            "9W3ABC",
            "9M8/9V1AB",
            "7K1ABC",
            "JH0ABC/4",
            "VR2ABC",
            "HL2AA",
            "DS5ABC",
            "BV2AA",
            "BG7ABC",
            "E21ABC",
            "HS0ABC",
            "VU2AB",
            "V85ABC",
            "YB1ZZ",
            "DU1ABC",
            "4X1AB",
            "VK3ALT/P",
            "ZL1AB/m",
            "3D2AA",
            "VE3XYZ",
            "2E0ABC",
            "M0ABC",
            "G2ABC/A",
            "DL0ABC",
            "HB9ABC",
            "EA8/W1AW/P",
            "F/DL1ABC",
            "ON4AB/MM",
            "OH2ABC/AM",
            "S51AB",
            "PY2ABC",
            "ZS6XYZ",
        ] {
            assert!(valid(call), "{call}");
        }
    }

    #[test]
    fn rejects_unknown_prefixes_malformed_calls_and_surplus_slashes() {
        for call in [
            "",
            "QTH",
            "599",
            "CQ",
            "K",
            "W2",
            "K1?",
            "K1ABC ",
            " W1AW",
            "W1 AW",
            "W1ÅW",
            "９V1AB",
            "9V1",
            "9V2AB",
            "9W1ABC",
            "7K9ABC",
            "VR1AB",
            "Q1ABC",
            "QQ1ABC",
            "00ABC",
            "1ABC",
            "W1A2C",
            "K0EDL/",
            "/K0EDL",
            "K0EDL//P",
            "K0EDL/P/M",
            "K0EDL/XYZ",
            "K0EDL/12",
            "K0EDL/JA1XYZ",
            "ZZ/K0EDL",
            "9V/K0EDL",
            "9V2/K0EDL",
            "9V1//M",
            "K1ABC\0",
            "JA1ABC/QRPP",
            "EA8/W1AW/P/P",
        ] {
            assert!(!valid(call), "{call:?}");
        }
    }

    #[test]
    fn fixed_seed_examples() {
        assert_eq!(generate(0), "DS3AQW");
        assert_eq!(generate(2), "9V1RW");
        assert_eq!(generate(8), "7L2JPN/QRP");
        assert_eq!(generate(u32::MAX), "EA6TN");
    }

    #[test]
    fn generated_calls_are_reproducible_valid_and_copyable() {
        let mut calls = HashSet::new();
        for seed in (0..10_000).chain([u32::MAX - 1, u32::MAX]) {
            let call = generate(seed);
            assert_eq!(generate(seed), call);
            assert!(valid(&call), "seed {seed}: {call}");
            assert_eq!(morse::decode(&morse::encode(&call)), call);
            calls.insert(call);
        }
        assert!(calls.len() > 8000);
        for prefix in [
            "K", "W", "N", "AA", "DL", "9V1", "9M2", "9W8", "JA", "7K", "VR2", "VK", "ZL",
        ] {
            assert!(calls.iter().any(|c| c.starts_with(prefix)), "{prefix}");
        }
        for ending in ["/P", "/M", "/QRP"] {
            assert!(calls.iter().any(|c| c.ends_with(ending)), "{ending}");
        }
    }
}
