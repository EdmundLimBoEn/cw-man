//! Offline CW synthesis. The keying clock stays in milliseconds until playback.
use crate::morse;
use serde_json::{json, Value};
use std::f64::consts::{PI, TAU};

type Mark = [f64; 2];
const MAX_FRAMES: usize = 8 * 1024 * 1024;

struct Settings {
    rate: usize,
    pitch: f64,
    bandwidth: f64,
    band: f64,
    seed: u32,
    level: usize,
    timing: Timing,
}

impl Settings {
    fn new(r: &Value) -> Self {
        let number = |key: &str, default| r[key].as_f64().unwrap_or(default);
        let speed = number("wpm", 20.).clamp(5., 45.);
        Self {
            rate: number("rate", 24000.).clamp(8000., 96000.).round() as usize,
            pitch: number("pitch", 600.).clamp(400., 1000.),
            bandwidth: number("filter", 500.).clamp(250., 500.),
            band: number("band", 20.).clamp(2., 160.),
            seed: r["seed"].as_u64().unwrap_or(0) as u32,
            level: if r["air"] == true {
                number("difficulty", 1.).clamp(1., 3.).round() as usize
            } else {
                0
            },
            timing: Timing::new(
                speed,
                number("effective", 15.).clamp(5., speed),
                number("spacing", 0.).clamp(0., 20.),
            ),
        }
    }

    fn schedule(&self, r: &Value) -> Result<Vec<Mark>, &'static str> {
        let text = r["text"].as_str().unwrap_or_default();
        if text.len() > 1024 {
            return Err("CW text exceeds 1024 bytes");
        }
        let marks = self
            .timing
            .key(&morse::encode(text), self.level, Rng::new(self.seed));
        if self.frames(&marks) > MAX_FRAMES {
            return Err("CW audio exceeds the sample limit");
        }
        Ok(marks)
    }

    fn frames(&self, marks: &[Mark]) -> usize {
        let Some([_, end]) = marks.last() else {
            return 0;
        };
        let tail = if self.level > 0 { 30. } else { 0. };
        ((end + tail) * self.rate as f64 / 1000.).round() as usize
    }
}

pub fn request(r: &Value) -> Value {
    match Settings::new(r).schedule(r) {
        Ok(marks) => json!(marks),
        Err(message) => json!({"error": message}),
    }
}

// Independent streams keep the operator's timing independent of receiver settings.
struct Rng(u32);
impl Rng {
    fn new(seed: u32) -> Self {
        let mut rng = Self(seed);
        rng.next();
        rng
    }

    fn next(&mut self) -> u32 {
        self.0 = self.0.wrapping_add(0x9e3779b9);
        let mut x = self.0;
        x = (x ^ (x >> 16)).wrapping_mul(0x7feb352d);
        x = (x ^ (x >> 15)).wrapping_mul(0x846ca68b);
        x ^ (x >> 16)
    }

    fn unit(&mut self) -> f64 {
        (self.next() as f64 + 0.5) / 4294967296.
    }

    fn signed(&mut self) -> f64 {
        2. * self.unit() - 1.
    }
}

struct Timing {
    dit: f64,
    gap: f64,
    extra: f64,
}

impl Timing {
    fn new(wpm: f64, effective: f64, extra: f64) -> Self {
        // PARIS has 31 fixed units and 19 stretchable units including the word gap.
        let dit = 1200. / wpm;
        Self {
            dit,
            gap: (60000. / effective - 31. * dit) / 19.,
            extra: extra * dit,
        }
    }

    fn key(&self, pattern: &str, level: usize, mut rng: Rng) -> Vec<Mark> {
        let jitter = level as f64 * 0.024;
        let weight = 1. + rng.signed() * jitter * 1.6;
        let space = 1. + rng.signed() * jitter * 1.8;
        let mut marks = Vec::new();
        let mut end = 0.;
        let mut corrected = false;
        for word in pattern.split(" / ") {
            let mut gap = if marks.is_empty() {
                0.
            } else {
                7. * self.gap + self.extra
            };
            // A bungled prefix, the eight-dit error signal, then the complete word.
            let prefix = if let Some((first, rest)) = word.split_once(' ') {
                if !corrected && rng.unit() < [0., 0., 0.015, 0.04][level] {
                    corrected = true;
                    let wrong = if rest.split(' ').next() == Some(".") {
                        "-"
                    } else {
                        "."
                    };
                    Some([first, wrong, "........"])
                } else {
                    None
                }
            } else {
                None
            };
            for letter in prefix
                .into_iter()
                .flatten()
                .chain(word.split_ascii_whitespace())
            {
                for element in letter.bytes() {
                    let length = if element == b'-' { 3. * weight } else { 1. };
                    let start = end + gap * space * (1. + jitter * rng.signed());
                    end = start + self.dit * length * (1. + jitter * rng.signed());
                    marks.push([start, end]);
                    gap = self.dit;
                }
                gap = 3. * self.gap;
            }
        }
        marks
    }
}

struct Channel {
    hz: f64,
    gain: f64,
    fade: f64,
    phase: f64,
    flutter: bool,
    splatter: bool,
}

impl Channel {
    fn new(hz: f64, gain: f64, level: usize, rng: &mut Rng) -> Self {
        Self {
            hz,
            gain,
            fade: [0., 0.23, 0.54, 0.80][level],
            phase: rng.unit() * TAU,
            flutter: level >= 2 && rng.unit() < 0.18,
            splatter: false,
        }
    }

    fn amplitude(&self, t: f64) -> f32 {
        if self.fade == 0. {
            return self.gain as f32;
        }
        let p = self.phase;
        let slow = 0.56 * (1.31 * t + p).sin() + 0.44 * (2.79 * t - p).cos();
        let dip = (0.55 * t + p).cos().max(0.).powi(40);
        let fast = if self.flutter {
            0.24 * (TAU * 13.7 * t + p).sin()
        } else {
            0.
        };
        (self.gain * (1. + self.fade * (0.65 * slow - 0.23) + fast) * (1. - self.fade * 1.18 * dip))
            as f32
    }

    fn mix(&self, pcm: &mut [f32], rate: usize, marks: &[Mark], offset_ms: f64, edge: &[f32]) {
        let omega = TAU * self.hz / rate as f64;
        let coefficient = 2. * omega.cos();
        let frame = |ms: f64| ((ms + offset_ms) * rate as f64 / 1000.).round() as isize;
        for &[down, up] in marks {
            let start = frame(down);
            let end = frame(up);
            if end <= 0 {
                continue;
            }
            if start >= pcm.len() as isize {
                break;
            }
            let left = start.max(0) as usize;
            let right = pcm.len().min(end as usize);
            // Re-anchor a double-precision sine recurrence per mark. Skip silence
            // without resetting RF phase and interpolate fading at 200 Hz.
            let mut prev = (omega * (left as f64 - 1.)).sin();
            let mut tone = (omega * left as f64).sin();
            let mut at = left;
            let mut amp = self.amplitude(at as f64 / rate as f64);
            for block in pcm[left..right].chunks_mut(rate / 200) {
                let next = self.amplitude((at + block.len()) as f64 / rate as f64);
                let delta = (next - amp) / block.len() as f32;
                for sample in block {
                    let distance = (at as isize - start).min(end - 1 - at as isize) as usize;
                    let ramp = if self.splatter {
                        distance * 12
                    } else {
                        distance
                    };
                    let env = edge.get(ramp).copied().unwrap_or(1.);
                    *sample += tone as f32 * amp * env;
                    (prev, tone) = (tone, coefficient * tone - prev);
                    amp += delta;
                    at += 1;
                }
                amp = next;
            }
        }
    }
}

fn interference(pcm: &mut [f32], s: &Settings, edge: &[f32], rng: &mut Rng) {
    const TRAFFIC: [&str; 6] = [
        "CQ CQ DE VK2ZP VK2ZP K",
        "TU 5NN 14 BK",
        "R UR 579 QTH TOKYO",
        "CQ DX DE W7QF K",
        "AGN PSE K",
        "DE G3AA TNX 73 SK",
    ];
    let count = [0, 1, 3, 6][s.level];
    let side = if rng.unit() < 0.5 { -1. } else { 1. };
    let duration = pcm.len() as f64 * 1000. / s.rate as f64;
    for (i, text) in TRAFFIC.iter().take(count).enumerate() {
        let offset = 105. + 96. * (i / 2) as f64 + 25. * rng.signed();
        let sign = if i % 2 == 0 { side } else { -side };
        let gain = [0., 0.075, 0.16, 0.28][s.level] * (1. + 0.36 * rng.signed());
        let mut station = Channel::new(s.pitch + sign * offset, gain, s.level, rng);
        let speed = 14. + 19. * rng.unit();
        let timing = Timing::new(speed, speed, 0.);
        let marks = timing.key(&morse::encode(text), 2, Rng::new(rng.next()));
        let period = marks.last().unwrap()[1] + 12. * timing.dit;
        let mut start = -period * rng.unit();
        while start < duration {
            station.mix(pcm, s.rate, &marks, start, edge);
            start += period;
        }
        if i == 2 && rng.unit() < 0.35 {
            station.hz = s.pitch + 440.;
            station.gain = 0.5;
            station.splatter = true;
            station.mix(pcm, s.rate, &marks, 0., edge);
        }
    }
    if s.level >= 2 && rng.unit() < 0.25 {
        let carrier = Channel::new(s.pitch + 167., 0.09, 0, rng);
        carrier.mix(pcm, s.rate, &[[0., duration]], 0., edge);
    }
}

struct Static {
    rng: Rng,
    floor: f32,
    burst: f32,
    decay: f32,
    interval: f64,
    until: usize,
}

impl Static {
    fn new(s: &Settings) -> Self {
        let weather = (s.band / 20.).sqrt().clamp(0.6, 2.5);
        let mut noise = Self {
            rng: Rng::new(s.seed ^ 0xbad5eed),
            floor: ([0., 0.012, 0.036, 0.070][s.level] * weather * (s.rate as f64 / 400.).sqrt())
                as f32,
            burst: 0.,
            decay: (-1. / (0.024 * s.rate as f64)).exp() as f32,
            interval: s.rate as f64 * [0., 12., 5., 2.5][s.level] / weather,
            until: 0,
        };
        noise.schedule();
        noise
    }

    fn schedule(&mut self) {
        self.until = (-self.rng.unit().ln() * self.interval) as usize + 1;
    }

    fn sample(&mut self) -> f32 {
        self.until -= 1;
        if self.until == 0 {
            self.burst = self.floor * (5. + 15. * self.rng.unit() as f32);
            self.schedule();
        }
        // Cut the inaudible tail before denormals slow down the inner loop.
        if self.burst > 1e-8 {
            self.burst *= self.decay;
        }
        self.rng.signed() as f32 * (self.floor + self.burst)
    }
}

struct Bandpass {
    b: f32,
    a1: f32,
    a2: f32,
    z1: f32,
    z2: f32,
}

impl Bandpass {
    fn new(s: &Settings) -> Self {
        // Two unity-peak biquads. Compensate for narrowing at the cascaded -3 dB points.
        let center = TAU * s.pitch / s.rate as f64;
        let alpha = (PI * s.bandwidth / s.rate as f64).tan() / (2_f64.sqrt() - 1.).sqrt();
        Self {
            b: (alpha / (1. + alpha)) as f32,
            a1: (2. * center.cos() / (1. + alpha)) as f32,
            a2: ((alpha - 1.) / (1. + alpha)) as f32,
            z1: 0.,
            z2: 0.,
        }
    }

    fn process(&mut self, sample: f32) -> f32 {
        let scaled = self.b * sample;
        let y = scaled + self.z1;
        self.z1 = self.z2 + self.a1 * y;
        self.z2 = self.a2 * y - scaled;
        y
    }
}

struct Agc {
    attack: f32,
    release: f32,
    peak: f32,
}

impl Agc {
    fn new(rate: usize) -> Self {
        Self {
            attack: 1. - (-1. / (0.004 * rate as f32)).exp(),
            release: 1. - (-1. / (0.32 * rate as f32)).exp(),
            peak: 0.4,
        }
    }

    fn process(&mut self, y: f32) -> f32 {
        let delta = y.abs() - self.peak;
        self.peak += delta
            * if delta > 0. {
                self.attack
            } else {
                self.release
            };
        let out = y * (0.35 / self.peak.max(0.22));
        let excess = (out.abs() - 0.75).max(0.);
        out.signum() * (out.abs().min(0.75) + excess / (1. + 4. * excess))
    }
}

pub fn render(r: &Value) -> Vec<f32> {
    let s = Settings::new(r);
    let Ok(marks) = s.schedule(r) else {
        return vec![];
    };
    if marks.is_empty() {
        return vec![];
    }
    let mut pcm = vec![0.; s.frames(&marks)];
    let rise = s.rate / 200;
    let edge: Vec<_> = (0..rise)
        .map(|i| (0.5 - 0.5 * (PI * i as f64 / rise as f64).cos()) as f32)
        .collect();
    let mut rng = Rng::new(s.seed ^ 0xc0ffee);
    let hz = s.pitch + 6. * s.level as f64 * rng.signed();
    Channel::new(hz, 0.60, s.level, &mut rng).mix(&mut pcm, s.rate, &marks, 0., &edge);
    if s.level > 0 {
        interference(&mut pcm, &s, &edge, &mut rng);
        let mut noise = Static::new(&s);
        let mut first = Bandpass::new(&s);
        let mut second = Bandpass::new(&s);
        let mut agc = Agc::new(s.rate);
        for sample in &mut pcm {
            let mixed = *sample + noise.sample();
            *sample = agc.process(second.process(first.process(mixed)));
        }
        for (sample, gain) in pcm.iter_mut().zip(&edge) {
            *sample *= gain;
        }
        for (sample, gain) in pcm.iter_mut().rev().zip(&edge) {
            *sample *= gain;
        }
    }
    pcm
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rms(samples: &[f32]) -> f64 {
        (samples.iter().map(|&v| f64::from(v).powi(2)).sum::<f64>() / samples.len() as f64).sqrt()
    }

    // Direct Fourier projection, independent of the synthesizer's recurrence.
    fn magnitude(samples: &[f32], rate: f64, hz: f64) -> f64 {
        let mut re = 0.;
        let mut im = 0.;
        for (i, &x) in samples.iter().enumerate() {
            let (sin, cos) = (TAU * hz * i as f64 / rate).sin_cos();
            re += cos * f64::from(x);
            im += sin * f64::from(x);
        }
        re.hypot(im)
    }

    #[test]
    fn clean_keying_and_silent_gaps_are_sample_accurate() {
        let r = json!({"text":"AE T", "effective":20});
        let expected = [[0., 60.], [120., 300.], [480., 540.], [960., 1140.]];
        assert_eq!(request(&r), json!(expected));
        let pcm = render(&r);
        assert_eq!(pcm.len(), 27360);
        let mut previous = 0;
        for [start, end] in expected {
            let a = (start * 24.) as usize;
            let b = (end * 24.) as usize;
            assert!(pcm[previous..a].iter().all(|&x| x == 0.));
            assert_eq!(pcm[a], 0.);
            assert_eq!(pcm[b - 1], 0.);
            assert!(pcm[a + 1].abs() > 1e-6 && pcm[b - 2].abs() > 1e-6);
            assert!((rms(&pcm[a + 120..b - 120]) - 0.424264).abs() < 1e-5);
            previous = b;
        }
        // 600 Hz reaches a crest every 40 samples. Probe the 5 ms cosine rise.
        for i in [10, 50, 90, 130] {
            let expected = 0.3 * (1. - (PI * i.min(120) as f64 / 120.).cos());
            assert!((pcm[i] as f64 - expected).abs() < 1e-6);
        }
        assert_eq!(
            pcm,
            render(&json!({"text":"AE T","effective":45,"seed":77,"filter":250}))
        );
    }

    #[test]
    fn paris_word_rate_and_fractional_copy_spacing_do_not_drift() {
        let r = json!({"text":"PARIS ".repeat(24), "rate":11025, "wpm":23, "effective":11.5,"spacing":2.5});
        let pcm = render(&r);
        let mut last = None;
        let mut words = 0;
        for (i, &x) in pcm.iter().enumerate() {
            if x.abs() < 1e-7 {
                continue;
            }
            if last.is_none_or(|prior| i - prior > 8820) {
                let expected = words as f64 * (60. / 11.5 + 2.5 * 1.2 / 23.) * 11025.;
                assert!((i as f64 - expected).abs() < 3.);
                words += 1;
            }
            last = Some(i);
        }
        assert_eq!(words, 24);
        let timeline = request(&json!({"text":"PARIS E"}));
        assert!((timeline[14][0].as_f64().unwrap() - 4000.).abs() < 1e-8);
    }

    #[test]
    fn clean_spectrum_tracks_pitch_with_low_key_click_energy() {
        let pcm = render(&json!({"text":"T","wpm":5,"pitch":725,"rate":16000}));
        assert_eq!(pcm.len(), 11520);
        let amp = |hz| 2. * magnitude(&pcm, 16000., hz) / pcm.len() as f64;
        assert!((amp(725.) - 0.596).abs() < 0.001);
        for hz in [0., 100., 600., 1246., 1450., 2160., 4000.] {
            let limit = if hz == 600. { 0.004 } else { 0.00005 };
            assert!(amp(hz) < limit, "{hz} Hz {}", amp(hz));
        }
    }

    #[test]
    fn measured_receiver_half_power_width_and_ringdown() {
        for width in [250, 500] {
            let s = Settings::new(&json!({"filter":width}));
            let mut first = Bandpass::new(&s);
            let mut second = Bandpass::new(&s);
            let mut impulse = [0_f32; 1024];
            impulse[0] = 1.;
            for y in &mut impulse {
                *y = second.process(first.process(*y));
            }
            let gain = |hz| magnitude(&impulse, 24000., hz);
            assert!((gain(600.) - 1.).abs() < 0.001);
            assert!(gain(3000.) < 0.08);
            let pass = (100..1200)
                .filter(|&f| gain(f as f64) >= std::f64::consts::FRAC_1_SQRT_2)
                .count();
            assert!(pass.abs_diff(width) <= 2, "width {pass}");
            assert!(rms(&impulse[48..96]) > 1e-5);
            assert!(rms(&impulse[480..]) < 1e-7);
        }
    }

    #[test]
    fn seeded_fist_sends_an_error_signal_and_restarts_the_word() {
        let r = json!({"text":"ET","air":true,"seed":69,"difficulty":3});
        let marks: Vec<Mark> = serde_json::from_value(request(&r)).unwrap();
        assert_eq!(marks.len(), 12);
        // E, wrong E, eight connected dits, E T.
        for [a, b] in &marks[..11] {
            assert!((55.0..65.0).contains(&(b - a)));
        }
        assert!((140.0..220.0).contains(&(marks[11][1] - marks[11][0])));
        assert!(marks[2][0] - marks[1][1] > 250.);
        assert!(marks[10][0] - marks[9][1] > 250.);
        for pair in marks[2..10].windows(2) {
            assert!((48.0..75.0).contains(&(pair[1][0] - pair[0][1])));
        }
        let pcm = render(&r);
        assert_eq!(pcm.len(), ((marks[11][1] + 30.) * 24.).round() as usize);
        assert_eq!(pcm, render(&r));
        assert_ne!(marks[0][1], 60.);
        assert_ne!(
            request(&r),
            request(&json!({"text":"ET","air":true,"seed":70,"difficulty":3}))
        );
    }

    #[test]
    fn fading_and_flutter_change_signal_strength_on_different_time_scales() {
        let mut station = Channel::new(600., 1., 3, &mut Rng::new(42));
        station.flutter = false;
        let amplitudes: Vec<_> = (0..2400)
            .map(|i| station.amplitude(i as f64 / 200.))
            .collect();
        assert!(amplitudes.iter().any(|&a| a < 0.08));
        assert!(amplitudes.iter().any(|&a| a > 1.));
        assert!(amplitudes.windows(2).all(|a| (a[0] - a[1]).abs() < 0.02));
        station.flutter = true;
        let residual: Vec<_> = amplitudes
            .iter()
            .enumerate()
            .map(|(i, g)| station.amplitude(i as f64 / 200.) - g)
            .collect();
        assert!(magnitude(&residual, 200., 13.7) > 200.);
        assert!(magnitude(&residual, 200., 8.) < 5.);
    }

    #[test]
    fn low_bands_have_louder_static_with_brief_impulsive_crashes() {
        let floor = |band| {
            let mut noise = Static::new(&Settings::new(
                &json!({"air":true,"difficulty":3,"band":band}),
            ));
            let mut blocks: Vec<_> = (0..2000)
                .map(|_| rms(&std::array::from_fn::<_, 240, _>(|_| noise.sample())))
                .collect();
            blocks.sort_by(f64::total_cmp);
            assert!(blocks[1999] > 4. * blocks[1000]);
            assert!(blocks[1900] < 2. * blocks[1000]);
            blocks[1000]
        };
        let ratio = floor(80) / floor(20);
        assert!((1.9..2.1).contains(&ratio));
    }

    #[test]
    fn agc_compresses_peaks_quickly_and_recovers_slowly() {
        let mut agc = Agc::new(24000);
        let initial = agc.process(0.1);
        assert!(agc.process(20.) < 1.);
        for _ in 0..480 {
            agc.process(2.);
        }
        assert!((agc.process(2.) - 0.35).abs() < 0.01);
        for _ in 0..2400 {
            agc.process(0.1);
        }
        assert!(agc.process(0.1) < 0.4 * initial);
        for _ in 0..24000 {
            agc.process(0.1);
        }
        assert!(agc.process(0.1) > initial);
    }

    #[test]
    fn bounds_reject_oversized_audio_before_allocating_and_keep_extreme_settings_finite() {
        for r in [
            json!({"text":"E".repeat(1025)}),
            json!({"text":"0".repeat(500),"wpm":5}),
        ] {
            assert!(request(&r)["error"].is_string());
            assert!(render(&r).is_empty());
        }
        assert!(render(&json!({"text":"  ","air":true})).is_empty());
        for rate in [-10, 96000, 1_000_000] {
            let pcm = render(&json!({"text":"TEST","air":true,"seed":4294967295_u32,
                "rate":rate,"wpm":90,"effective":90,"difficulty":99,"band":999,"filter":1,"pitch":-1}));
            assert!(!pcm.is_empty());
            assert_eq!(pcm[0], 0.);
            assert_eq!(pcm.last(), Some(&0.));
            assert!(pcm.iter().all(|x| x.abs() <= 1.));
        }
    }

    #[test]
    fn nearby_stations_remain_audible_during_a_long_word_gap() {
        // Independently measured spectral peaks for this seed, rounded to Hz.
        for (level, peaks) in [
            (1, &[483][..]),
            (2, &[504, 688, 805][..]),
            (3, &[312, 410, 504, 688, 805, 907][..]),
        ] {
            let pcm = render(&json!({"text":"E E","air":true,"difficulty":level,
                                    "wpm":5,"spacing":20,"seed":42}));
            let gap = &pcm[24000..120000];
            let amp = |f| 2. * magnitude(gap, 24000., f) / gap.len() as f64;
            assert!(amp(600.) < 0.005);
            for &hz in peaks {
                assert!(amp(hz as f64) > 0.007, "level {level}, {hz} Hz");
            }
        }
    }
}
