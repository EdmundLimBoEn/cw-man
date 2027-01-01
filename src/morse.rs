//! International Morse for the trainer. See docs/CALLSIGNS.md for shared patterns.

// The first spelling of a pattern is its canonical decoding.
const SYMBOLS: &[(&str, &str)] = &[
    ("A", ".-"),
    ("B", "-..."),
    ("C", "-.-."),
    ("D", "-.."),
    ("E", "."),
    ("F", "..-."),
    ("G", "--."),
    ("H", "...."),
    ("I", ".."),
    ("J", ".---"),
    ("K", "-.-"),
    ("L", ".-.."),
    ("M", "--"),
    ("N", "-."),
    ("O", "---"),
    ("P", ".--."),
    ("Q", "--.-"),
    ("R", ".-."),
    ("S", "..."),
    ("T", "-"),
    ("U", "..-"),
    ("V", "...-"),
    ("W", ".--"),
    ("X", "-..-"),
    ("Y", "-.--"),
    ("Z", "--.."),
    ("0", "-----"),
    ("1", ".----"),
    ("2", "..---"),
    ("3", "...--"),
    ("4", "....-"),
    ("5", "....."),
    ("6", "-...."),
    ("7", "--..."),
    ("8", "---.."),
    ("9", "----."),
    ("<AR>", ".-.-."),
    ("<SK>", "...-.-"),
    ("<BT>", "-...-"),
    ("<KN>", "-.--."),
    ("<BK>", "-...-.-"),
    ("<AS>", ".-..."),
    ("<HH>", "........"),
    ("<SOS>", "...---..."),
    (".", ".-.-.-"),
    (",", "--..--"),
    ("?", "..--.."),
    ("'", ".----."),
    ("!", "-.-.--"),
    ("/", "-..-."),
    ("(", "-.--."),
    (")", "-.--.-"),
    ("&", ".-..."),
    (":", "---..."),
    (";", "-.-.-."),
    ("=", "-...-"),
    ("+", ".-.-."),
    ("-", "-....-"),
    ("_", "..--.-"),
    ("\"", ".-..-."),
    ("$", "...-..-"),
    ("@", ".--.-."),
];

/// Send bracketed prosigns as one mark group. Unknown symbols sound like '?'.
pub fn encode(text: &str) -> String {
    let mut out = String::new();
    for word in text.split_whitespace() {
        if !out.is_empty() {
            out.push_str(" / ");
        }
        let mut rest = word;
        while let Some(ch) = rest.chars().next() {
            let end = if ch == '<' {
                rest.find('>').map_or(rest.len(), |i| i + 1)
            } else {
                ch.len_utf8()
            };
            let (symbol, tail) = rest.split_at(end);
            let pattern = SYMBOLS
                .iter()
                .find(|(s, _)| s.eq_ignore_ascii_case(symbol))
                .map_or("..--..", |(_, code)| *code);
            out.push_str(pattern);
            rest = tail;
            if !rest.is_empty() {
                out.push(' ');
            }
        }
    }
    out
}

/// A slash separates words. The slash in a portable callsign is itself keyed.
pub fn decode(pattern: &str) -> String {
    let mut out = String::new();
    for word in pattern.split('/') {
        let word = word.trim();
        if word.is_empty() {
            continue;
        }
        if !out.is_empty() {
            out.push(' ');
        }
        for group in word.split_whitespace() {
            let symbol = SYMBOLS
                .iter()
                .find(|(_, code)| *code == group)
                .map_or("?", |(s, _)| *s);
            out.push_str(symbol);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn international_alphabet_and_digits() {
        let plain = "ABCDEFGHIJKLMNOPQRSTUVWXYZ 0123456789";
        let pattern = concat!(
            ".- -... -.-. -.. . ..-. --. .... .. .--- -.- .-.. -- -. --- ",
            ".--. --.- .-. ... - ..- ...- .-- -..- -.-- --.. / ",
            "----- .---- ..--- ...-- ....- ..... -.... --... ---.. ----."
        );
        assert_eq!(encode(&plain.to_ascii_lowercase()), pattern);
        assert_eq!(decode(pattern), plain);
    }

    #[test]
    fn copy_on_air_text_and_key_the_portable_slash() {
        assert_eq!(
            encode("  CQ\tde\n9v1ab/p  "),
            "-.-. --.- / -.. . / ----. ...- .---- .- -... -..-. .--."
        );
        assert_eq!(decode(" // -.-.\t--.-/-.. . // "), "CQ DE");
        let contact = "K0EDL DE VK3ALT/P UR 579 579 IN AU-0123 NAME PETE BK";
        assert_eq!(decode(&encode(contact)), contact);
        assert_eq!(encode(" \n "), "");
        assert_eq!(decode(" / / "), "");
    }

    #[test]
    fn prosigns_join_elements_only_inside_brackets() {
        for name in ["AR", "SK", "BT", "KN", "BK", "AS", "HH", "SOS"] {
            let sign = format!("<{name}>");
            let joined = encode(name).replace(' ', "");
            assert_eq!(encode(&sign), joined);
            assert_eq!(decode(&joined), sign);
            assert_eq!(decode(&encode(name)), name);
        }
        assert_eq!(encode("73<sk><AS>"), "--... ...-- ...-.- .-...");
        assert_eq!(decode("-... -.- / -...-.-"), "BK <BK>");
    }

    #[test]
    fn punctuation_and_ambiguous_patterns() {
        let punctuation = ".,?'!/):;-_\"$@";
        let marks = concat!(
            ".-.-.- --..-- ..--.. .----. -.-.-- -..-. -.--.- ",
            "---... -.-.-. -....- ..--.- .-..-. ...-..- .--.-."
        );
        assert_eq!(encode(punctuation), marks);
        assert_eq!(decode(marks), punctuation);
        assert_eq!(decode(&encode("+=(&")), "<AR><BT><KN><AS>");
        for (symbol, code) in SYMBOLS {
            assert_eq!(encode(symbol), *code);
            assert_eq!(encode(&decode(code)), *code);
        }
    }

    #[test]
    fn malformed_input_preserves_symbol_boundaries() {
        assert_eq!(decode(&encode("e🛰<bad>t <sk")), "E??T ?");
        assert_eq!(decode(". .x ----...... / -"), "E?? T");
        assert_eq!(decode(&encode(&"<".repeat(10000))), "?");
    }
}
