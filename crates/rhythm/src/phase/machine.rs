//! The machines: phasers, flangers and choruses, each with its own way to delay the sound.

use super::bells::{self, Bells};
use wright_dsp::delay::Line;
use wright_dsp::osc::sine;
use wright_dsp::soft;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sort {
    Phaser,
    Flanger,
    Chorus,
}

pub struct Build {
    pub name: &'static str,
    /// For the button.
    pub short: &'static str,
    pub sort: Sort,
    pub tip: &'static str,
}

const fn b(sort: Sort, name: &'static str, short: &'static str, tip: &'static str) -> Build {
    Build { name, short, sort, tip }
}

/// Projects save the number of a machine: new ones only at the end.
pub const BUILDS: [Build; 32] = {
    use Sort::*;
    [
        b(Phaser, "Smooth phaser", "Smooth", "Equal stages, nothing gets warm"),
        b(Phaser, "Warm phaser", "Warm", "Equal stages, each gives way a little"),
        b(Phaser, "Dirty phaser", "Dirty", "Uneven stages, every second one is driven"),
        b(Phaser, "Wide phaser", "Wide", "Stages far apart: broad, flat holes"),
        b(Phaser, "Lamp phaser", "Lamp", "Four very different stages around a slow lamp"),
        b(Phaser, "Endless phaser", "Endless", "The holes climb for ever, or fall"),
        b(Flanger, "Clean flanger", "Clean", "One short delay"),
        b(Flanger, "Tape flanger", "Tape", "Two tapes pass each other: through zero"),
        b(Flanger, "Bucket flanger", "Bucket", "A bucket chain, duller the longer it is"),
        b(Flanger, "Endless flanger", "Endless", "The comb climbs for ever, or falls"),
        b(Chorus, "Bucket chorus", "Bucket", "One voice from a bucket chain"),
        b(Chorus, "Two-sided chorus", "2 sides", "A voice for each ear, crossed over"),
        b(Chorus, "Three voices", "3 voices", "Three clean voices a third of a round apart"),
        b(Chorus, "Ensemble", "Ensemble", "Three voices with a slow and a fast wave"),
        b(Chorus, "Cloud", "Cloud", "Six voices, each at its own speed"),
        b(Chorus, "Vibrato", "Vibrato", "Only the pitch, nothing beside it"),
        b(Phaser, "Octave phaser", "Octaves", "The holes stand an octave apart"),
        b(Phaser, "Overtone phaser", "Overtone", "Holes at 1, 2, 3 and more times the first"),
        b(Phaser, "Crowded phaser", "Crowded", "All holes close together"),
        b(Phaser, "Vowel phaser", "Vowels", "The sweep says u, o, a, e, i"),
        b(Phaser, "Odd phaser", "Odd", "One stage more: the treble comes and goes"),
        b(Phaser, "Light cell phaser", "Cells", "Each cell is slower than the one before"),
        b(Phaser, "Bending phaser", "Bending", "The sound pushes the stages, by the heat"),
        b(Phaser, "Inner loop phaser", "Inner", "Feedback around the second half only"),
        b(Phaser, "Layered phaser", "Layers", "Every pair of stages is heard"),
        b(Phaser, "Stairs phaser", "Stairs", "Holes an octave apart climb for ever, or fall"),
        b(Flanger, "Crossing flanger", "Crossing", "One comb goes up while the other goes down"),
        b(Flanger, "Metal flanger", "Metal", "Phaser in the loop: rings like sheet metal"),
        b(Chorus, "Endless chorus", "Endless", "One voice a little up, one down, no wobble"),
        b(Chorus, "Turning speaker", "Speaker", "Horn and drum turn, each at its own speed"),
        b(Chorus, "Scanner vibrato", "Scanner", "Runs along the coils of an organ"),
        b(Chorus, "Double", "Double", "Long delays that drift by chance"),
    ]
};

pub const KINDS: &[&str] = &{
    let mut names = [""; BUILDS.len()];
    let mut k = 0;
    while k < BUILDS.len() {
        names[k] = BUILDS[k].name;
        k += 1;
    }
    names
};

pub const LAMP: usize = 4;
const ENDLESS: usize = 5;
pub const TAPE: usize = 7;
const ENDLESS_COMB: usize = 9;
pub const OCTAVE: usize = 16;
pub const OVERTONE: usize = 17;
pub const CROWD: usize = 18;
pub const VOWEL: usize = 19;
const ODD: usize = 20;
pub const CELLS: usize = 21;
const BEND: usize = 22;
const INNER: usize = 23;
const LAYERS: usize = 24;
pub const STAIRS: usize = 25;
const CROSSING: usize = 26;
const METAL: usize = 27;
const RISING: usize = 28;
const SPEAKER: usize = 29;
const SCANNER: usize = 30;
const DOUBLE: usize = 31;

pub const VOICES: usize = 6;

/// One bit for each phaser, because this is asked for every sample.
const PHASERS: u32 = {
    let (mut bits, mut k) = (0, 0);
    while k < BUILDS.len() {
        if matches!(BUILDS[k].sort, Sort::Phaser) {
            bits |= 1 << k;
        }
        k += 1;
    }
    bits
};

pub fn is_phaser(kind: usize) -> bool {
    PHASERS >> kind & 1 == 1
}

/// These only go up, or only down.
pub fn is_endless(kind: usize) -> bool {
    turns_the_sound(kind) || wraps(kind)
}

/// Endless machines that shift the sound before they delay it.
fn turns_the_sound(kind: usize) -> bool {
    kind == ENDLESS || kind == ENDLESS_COMB
}

/// The first number of these is a place on a circle: 1 is 0 again.
pub fn wraps(kind: usize) -> bool {
    kind == STAIRS || kind == RISING
}

pub fn has_stages(kind: usize) -> bool {
    is_phaser(kind) && kind != VOWEL || kind == METAL
}

/// How many copies of the sound a machine makes.
pub fn voices(kind: usize) -> usize {
    match kind {
        11 | CROSSING | RISING | DOUBLE => 2,
        12 | 13 => 3,
        14 => VOICES,
        _ => 1,
    }
}

/// Bucket chains and coils lose treble on the way.
fn is_dull(kind: usize) -> bool {
    matches!(kind, 8 | 10 | 11 | 13 | SCANNER)
}

/// What the place means for machines without stages, for the window.
pub fn told(kind: usize, place: f32) -> (&'static str, String) {
    let hz = |f: f32| if f < 1000.0 { format!("{f:.0} Hz") } else { format!("{:.1} kHz", f / 1000.0) };
    match kind {
        VOWEL => ("mouth", format!("x {:.2}", 1.0 / mouth(place))),
        SPEAKER => ("parted at", hz(parting(place))),
        SCANNER => ("treble to", hz(coil(place))),
        DOUBLE => ("around", format!("{:.0} ms", late(place))),
        _ if is_phaser(kind) => ("around", hz(middle(place))),
        _ if BUILDS[kind].sort == Sort::Flanger => ("around", format!("{:.2} ms", delay(place))),
        _ => ("around", format!("{:.1} ms", long_delay(place))),
    }
}

/// Middle of the phaser for a place from 0 to 1, in Hz.
pub fn middle(place: f32) -> f32 {
    60.0 * 133.0f32.powf(place)
}

/// Delay of the flangers for a place from 0 to 1, in ms. Further up is shorter, so that it sounds
/// higher, as with the phasers.
pub fn delay(place: f32) -> f32 {
    12.0 * 0.0125f32.powf(place)
}

/// The same for the choruses.
pub fn long_delay(place: f32) -> f32 {
    30.0 * 0.1f32.powf(place)
}

/// Delay of the double, in ms.
fn late(place: f32) -> f32 {
    45.0 * 0.333f32.powf(place)
}

/// How much higher than usual a mouth speaks.
fn mouth(place: f32) -> f32 {
    (1.6 * (place - 0.5)).exp2()
}

/// Where the speaker parts horn and drum, in Hz.
fn parting(place: f32) -> f32 {
    300.0 * 8.0f32.powf(place)
}

/// How much treble the coils of the scanner let through, in Hz.
fn coil(place: f32) -> f32 {
    2500.0 * 5.6f32.powf(place)
}

/// Octaves that a phaser moves to each side at full depth, and a flanger.
pub const REACH: f32 = 2.5;
pub const FLANGER_REACH: f32 = 2.0;
/// Largest way of the choruses, in ms.
pub const WAY: f32 = 5.0;

/// How the four kinds of stages lie around the middle.
fn ratios(kind: usize) -> [f32; 4] {
    match kind {
        2 => [0.9, 1.08, 0.96, 1.07],
        3 => [0.34, 0.8, 1.3, 2.83],
        // Four different capacitors at four equal light cells: 15, 220, 0.47 and 4.7 nF.
        LAMP => [0.616, 0.042, 19.7, 1.97],
        _ => [1.0; 4],
    }
}

/// Seconds in which each of the four light cells follows upwards. Down takes twice as long.
pub const CELL_TIMES: [f32; 4] = [0.006, 0.03, 0.09, 0.2];

/// The way of the scanner, in taps.
const TAPS: f32 = 8.0;
/// Longest way from tap to tap, in ms.
const TAP: f32 = 0.22;
/// Largest way of the endless chorus, in ms.
const CLIMB: f32 = 30.0;

/// Everything that moves fast: coefficients of the stages, frequencies in parts of the rate, or
/// delays in samples. The last one is the delay of the direct sound (tape), the one before how
/// dull the buckets are.
pub type Moves = [f32; 8];

/// Where the machine shall be. `sweep` gives the movement, -1 to 1, for a shift of its phase, and
/// for each of the light cells. `turns` counts the rounds since the start, downwards for a machine
/// that falls.
pub fn aim(kind: usize, side: usize, place: f32, depth: f32, sweep: &mut dyn FnMut(f64) -> f32, turns: f64, rate: f32) -> Moves {
    let mut v = [0f32; 8];
    let ms = rate / 1000.0;
    v[6] = 1.0;
    match kind {
        0..=5 | ODD | BEND | INNER | LAYERS => {
            let w = match kind {
                ENDLESS => 0.0,
                BEND => {
                    // The bias keeps it longer at the bottom.
                    let up = 0.5 + 0.5 * sweep(0.0);
                    2.0 * up * up - 1.0
                }
                _ => sweep(0.0),
            };
            let f = middle(place) * (w * depth * REACH).exp2();
            for (v, r) in v.iter_mut().zip(ratios(kind)) {
                *v = pole(f * r, rate);
            }
            if kind == BEND {
                // Bent stages push the wave to one side. This is how fast that is taken away.
                v[4] = 1.0 - (-std::f32::consts::TAU * 12.0 / rate).exp();
            }
        }
        CELLS => {
            for (k, v) in v.iter_mut().enumerate().take(4) {
                *v = pole(middle(place) * (sweep(k as f64) * depth * REACH).exp2(), rate);
            }
        }
        OCTAVE | CROWD => v[0] = middle(place) * (sweep(0.0) * depth * REACH).exp2() / rate,
        OVERTONE => v[0] = 0.35 * middle(place) * (sweep(0.0) * depth * REACH).exp2() / rate,
        VOWEL => {
            for (v, f) in v.iter_mut().zip(bells::vowel(sweep(0.0) * depth)) {
                *v = f * mouth(place) / rate;
            }
        }
        STAIRS => {
            v[0] = turns.rem_euclid(1.0) as f32;
            v[1] = middle(place) / rate;
            v[2] = 0.3 + 0.7 * depth;
        }
        CROSSING => {
            let (w, d) = (sweep(0.0) * depth * FLANGER_REACH, delay(place));
            v[0] = (d * (-w).exp2()).clamp(0.05, 25.0) * ms;
            v[1] = (1.4 * d * w.exp2()).clamp(0.05, 25.0) * ms;
        }
        METAL => {
            v[0] = (delay(place) * (-sweep(0.0) * depth * FLANGER_REACH).exp2()).clamp(0.05, 25.0) * ms;
            v[1] = pole(1400.0, rate);
        }
        RISING => {
            v[0] = turns.rem_euclid(1.0) as f32;
            v[1] = 0.5 * long_delay(place) * ms;
            v[2] = depth * CLIMB * ms;
        }
        SPEAKER => {
            // Nearest is loudest. The drum turns the other way and a little slower.
            let (horn, drum) = (sweep(0.0), turn(0.25 + 0.5 * side as f64 - 0.83 * turns));
            v[0] = (0.8 - 0.65 * depth * horn) * ms;
            v[1] = (0.8 - 0.25 * depth * drum) * ms;
            v[2] = 1.0 + 0.55 * depth * horn;
            v[3] = 1.0 + 0.4 * depth * drum;
            v[4] = 1.0 - (-std::f32::consts::TAU * parting(place) / rate).exp();
        }
        SCANNER => {
            v[0] = 0.5 * TAPS * (1.0 + sweep(0.0));
            v[1] = depth * TAP * ms;
            v[6] = 1.0 - (-std::f32::consts::TAU * coil(place) / rate).exp();
        }
        DOUBLE => {
            for (k, v) in v.iter_mut().enumerate().take(2) {
                let w = drift(1.3 * turns + 17.3 * k as f64 + 31.7 * side as f64);
                *v = (late(place) * [1.0, 0.72][k] + depth * WAY * w) * ms;
            }
        }
        6 | 8 | 9 => {
            let d = (delay(place) * (-sweep(0.0) * depth * FLANGER_REACH).exp2()).clamp(0.05, 25.0);
            v[0] = d * ms;
            if kind == 8 {
                v[6] = dull(512.0, d, rate);
            }
        }
        TAPE => {
            // Two tape machines: one stays, the other runs before and behind it.
            let d = delay(place);
            v[7] = d * ms;
            v[0] = (d * (1.0 - sweep(0.0) * depth) * ms).max(1.0);
        }
        _ => {
            let base = long_delay(place);
            let way = depth * WAY.min(base * 0.85);
            let n = voices(kind);
            for (k, v) in v.iter_mut().enumerate().take(n) {
                let w = match kind {
                    13 => 0.75 * sweep(k as f64 / 3.0) + 0.25 * turn(turns * 10.0 + k as f64 / 3.0),
                    14 => {
                        // Speeds without a common round, others on each side.
                        let own = [0.61, 1.0, 1.37, 0.83, 1.19, 1.61][k] * if side == 1 { 1.07 } else { 1.0 };
                        turn(turns * own + 0.37 * k as f64 + 0.19 * side as f64)
                    }
                    _ => sweep(k as f64 / n as f64),
                };
                *v = ((base + way * w) * ms).max(1.0);
            }
            if kind == 10 || kind == 11 || kind == 13 {
                v[6] = dull(1024.0, base, rate);
            }
        }
    }
    v
}

fn turn(x: f64) -> f32 {
    sine(x.rem_euclid(1.0) as f32)
}

/// Coefficient of a simple stage that turns by a quarter at `f`.
fn pole(f: f32, rate: f32) -> f32 {
    let t = (std::f32::consts::PI * (f / rate).clamp(0.0002, 0.46)).tan();
    (t - 1.0) / (t + 1.0)
}

/// A slow way by chance, -1 to 1, with a new goal at every whole number.
fn drift(t: f64) -> f32 {
    let goal = |k: i64| {
        let mut r = wright_dsp::Rng::new((k as u32).wrapping_mul(0x9E37_79B1) ^ 0x51f1_5e11);
        r.bits();
        r.bits();
        r.both()
    };
    let part = (t - t.floor()) as f32;
    wright_dsp::mix(goal(t.floor() as i64), goal(t.floor() as i64 + 1), part * part * (3.0 - 2.0 * part))
}

/// Delay and loudness of the two readers of a voice of the endless chorus: while one of them jumps
/// back, the other one is heard.
#[inline]
fn climbers(voice: usize, v: &Moves) -> [(f32, f32); 2] {
    [0.0, 0.5].map(|o| {
        let p = o + if voice == 0 { v[0] } else { -v[0] };
        let q = p - p.floor();
        (v[1] + v[2] * (1.0 - q), ((0.35 - (q - 0.5).abs()) * 5.0).clamp(0.0, 1.0))
    })
}

/// The two taps between which the scanner stands, and how far it is on the way to the second.
#[inline]
fn taps(v: &Moves) -> (f32, f32, f32) {
    let p = v[0].clamp(0.0, TAPS);
    let k = p.floor().min(TAPS - 1.0);
    (3.0 + k * v[1], 3.0 + (k + 1.0) * v[1], p - k)
}

/// A chain of `n` buckets that needs `d` ms passes less treble the longer it takes.
fn dull(n: f32, d: f32, rate: f32) -> f32 {
    let clock = n * 500.0 / d;
    1.0 - (-std::f32::consts::TAU * (0.4 * clock).clamp(1500.0, 20_000.0) / rate).exp()
}

/// What moves slowly.
#[derive(Clone, Copy, Debug, Default)]
pub struct Blend {
    pub feed: f32,
    pub heat: f32,
    /// How much of the treble comes round again.
    pub dark: f32,
    pub dry: f32,
    /// How loud each voice is on each side.
    pub wet: [[f32; VOICES]; 2],
}

impl Blend {
    pub fn new(kind: usize, feed: f32, heat: f32, dark: f32, spread: f32, share: f32, turned: bool, rate: f32) -> Self {
        // These two are the moving sound alone as soon as the mix is in the middle.
        let share = if matches!(kind, 13 | 15 | SPEAKER | SCANNER) { (2.0 * share).min(1.0) } else { share };
        let dry = 1.0 - share;
        // As loud as before, however the two are mixed.
        let even = 1.0 / (dry * dry + share * share + 0.6 * dry * share).sqrt();
        let lost = (1.0 - 0.55 * feed * feed).sqrt();
        // Turned round, the vowels have their hills where the others have holes.
        let sign = if turned != (kind == VOWEL) { -1.0 } else { 1.0 };
        let n = voices(kind);
        let mut wet = [[0f32; VOICES]; 2];
        let places: &[f32] = match kind {
            11 | RISING | DOUBLE => &[-1.0, 1.0],
            CROSSING => &[-0.7, 0.7],
            12 | 13 => &[-1.0, 0.0, 1.0],
            14 => &[-1.0, 0.6, -0.3, 0.3, -0.6, 1.0],
            _ => &[0.0],
        };
        for (k, p) in places.iter().enumerate() {
            let (l, r) = if n > 1 { ((1.0 - p * spread).max(0.0).sqrt(), (1.0 + p * spread).max(0.0).sqrt()) } else { (1.0, 1.0) };
            let g = share * even * lost * sign / (n as f32).sqrt();
            wet[0][k] = l * g;
            wet[1][k] = r * g;
        }
        if kind == 11 {
            // The voice of the other side comes in turned round, which opens the middle.
            wet[0][1] -= 0.4 * spread * wet[0][0];
            wet[1][0] -= 0.4 * spread * wet[1][1];
        }
        Self {
            feed: feed * 0.97,
            heat,
            dark: 1.0 - (-std::f32::consts::TAU * 20_000.0 * (0.06f32).powf(dark) / rate).exp(),
            dry: dry * even,
            wet,
        }
    }

    pub fn toward(&self, to: &Self, n: f32) -> Self {
        let way = |a: f32, b: f32| (b - a) / n;
        let mut wet = [[0f32; VOICES]; 2];
        for (d, (a, b)) in wet.iter_mut().flatten().zip(self.wet.iter().flatten().zip(to.wet.iter().flatten())) {
            *d = way(*a, *b);
        }
        Self {
            feed: way(self.feed, to.feed),
            heat: way(self.heat, to.heat),
            dark: way(self.dark, to.dark),
            dry: way(self.dry, to.dry),
            wet,
        }
    }

    pub fn step(&mut self, d: &Self) {
        self.feed += d.feed;
        self.heat += d.heat;
        self.dark += d.dark;
        self.dry += d.dry;
        for (w, d) in self.wet.iter_mut().flatten().zip(d.wet.iter().flatten()) {
            *w += d;
        }
    }
}

pub const MOST_STAGES: usize = 24;

/// Two chains whose outputs stay a quarter of a turn apart, for the endless machines.
const QUARTER: [[f32; 4]; 2] =
    [[0.692_387_8, 0.936_065_4, 0.988_229_5, 0.998_748_8], [0.402_192_1, 0.856_171_1, 0.972_290_95, 0.995_288_5]];

#[derive(Clone)]
pub struct Machine {
    /// The odd phaser has one more.
    s: [f32; MOST_STAGES + 1],
    bells: Bells,
    line: Line,
    direct: Line,
    last: f32,
    low: [f32; 3],
    quarter: [[[f32; 4]; 4]; 2],
    late: f32,
}

impl Machine {
    pub fn new(rate: f32) -> Self {
        let longest = (rate * 0.052) as usize + 16;
        Self {
            s: [0.0; MOST_STAGES + 1],
            bells: Bells::default(),
            line: Line::new(longest),
            direct: Line::new(longest),
            last: 0.0,
            low: [0.0; 3],
            quarter: [[[0.0; 4]; 4]; 2],
            late: 0.0,
        }
    }

    pub fn clear(&mut self) {
        self.s = [0.0; MOST_STAGES + 1];
        self.bells = Bells::default();
        self.line.clear();
        self.direct.clear();
        self.last = 0.0;
        self.low = [0.0; 3];
    }

    /// The sound and the same a quarter of a turn later.
    #[inline]
    fn pair(&mut self, x: f32) -> (f32, f32) {
        let mut out = [x; 2];
        for ((y, chain), c) in out.iter_mut().zip(&mut self.quarter).zip(QUARTER) {
            for (m, c) in chain.iter_mut().zip(c) {
                // Second-order all-pass: y = c^2 (x + y before the last) - x before the last.
                let v = c * c * (*y + m[3]) - m[1];
                *m = [*y, m[0], v, m[2]];
                *y = v;
            }
        }
        let first = self.late;
        self.late = out[0];
        (first, out[1])
    }

    /// `wave` is cosine and sine of the endless turn.
    #[inline]
    pub fn tick(&mut self, kind: usize, side: usize, stages: usize, x: f32, v: &Moves, m: &Blend, wave: (f32, f32)) -> f32 {
        let back = {
            // The loop: treble gets lost, and hot loops are bent before they come back.
            self.low[2] += (self.last - self.low[2]) * m.dark;
            let push = 1.0 + 5.0 * m.heat;
            m.feed * soft(self.low[2] * push) / push
        };
        if kind >= OCTAVE {
            return self.later(kind, side, stages, x, back, v, m);
        }
        let (dry, input) = if turns_the_sound(kind) {
            let (a, b) = self.pair(x);
            (a, a * wave.0 + b * wave.1)
        } else {
            (x, x)
        };
        if kind <= ENDLESS {
            let mut y = input + back;
            match kind {
                1 => {
                    let push = 1.0 + 3.0 * m.heat;
                    for (i, s) in self.s[..stages].iter_mut().enumerate() {
                        let c = v[i & 3];
                        // Each stage is an amplifier that gives way a little.
                        let u = soft(y * push * 0.7) / (push * 0.7);
                        let out = c * u + *s;
                        *s = u - c * out;
                        y = out;
                    }
                }
                2 => {
                    let push = 1.5 + 6.0 * m.heat;
                    for (i, s) in self.s[..stages].iter_mut().enumerate() {
                        let c = v[i & 3];
                        let u = if i % 2 == 0 { soft(y * push) / push } else { y };
                        let out = c * u + *s;
                        *s = u - c * out;
                        y = out;
                    }
                }
                _ => {
                    for (i, s) in self.s[..stages].iter_mut().enumerate() {
                        let c = v[i & 3];
                        let out = c * y + *s;
                        *s = y - c * out;
                        y = out;
                    }
                }
            }
            self.last = y;
            return dry * m.dry + y * m.wet[side][0];
        }
        let n = voices(kind);
        let mut out = 0.0;
        let first = self.line.curve(v[0] - 1.0);
        for k in 0..n {
            let y = if k == 0 { first } else { self.line.curve(v[k] - 1.0) };
            out += y * m.wet[side][k];
        }
        let mut into = input + back;
        if matches!(kind, 8 | 10 | 11 | 13) {
            // Buckets: the treble goes in two places, and full buckets run over softly.
            self.low[0] += (soft(into * 0.8) * 1.25 - self.low[0]) * v[6];
            into = self.low[0];
            self.low[1] += (out - self.low[1]) * v[6];
            out = self.low[1];
        }
        self.line.push(into);
        self.last = first;
        if kind == TAPE {
            let still = self.direct.curve(v[7] - 1.0);
            self.direct.push(x);
            return still * m.dry + out;
        }
        dry * m.dry + out
    }

    /// The machines that came later. On their own, so that the first ones stay as quick as they
    /// were.
    #[inline(never)]
    fn later(&mut self, kind: usize, side: usize, stages: usize, x: f32, back: f32, v: &Moves, m: &Blend) -> f32 {
        let mut y = x + back;
        match kind {
            OCTAVE | OVERTONE | CROWD | VOWEL | STAIRS => y = self.bells.tick(kind, stages, v, y),
            BEND => {
                let push = 0.5 + 5.0 * m.heat;
                for s in &mut self.s[..stages] {
                    // Never beyond 1, where a stage would ring for ever.
                    let c = v[0] + (1.0 - v[0] * v[0]) * 0.4 * soft(y * push);
                    let out = c * y + *s;
                    *s = y - c * out;
                    y = out;
                }
                self.low[0] += (y - self.low[0]) * v[4];
                y -= self.low[0];
            }
            INNER => {
                y = x;
                for (i, s) in self.s[..stages].iter_mut().enumerate() {
                    if i == stages / 2 {
                        y += back;
                    }
                    let out = v[0] * y + *s;
                    *s = y - v[0] * out;
                    y = out;
                }
            }
            LAYERS => {
                let mut all = 0.0;
                for (i, s) in self.s[..stages].iter_mut().enumerate() {
                    let out = v[0] * y + *s;
                    *s = y - v[0] * out;
                    y = out;
                    if i % 2 == 1 {
                        all += y;
                    }
                }
                self.last = y;
                return x * m.dry + all * layer(stages) * m.wet[side][0];
            }
            METAL => {
                let into = y;
                y = self.line.curve(v[0] - 1.0);
                for s in &mut self.s[..stages] {
                    let out = v[1] * y + *s;
                    *s = y - v[1] * out;
                    y = out;
                }
                self.line.push(into);
            }
            RISING => {
                let mut out = 0.0;
                for k in 0..2 {
                    let mut voice = 0.0;
                    for (d, g) in climbers(k, v) {
                        if g > 0.0 {
                            voice += self.line.curve(d - 1.0) * g;
                        }
                    }
                    if k == 0 {
                        self.last = voice;
                    }
                    out += voice * m.wet[side][k];
                }
                self.line.push(y);
                return x * m.dry + out;
            }
            SPEAKER => {
                self.low[0] += (y - self.low[0]) * v[4];
                self.line.push(y - self.low[0]);
                self.direct.push(self.low[0]);
                y = self.line.curve(v[0]) * v[2] + self.direct.curve(v[1]) * v[3];
            }
            SCANNER => {
                // Coils lose treble like buckets do.
                let (a, b, part) = taps(v);
                let first = wright_dsp::mix(self.line.curve(a - 1.0), self.line.curve(b - 1.0), part);
                self.low[0] += (soft(y * 0.8) * 1.25 - self.low[0]) * v[6];
                self.low[1] += (first - self.low[1]) * v[6];
                self.line.push(self.low[0]);
                self.last = first;
                return x * m.dry + self.low[1] * m.wet[side][0];
            }
            CROSSING | DOUBLE => {
                let (first, second) = (self.line.curve(v[0] - 1.0), self.line.curve(v[1] - 1.0));
                self.line.push(y);
                self.last = first;
                return x * m.dry + first * m.wet[side][0] + second * m.wet[side][1];
            }
            _ => {
                let stages = stages + (kind == ODD) as usize;
                for (i, s) in self.s[..stages].iter_mut().enumerate() {
                    let c = v[i & 3];
                    let out = c * y + *s;
                    *s = y - c * out;
                    y = out;
                }
            }
        }
        self.last = y;
        x * m.dry + y * m.wet[side][0]
    }

    pub fn settle(&mut self) {
        self.bells.settle();
        for s in self.s.iter_mut().chain(&mut self.low).chain(std::iter::once(&mut self.last)) {
            if s.abs() < 1e-18 || !s.is_finite() {
                *s = 0.0;
            }
        }
        for s in self.quarter.iter_mut().flatten().flatten() {
            if s.abs() < 1e-18 || !s.is_finite() {
                *s = 0.0;
            }
        }
    }
}

/// How loud each pair of stages of the layered phaser is.
fn layer(stages: usize) -> f32 {
    (stages as f32 / 2.0).powf(-0.7)
}

/// How much of the tone `f` comes out at this moment, for quiet sound: the picture in the window
/// and what the tests compare with.
pub fn response(kind: usize, side: usize, stages: usize, v: &Moves, m: &Blend, turned: f32, f: f32, rate: f32) -> f32 {
    use wright_dsp::realfft::num_complex::Complex32 as Z;
    let one = Z::new(1.0, 0.0);
    let w = std::f32::consts::TAU * f / rate;
    let back = |samples: f32| Z::from_polar(1.0, -w * samples);
    let z = back(1.0);
    let round = Z::from(m.dark) / (one - z * (1.0 - m.dark)) * m.feed * z;
    let start = if turns_the_sound(kind) { Z::from_polar(1.0, std::f32::consts::TAU * turned) } else { one };
    if is_phaser(kind) {
        let stage = |c: f32| (z + c) / (one + z * c);
        let mut chain = one;
        match kind {
            OCTAVE | OVERTONE | CROWD | VOWEL | STAIRS => chain = bells::response(kind, stages, v, z),
            BEND => chain = stage(v[0]).powu(stages as u32) * (one - Z::from(v[4]) / (one - z * (1.0 - v[4]))),
            INNER => chain = stage(v[0]).powu(stages as u32),
            LAYERS => {
                let mut all = Z::default();
                for _ in 0..stages / 2 {
                    chain *= stage(v[0]).powu(2);
                    all += chain;
                }
                return (one * m.dry + all * layer(stages) / (one - round * chain) * m.wet[side][0]).norm();
            }
            _ => {
                for (i, c) in v[..4].iter().enumerate() {
                    let n = (stages + (kind == ODD) as usize + 3 - i) / 4;
                    chain *= stage(*c).powu(n as u32);
                }
            }
        }
        if kind == INNER {
            let inner = stage(v[0]).powu((stages - stages / 2) as u32);
            return (one * m.dry + chain / (one - round * inner) * m.wet[side][0]).norm();
        }
        return (one * m.dry + chain * start / (one - round * chain) * m.wet[side][0]).norm();
    }
    match kind {
        METAL => {
            let y = back(v[0]) * ((z + v[1]) / (one + z * v[1])).powu(stages as u32);
            return (one * m.dry + y / (one - round * y) * m.wet[side][0]).norm();
        }
        RISING => {
            let voice = |k: usize| climbers(k, v).iter().map(|(d, g)| back(*d) * *g).sum::<Z>();
            let sum = voice(0) * m.wet[side][0] + voice(1) * m.wet[side][1];
            return (one * m.dry + sum / (one - round * voice(0))).norm();
        }
        SPEAKER => {
            let low = Z::from(v[4]) / (one - z * (1.0 - v[4]));
            let y = (one - low) * back(v[0]) * v[2] + low * back(v[1]) * v[3];
            return (one * m.dry + y / (one - round * y) * m.wet[side][0]).norm();
        }
        _ => {}
    }
    let dull = Z::from(v[6]) / (one - z * (1.0 - v[6]));
    let buckets = is_dull(kind);
    let inside = if buckets { dull } else { one };
    let heads = |k: usize| {
        if kind == SCANNER {
            let (a, b, part) = taps(v);
            back(a) * (1.0 - part) + back(b) * part
        } else {
            back(v[k])
        }
    };
    let first = heads(0) * inside;
    let into = start / (one - round * first);
    let sum: Z = (0..voices(kind)).map(|k| heads(k) * m.wet[side][k]).sum();
    let direct = if kind == TAPE { back(v[7]) } else { one };
    (direct * m.dry + sum * inside * inside * into).norm()
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: f32 = 96_000.0;

    fn still(kind: usize, place: f32) -> Moves {
        aim(kind, 0, place, 0.0, &mut |_| 0.0, 0.0, RATE)
    }

    fn measured(kind: usize, stages: usize, v: &Moves, m: &Blend, turned: f32, f: f32) -> f32 {
        let mut machine = Machine::new(RATE);
        let wave = ((std::f32::consts::TAU * turned).cos(), (std::f32::consts::TAU * turned).sin());
        let n = 96_000;
        let x = |k: usize| 0.001 * (std::f64::consts::TAU * f as f64 * k as f64 / RATE as f64).sin() as f32;
        let out: Vec<f64> = (0..n).map(|k| machine.tick(kind, 0, stages, x(k), v, m, wave) as f64 * 1000.0).collect();
        wright_dsp::db_to_gain(wright_dsp::spectrum::tone_level(&out[n / 2..], f as f64, RATE as f64)) as f32
    }

    #[test]
    fn the_picture_shows_what_is_heard() {
        for (kind, name) in KINDS.iter().enumerate() {
            let v = still(kind, 0.5);
            for (feed, heat) in [(0.0, 0.0), (0.6, 0.2), (-0.5, 0.0)] {
                let m = Blend::new(kind, feed, heat, 0.3, 0.7, 0.5, false, RATE);
                for f in [130.0f32, 700.0, 1900.0, 6100.0] {
                    let (drawn, real) = (response(kind, 0, 8, &v, &m, 0.2, f, RATE), measured(kind, 8, &v, &m, 0.2, f));
                    assert!((drawn - real).abs() < 0.03 + 0.03 * real, "{name}, feedback {feed}, {f} Hz: drawn {drawn:.3}, real {real:.3}");
                }
            }
        }
    }

    /// `n` equal stages have `n / 2` notches, at the middle times tan(90° (2k + 1) / n).
    #[test]
    fn notches_are_where_the_circuit_puts_them() {
        for stages in [2usize, 4, 6, 12, 24] {
            let v = still(0, 0.55);
            let m = Blend::new(0, 0.0, 0.0, 0.0, 0.0, 0.5, false, RATE);
            for k in 0..stages / 2 {
                let f = middle(0.55) * (std::f32::consts::FRAC_PI_2 * (2 * k + 1) as f32 / stages as f32).tan();
                // The corners of the stages are exact, other places move a little towards the top.
                let f = RATE / std::f32::consts::PI * ((std::f32::consts::PI * middle(0.55) / RATE).tan() * f / middle(0.55)).atan();
                if f < 20_000.0 {
                    let g = measured(0, stages, &v, &m, 0.0, f);
                    assert!(g < 0.02, "{stages} stages, notch {k} at {f:.0} Hz: {g}");
                }
            }
        }
    }

    #[test]
    fn a_flanger_has_its_notches_at_odd_halves() {
        let v = still(6, 0.4);
        let m = Blend::new(6, 0.0, 0.0, 0.0, 0.0, 0.5, false, RATE);
        let d = delay(0.4) / 1000.0;
        for k in 0..6 {
            assert!(measured(6, 4, &v, &m, 0.0, (k as f32 + 0.5) / d) < 0.03, "{k}");
            assert!(measured(6, 4, &v, &m, 0.0, (k as f32 + 1.0) / d) > 1.0, "{k}");
        }
    }

    #[test]
    fn hot_loops_stay_in_bounds() {
        let mut rng = wright_dsp::Rng::new(9);
        for kind in 0..KINDS.len() {
            for feed in [-1.0f32, 1.0] {
                let mut machine = Machine::new(RATE);
                let m = Blend::new(kind, feed, 1.0, 0.0, 1.0, 1.0, false, RATE);
                let (mut peak, mut v) = (0f32, still(kind, 0.5));
                for k in 0..60_000 {
                    let place = 0.5 + 0.5 * (k as f32 * 1e-3).sin();
                    if k % 16 == 0 {
                        v = still(kind, place);
                    }
                    peak = peak.max(machine.tick(kind, 0, 24, rng.both(), &v, &m, (1.0, 0.0)).abs());
                }
                assert!(peak.is_finite() && peak < 12.0, "{}: {peak}", KINDS[kind]);
            }
        }
    }

    fn named(name: &str) -> usize {
        KINDS.iter().position(|k| *k == name).unwrap()
    }

    fn plain(kind: usize, share: f32) -> Blend {
        Blend::new(kind, 0.0, 0.0, 0.0, 0.0, share, false, RATE)
    }

    /// Frequencies from 30 Hz to 18 kHz in steps of a hundredth of an octave.
    fn grid() -> Vec<f32> {
        (0..923).map(|k| 30.0 * (k as f32 * 0.01).exp2()).collect()
    }

    /// Where the gain is lower (or higher) than on both sides, found in the picture and heard to be
    /// there.
    fn places(kind: usize, stages: usize, v: &Moves, m: &Blend, holes: bool, limit: f32) -> Vec<f32> {
        let f = grid();
        let sign = if holes { 1.0 } else { -1.0 };
        let g: Vec<f32> = f.iter().map(|f| sign * response(kind, 0, stages, v, m, 0.0, *f, RATE)).collect();
        let found: Vec<usize> = (1..g.len() - 1).filter(|i| g[*i] < g[i - 1] && g[*i] <= g[i + 1] && g[*i] < sign * limit).collect();
        for i in &found {
            let heard = measured(kind, stages, v, m, 0.0, f[*i]);
            assert!(sign * heard < sign * limit + 0.03 + 0.05 * limit, "{} at {:.0} Hz: heard {heard}", KINDS[kind], f[*i]);
        }
        found.into_iter().map(|i| f[i]).collect()
    }

    fn near(a: &[f32], b: &[f32], by: f32) -> bool {
        a.len() == b.len() && a.iter().zip(b).all(|(a, b)| (a / b).log2().abs() < by)
    }

    #[test]
    fn holes_stand_as_the_names_say() {
        let m = middle(0.5);
        let holes = |name: &str, stages: usize| {
            let k = named(name);
            places(k, stages, &still(k, 0.5), &plain(k, 0.5), true, 0.25)
        };
        let to = |all: &[f32]| all.iter().map(|x| x * m).collect::<Vec<f32>>();
        let octaves = holes("Octave phaser", 8);
        assert!(near(&octaves, &to(&[0.125f32, 0.5, 2.0, 8.0].map(f32::sqrt)), 0.12), "{octaves:?} around {m}");
        let tones = holes("Overtone phaser", 10);
        assert!(near(&tones, &to(&[0.35, 0.70, 1.05, 1.40, 1.75]), 0.08), "{tones:?}");
        let crowd = holes("Crowded phaser", 12);
        assert!(crowd.len() == 6 && crowd[5] / crowd[0] < 2.1, "{crowd:?}");
        let usual = holes("Smooth phaser", 12);
        assert!(usual.len() == 6 && usual[5] / usual[0] > 30.0, "{usual:?}");
        // One stage more: a hole more, which lies above everything and takes the treble along.
        let odd = named("Odd phaser");
        let treble = |kind: usize| measured(kind, 4, &still(kind, 0.5), &plain(kind, 0.5), 0.0, 17_000.0);
        assert!(treble(odd) < 0.3 && treble(0) > 1.0, "{} {}", treble(odd), treble(0));
    }

    #[test]
    fn the_vowels_have_the_hills_of_a_mouth() {
        let kind = named("Vowel phaser");
        for (w, first) in [(-1.0f32, [330.0, 750.0]), (0.0, [750.0, 1200.0]), (1.0, [290.0, 2250.0])] {
            let v = aim(kind, 0, 0.5, 1.0, &mut |_| w, 0.0, RATE);
            let hills = places(kind, 4, &v, &plain(kind, 0.5), false, 1.0);
            assert!(near(&hills[..2], &first, 0.12), "sweep at {w}: {hills:?} instead of {first:?}");
            // And nothing at the very bottom.
            assert!(measured(kind, 4, &v, &plain(kind, 0.5), 0.0, 40.0) < 0.2);
        }
    }

    /// Feedback around half of the stages has half of the peaks.
    #[test]
    fn the_inner_loop_has_fewer_peaks() {
        let peaks = |name: &str| {
            let k = named(name);
            let m = Blend::new(k, 0.8, 0.0, 0.0, 0.0, 1.0, false, RATE);
            places(k, 16, &still(k, 0.5), &m, false, 1.5)
        };
        let (inner, whole) = (peaks("Inner loop phaser"), peaks("Smooth phaser"));
        assert!(inner.len() == 4 && whole.len() == 8, "{inner:?} {whole:?}");
    }

    /// The layers sing without the dry sound, where every other phaser is flat.
    #[test]
    fn layers_are_heard_alone() {
        let swing = |name: &str| {
            let k = named(name);
            let g: Vec<f32> =
                (0..40).map(|i| response(k, 0, 8, &still(k, 0.5), &plain(k, 1.0), 0.0, 100.0 * 1.13f32.powi(i), RATE)).collect();
            g.iter().fold(0f32, |a, x| a.max(*x)) / g.iter().fold(9f32, |a, x| a.min(*x))
        };
        assert!(swing("Layered phaser") > 4.0 && swing("Smooth phaser") < 1.01, "{} {}", swing("Layered phaser"), swing("Smooth phaser"));
    }

    /// All holes of the stairs climb by the same part of an octave, and after a round everything
    /// looks as before. Heard while it moves, there is no jump at the end of a round.
    #[test]
    fn the_stairs_climb_evenly() {
        let m = Blend::new(STAIRS, 0.0, 0.0, 0.0, 0.0, 0.5, false, RATE);
        let at = |t: f64| aim(STAIRS, 0, 0.5, 0.5, &mut |_| 0.0, t, RATE);
        let holes = |t: f64| -> Vec<f32> {
            places(STAIRS, 12, &at(t), &m, true, 0.25).into_iter().filter(|f| (200.0..2800.0).contains(f)).collect()
        };
        let (a, b, c) = (holes(0.0), holes(0.25), holes(1.0));
        assert!(a.len() >= 3 && near(&a, &c, 1e-3), "{a:?} {c:?}");
        let up: Vec<f32> = a.iter().map(|f| f * 0.25f32.exp2()).collect();
        let n = up.len().min(b.len());
        assert!(near(&up[..n], &b[..n], 0.05), "{up:?} {b:?}");
        for way in [1.0f64, -1.0] {
            let mut machine = Machine::new(RATE);
            let (mut last, mut most, mut v) = (0f32, 0f32, at(0.0));
            for k in 0..192_000usize {
                // Two rounds in a second, with the numbers rounded off as in the plugin.
                let to = at(way * k as f64 / 48_000.0);
                v[0] += (to[0] - v[0]).round();
                v[0] += (to[0] - v[0]) * 0.01;
                let y = machine.tick(STAIRS, 0, 12, (k as f32 * 0.02).sin() * 0.4, &v, &m, (1.0, 0.0));
                if k > 4000 {
                    most = most.max((y - last).abs());
                }
                last = y;
            }
            assert!(most < 0.4 * 0.02 * 2.0, "{most}");
        }
    }

    #[test]
    fn crossing_combs_move_apart() {
        let kind = named("Crossing flanger");
        let at = |w: f32| aim(kind, 0, 0.4, 0.5, &mut |_| w, 0.0, RATE);
        let (low, high) = (at(-0.5), at(0.5));
        assert!((low[0] / high[0]).log2() > 0.9 && (high[1] / low[1]).log2() > 0.9, "{low:?} {high:?}");
        // With one voice on the left and one on the right each comb is heard alone.
        let m = Blend { wet: [[0.7, 0.0, 0.0, 0.0, 0.0, 0.0], [0.0, 0.7, 0.0, 0.0, 0.0, 0.0]], dry: 0.7, ..plain(kind, 0.5) };
        for v in [low, high] {
            assert!(measured(kind, 4, &v, &m, 0.0, 0.5 * RATE / v[0]) < 0.03);
        }
    }

    /// The peaks of a flanger are evenly spaced, those of the metal one are not.
    #[test]
    fn metal_rings_out_of_tune() {
        let uneven = |name: &str| {
            let k = named(name);
            let m = Blend::new(k, 0.8, 0.0, 0.0, 0.0, 1.0, false, RATE);
            let p = places(k, 20, &still(k, 0.3), &m, false, 1.4);
            let gaps: Vec<f32> = p.windows(2).map(|w| w[1] - w[0]).take(16).collect();
            gaps.iter().fold(0f32, |a, x| a.max(*x)) / gaps.iter().fold(1e9f32, |a, x| a.min(*x))
        };
        // The grid is a hundredth of an octave wide, which blurs the gaps of the even one.
        assert!(uneven("Metal flanger") > 1.6 && uneven("Clean flanger") < 1.2, "{} {}", uneven("Metal flanger"), uneven("Clean flanger"));
    }

    /// A tone that comes out bent by its own size: the bending phaser adds an even harmonic.
    #[test]
    fn the_sound_bends_the_stages() {
        let second = |name: &str, size: f32| {
            let k = named(name);
            let (v, m) = (still(k, 0.5), Blend::new(k, 0.0, 0.7, 0.0, 0.0, 0.5, false, RATE));
            let mut machine = Machine::new(RATE);
            let x = |i: usize| size * (std::f64::consts::TAU * 400.0 * i as f64 / RATE as f64).sin() as f32;
            let y: Vec<f64> = (0..96_000).map(|i| machine.tick(k, 0, 6, x(i), &v, &m, (1.0, 0.0)) as f64).collect();
            let level = |f: f64| wright_dsp::spectrum::tone_level(&y[48_000..], f, RATE as f64);
            level(800.0) - level(400.0)
        };
        let (bent, soft, smooth) = (second("Bending phaser", 0.25), second("Bending phaser", 0.01), second("Smooth phaser", 0.25));
        assert!(bent > -30.0 && soft < bent - 15.0 && smooth < -80.0, "{bent} {soft} {smooth}");
    }

    /// The treble flutters between the taps of the scanner, the bass does not.
    #[test]
    fn the_scanner_flutters_in_the_treble() {
        let kind = named("Scanner vibrato");
        let swing = |f: f32| {
            let g: Vec<f32> = (0..64)
                .map(|i| {
                    let v = aim(kind, 0, 1.0, 0.8, &mut |_| i as f32 / 32.0 - 1.0, 0.0, RATE);
                    response(kind, 0, 4, &v, &plain(kind, 1.0), 0.0, f, RATE)
                })
                .collect();
            g.iter().fold(9f32, |a, x| a.min(*x)) / g.iter().fold(0f32, |a, x| a.max(*x))
        };
        assert!(swing(200.0) > 0.98 && swing(2600.0) < 0.2, "{} {}", swing(200.0), swing(2600.0));
    }

    /// How a machine colours quiet tones at three places
    /// of the sweep, with and without feedback, on both sides.
    fn mark(kind: usize) -> Vec<f32> {
        let mut out = Vec::new();
        for (w, feed, share) in [(0.0f32, 0.0, 0.5), (0.8, 0.0, 0.5), (-0.7, 0.7, 0.5), (0.3, 0.6, 1.0)] {
            for side in 0..2 {
                let cells = [w, 0.8 * w, 0.4 * w, 0.2 * w];
                let v = aim(kind, side, 0.5, 0.5, &mut |s| if kind == CELLS { cells[s as usize] } else { w * (1.0 - s as f32) }, 0.3, RATE);
                let m = Blend::new(kind, feed, 0.2, 0.2, 0.6, share, false, RATE);
                out.extend((0..48).map(|k| response(kind, side, 6, &v, &m, 0.3, 60.0 * (k as f32 / 6.0).exp2(), RATE)));
            }
        }
        out
    }

    /// The harmonics that it adds to a loud tone, in dB.
    fn dirt(kind: usize) -> [f64; 3] {
        let (v, m) = (still(kind, 0.5), Blend::new(kind, 0.3, 0.6, 0.2, 0.6, 0.5, false, RATE));
        let mut machine = Machine::new(RATE);
        let y: Vec<f64> = (0..48_000)
            .map(|i| machine.tick(kind, 0, 6, 0.5 * (std::f32::consts::TAU * 0.01 * i as f32).sin(), &v, &m, (1.0, 0.0)) as f64)
            .collect();
        [2.0, 3.0, 4.0].map(|h| wright_dsp::spectrum::tone_level(&y[24_000..], 960.0 * h, RATE as f64).max(-70.0))
    }

    fn apart(a: &[f32], b: &[f32]) -> f32 {
        (a.iter().zip(b).map(|(a, b)| (a - b) * (a - b)).sum::<f32>() / a.len() as f32).sqrt()
    }

    #[test]
    fn no_two_machines_measure_the_same() {
        let (marks, dirts): (Vec<_>, Vec<_>) = (0..KINDS.len()).map(|k| (mark(k), dirt(k))).unzip();
        let mut alike = Vec::new();
        for a in 0..KINDS.len() {
            for b in 0..a {
                let far = apart(&marks[a], &marks[b]);
                let dirt = dirts[a].iter().zip(dirts[b]).map(|(a, b)| (a - b).abs()).fold(0.0, f64::max);
                if far < 0.08 && dirt < 6.0 {
                    alike.push((KINDS[a], KINDS[b], far, dirt));
                }
            }
        }
        assert!(alike.is_empty(), "{alike:#?}");
    }

    #[test]
    fn no_two_styles_measure_the_same() {
        use crate::phase::styles::STYLES;
        let marks: Vec<Vec<f32>> = STYLES
            .iter()
            .map(|s| {
                let [stages, place, depth, feed, heat, dark, spread, mix, turned] = s.set;
                // Alone, some only move the pitch. Next to the dry sound the difference can be seen.
                let mix = if mix > 0.95 { 0.3 } else { mix };
                let mut out = Vec::new();
                for t in [0.0f32, 0.25, 0.5, 0.75] {
                    let mut wave = |s: f64| sine(t + s as f32);
                    let turns = if turned > 0.5 && wraps(s.kind) { -(t as f64) } else { t as f64 };
                    let v = aim(s.kind, 0, place, depth, &mut wave, turns, RATE);
                    let flip = turned > 0.5 && !is_endless(s.kind);
                    let m = Blend::new(s.kind, feed, heat, dark, spread, mix, flip, RATE);
                    let spin = if turned > 0.5 { -t } else { t };
                    out.extend((0..60).map(|k| response(s.kind, 0, stages as usize, &v, &m, spin, 50.0 * (k as f32 / 7.0).exp2(), RATE)));
                }
                out
            })
            .collect();
        let mut alike = Vec::new();
        for a in 0..STYLES.len() {
            for b in 0..a {
                let far = apart(&marks[a], &marks[b]);
                if far < 0.15 || STYLES[a].name == STYLES[b].name {
                    alike.push((STYLES[a].name, STYLES[b].name, far));
                }
            }
        }
        assert!(alike.is_empty(), "{alike:#?}");
        // Each machine has a style.
        assert!((0..KINDS.len()).all(|k| STYLES.iter().any(|s| s.kind == k)));
    }
}
