//! A singer whose every pitch is known, to measure with. The common test music is no voice.

use std::f32::consts::{PI, TAU};
use wright_core::harness::Sound;
use wright_dsp::Rng;

/// Formants of a, e, i, o, u: frequency and width.
const VOWELS: [[(f32, f32); 5]; 5] = [
    [(700.0, 80.0), (1150.0, 90.0), (2700.0, 120.0), (3500.0, 150.0), (4500.0, 200.0)],
    [(450.0, 70.0), (1800.0, 100.0), (2500.0, 120.0), (3400.0, 150.0), (4500.0, 200.0)],
    [(300.0, 60.0), (2150.0, 100.0), (2900.0, 130.0), (3500.0, 150.0), (4600.0, 200.0)],
    [(430.0, 70.0), (820.0, 80.0), (2650.0, 120.0), (3400.0, 150.0), (4500.0, 200.0)],
    [(330.0, 60.0), (700.0, 80.0), (2500.0, 120.0), (3400.0, 150.0), (4500.0, 200.0)],
];

#[derive(Clone, Copy, Default)]
struct Ring {
    a: f32,
    b: f32,
}

impl Ring {
    fn tick(&mut self, x: f32, f: f32, w: f32, rate: f32) -> f32 {
        let r = (-PI * w / rate).exp();
        let (b, c) = (2.0 * r * (TAU * f / rate).cos(), -r * r);
        let y = (1.0 - b - c) * x + b * self.a + c * self.b;
        self.b = self.a;
        self.a = y;
        y
    }
}

/// How somebody sings, moment for moment.
#[derive(Clone, Copy, Default)]
pub struct Now {
    /// MIDI note, 0 where the cords do not swing.
    pub note: f32,
    /// Place between the vowels a, e, i, o, u.
    pub vowel: f32,
    pub level: f32,
    pub breath: f32,
    /// An s.
    pub hiss: f32,
    /// Size of the throat, 1 is this singer's own.
    pub throat: f32,
}

/// Sings for `seconds` as `how` says.
pub fn sing(rate: f32, seconds: f32, how: impl Fn(f32) -> Now) -> Sound {
    let n = (seconds * rate) as usize;
    let mut out = Vec::with_capacity(n);
    let mut rng = Rng::new(77);
    let (mut phase, mut tilt, mut before) = (0f64, [0f32; 2], 0f32);
    let mut rings = [Ring::default(); 5];
    let (mut hiss, mut on) = ([0f32; 2], 0f32);
    for i in 0..n {
        let h = how(i as f32 / rate);
        let f = 440.0 * ((h.note - 69.0) / 12.0).exp2();
        let voiced = h.note > 0.0;
        on += (voiced as u8 as f32 * h.level - on) * (200.0 / rate);
        if voiced {
            phase += (f / rate) as f64;
            phase -= phase.floor();
        }
        // Blows with all overtones up to 16 kHz and none above.
        let top = (16_000f32.min(rate * 0.45) / f.max(20.0)).floor();
        let p = phase as f32;
        let s = (PI * p).sin();
        let pulse = if s.abs() < 1e-5 { 1.0 } else { ((2.0 * top + 1.0) * PI * p).sin() / ((2.0 * top + 1.0) * s) };
        let pulse = pulse * (2.0 * top + 1.0) * f / rate - f / rate;
        // The slope of the cords, and what the mouth radiates.
        let k = 1.0 - (-TAU * 320.0 / rate).exp();
        tilt[0] += (pulse - tilt[0]) * k;
        tilt[1] += (tilt[0] - tilt[1]) * k * 3.0;
        let noise = rng.both();
        let breath = noise * h.breath * (0.4 + 0.6 * (0.5 + 0.5 * (TAU * p).cos())) * 0.02;
        let flow = tilt[1] * on * 2.2;
        let mut y = (flow - before) * rate / 3000.0 + breath * h.level;
        before = flow;
        let v = h.vowel.clamp(0.0, 3.999);
        let (a, t) = (v as usize, v.fract());
        let size = if h.throat > 0.0 { h.throat } else { 1.0 };
        for (j, r) in rings.iter_mut().enumerate() {
            let (p, q) = (VOWELS[a][j], VOWELS[a + 1][j]);
            // Above the first resonance of a vowel people open their mouth, until it lies on the
            // note. Without this, high notes would drown in their own breath, which nobody sings.
            let lowest = if j == 0 && voiced { f } else { 0.0 };
            y = r.tick(y, ((p.0 + (q.0 - p.0) * t) * size).max(lowest), p.1 + (q.1 - p.1) * t, rate);
        }
        let k = 1.0 - (-TAU * 5000.0 / rate).exp();
        hiss[0] += (noise - hiss[0]) * k;
        hiss[1] += (noise - hiss[0] - hiss[1]) * k;
        out.push(y * 0.5 + (noise - hiss[0] - hiss[1]) * h.hiss * 0.12);
    }
    Sound { l: out.clone(), r: out, rate }
}

/// One line of a song, sung as people sing: a little off, sliding into the notes, with vibrato,
/// breath and an s now and then. Notes, and how far off each is in cents.
pub const SONG: [(f32, f32, f32, f32); 10] = [
    // beginning, end, note, cents off
    (0.10, 0.55, 57.0, -38.0),
    (0.55, 0.95, 60.0, 30.0),
    (0.95, 1.50, 64.0, -25.0),
    (1.70, 2.10, 62.0, 42.0),
    (2.10, 2.60, 60.0, -30.0),
    (2.60, 3.60, 64.0, 22.0),
    // These two must stay more than half a semitone apart, or nobody could tell that they are two.
    (3.85, 4.20, 65.0, -15.0),
    (4.20, 4.70, 64.0, 20.0),
    (4.70, 5.10, 62.0, -20.0),
    (5.10, 6.60, 57.0, 28.0),
];

/// Pitch of [`SONG`] at a moment, 0 between the lines. `exact` leaves out what is wrong with it.
pub fn song(t: f32, exact: bool, low: f32) -> f32 {
    let Some(k) = SONG.iter().position(|n| t >= n.0 && t < n.1) else {
        return 0.0;
    };
    let (from, to, note, off) = SONG[k];
    if exact {
        return note + low;
    }
    let first = k == 0 || (SONG[k - 1].1 - from).abs() > 1e-4;
    let x = t - from;
    // Slides from the last note, or from below.
    let start = if first { -1.6 } else { SONG[k - 1].2 + SONG[k - 1].3 / 100.0 - note - off / 100.0 };
    let slide = start * (-(x / 0.032).powi(2)).exp();
    let vibrato = if to - from > 0.45 { 0.45 * (TAU * 5.4 * x).sin() * ((x - 0.22) / 0.25).clamp(0.0, 1.0) } else { 0.0 };
    note + low + off / 100.0 + slide + vibrato + 0.05 * (TAU * 1.7 * t).sin()
}

/// The whole take. `low` moves it to another range of the voice.
pub fn take(rate: f32, low: f32) -> Sound {
    sing(rate, 7.0, |t| {
        let note = song(t, false, low);
        let gap = |a: f32, b: f32| (t > a && t < b) as u8 as f32;
        let near = SONG.iter().map(|n| ((t - n.0) / 0.03).min((n.1 - t) / 0.05)).fold(-1f32, f32::max).clamp(0.0, 1.0);
        Now {
            note,
            vowel: 2.0 + 1.9 * (t * 1.3).sin(),
            level: 0.75 + 0.25 * near,
            breath: if note > 0.0 { 0.8 } else { 0.2 },
            hiss: gap(1.54, 1.68) + gap(3.65, 3.82),
            throat: 1.0,
        }
    })
}

/// The pitch of a clean single voice near `guess` (a MIDI note), as exactly as it goes, by
/// comparing three swings. Independent of what the plugins listen with. NaN if there is none.
pub fn hear(x: &[f32], rate: f32, at: f32, guess: f32) -> f32 {
    let mut guess = guess;
    let mut found = f32::NAN;
    for _ in 0..3 {
        let p = rate / (440.0 * ((guess - 69.0) / 12.0).exp2());
        let w = (p * 3.0) as usize;
        let from = (at * rate) as i64 - (w as i64 + p as i64) / 2;
        let (lo, hi) = ((p * 0.90) as usize, (p * 1.11) as usize + 1);
        if from < 0 || from as usize + w + hi + 2 >= x.len() {
            return f32::NAN;
        }
        let from = from as usize;
        let a = &x[from..from + w];
        let score = |lag: usize| {
            let b = &x[from + lag..from + lag + w];
            let (mut c, mut e) = (0f64, 1e-12f64);
            for (p, q) in a.iter().zip(b) {
                c += (*p * *q) as f64;
                e += (*p * *p + *q * *q) as f64;
            }
            2.0 * c / e
        };
        let best = (lo..=hi).max_by(|a: &usize, b: &usize| score(*a).total_cmp(&score(*b))).unwrap_or(lo);
        if score(best) < 0.6 {
            return f32::NAN;
        }
        let (a, b, c) = (score(best - 1), score(best), score(best + 1));
        let bend = a - 2.0 * b + c;
        let lag = best as f64 + if bend < 0.0 { (0.5 * (a - c) / bend).clamp(-0.5, 0.5) } else { 0.0 };
        let new = 69.0 + 12.0 * (rate as f64 / lag / 440.0).log2() as f32;
        found = new;
        if (new - guess).abs() < 0.3 {
            break;
        }
        guess = new;
    }
    found
}

/// Smooth outline of a spectrum in dB on 60 places between 200 and 5000 Hz, for comparing
/// throats.
pub fn outline(x: &[f32], rate: f32) -> Vec<f32> {
    let n = 4096;
    let mut sum = vec![0f64; n / 2 + 1];
    let mut count = 0;
    for start in (0..x.len().saturating_sub(n)).step_by(n / 4) {
        let part: Vec<f64> = x[start..start + n].iter().map(|v| *v as f64).collect();
        for (s, a) in sum.iter_mut().zip(wright_dsp::spectrum::amplitude_spectrum(&part)) {
            *s += a * a;
        }
        count += 1;
    }
    (0..60)
        .map(|k| {
            let f = 200.0 * 25f32.powf(k as f32 / 59.0);
            let wide = (f * 0.16).max(170.0);
            let bin = |f: f32| (f * n as f32 / rate) as usize;
            let part = &sum[bin(f - wide).max(1)..=bin(f + wide)];
            10.0 * ((part.iter().sum::<f64>() / part.len() as f64 / count.max(1) as f64) + 1e-14).log10() as f32
        })
        .collect()
}

/// Average distance of two outlines in dB, after making them equally loud.
pub fn apart(a: &[f32], b: &[f32]) -> f32 {
    let n = a.len() as f32;
    let shift = a.iter().zip(b).map(|(x, y)| x - y).sum::<f32>() / n;
    a.iter().zip(b).map(|(x, y)| (x - y - shift).abs()).sum::<f32>() / n
}

/// Level of everything that is not an overtone of `note`, against the whole, in dB. For steady
/// sounds.
pub fn dirt(x: &[f32], rate: f32, hz: f32) -> f32 {
    let n = 1 << 15;
    let part: Vec<f64> = x[..n].iter().map(|v| *v as f64).collect();
    let s = wright_dsp::spectrum::amplitude_spectrum(&part);
    let (mut good, mut bad) = (1e-20f64, 1e-20f64);
    for (k, a) in s.iter().enumerate().skip(8) {
        let f = k as f32 * rate / n as f32;
        let h = (f / hz).round().max(1.0);
        if (f - h * hz).abs() < 6.0 * rate / n as f32 + h * hz * 0.0004 { good += a * a } else { bad += a * a }
    }
    10.0 * (bad / (good + bad)).log10() as f32
}

/// Chords that fit under [`SONG`], for what wants keys.
pub fn chords() -> Vec<(f32, wright_core::Event)> {
    use wright_core::Event;
    let mut all: Vec<(f32, Event)> = Vec::new();
    for (from, to, keys) in [
        (0.05, 1.6, [45u8, 60, 64]),
        (1.6, 2.6, [50, 57, 65]),
        (2.6, 3.7, [48, 55, 64]),
        (3.8, 5.05, [53, 60, 69]),
        (5.05, 7.4, [45, 57, 64]),
    ] {
        for key in keys {
            all.push((from, Event::On { key, ch: 0, vel: 0.8 }));
            all.push((to, Event::Off { key, ch: 0, vel: 0.5 }));
        }
    }
    all.sort_by(|a, b| a.0.total_cmp(&b.0));
    all
}

/// The window while the test voice sings and the host plays.
#[cfg(feature = "pictures")]
pub fn picture(spec: &'static wright_core::Spec, sound: Option<&str>, numbers: &[String]) -> wright_core::offscreen::Picture {
    use wright_core::Event;
    use wright_core::harness::{Loose, Rig};
    use wright_core::offscreen::Offscreen;
    use wright_core::ui::{Page, Window, fonts};
    let presets = (spec.presets)();
    let p = sound.map_or_else(|| presets[0].clone(), |n| presets.iter().find(|p| p.name == n).expect("a sound").clone());
    let mut rig = Rig::new(spec, 48_000.0).load(&p);
    let number = |name: &str| numbers.iter().find_map(|a| a.strip_prefix(name)?.strip_prefix('=')?.parse::<f32>().ok());
    rig.run.ctx.playing = true;
    let take = take(48_000.0, 0.0);
    let until = number("until").unwrap_or(6.2);
    let events: Vec<_> = chords().into_iter().filter(|e| e.0 < until).collect();
    if number("twice").is_some() {
        rig.play(&events, 7.0, Some(&take));
        rig.run.ctx.playing = false;
        rig.play(&[(0.0, Event::Panic)], 0.3, None);
        if spec.id == "voicewright" {
            crate::voicewright::example(&rig.shared);
        }
        rig.run.ctx.playing = true;
        rig.run.ctx.beat = 0.0;
    }
    rig.play(&events, until, Some(&take));
    let defs = rig.run.defs.clone();
    let mut link = Loose::new(&defs);
    let tables = rig.shared.arrays();
    let mut window = Window::new(spec, rig.shared.clone(), defs);
    window.load(&mut link, &p);
    for (name, t) in tables {
        rig.shared.set_array(&name, t);
    }
    if number("movement").is_some() {
        window.page = Page::Movement;
    }
    for a in numbers {
        if let Some((k, v)) = a.split_once('=') {
            window.number(Box::leak(k.to_owned().into_boxed_str()), v.parse().expect("a number"));
        }
    }
    let scale = number("scale").unwrap_or(1.0);
    let peaks: Vec<f32> = rig.shared.peaks.iter().map(|p| p.get()).collect();
    let mut off = Offscreen::new(Window::size(spec) * scale, 1.0);
    off.ctx.set_fonts(fonts());
    off.ctx.set_zoom_factor(scale);
    let mut last = None;
    for _ in 0..5 {
        for (a, b) in rig.shared.peaks.iter().zip(&peaks) {
            a.set(*b);
        }
        last = Some(off.frame(0.05, Vec::new(), |ui| window.show(ui, &mut link)));
    }
    off.draw(last.expect("there was a frame"))
}
