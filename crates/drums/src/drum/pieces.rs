//! The things a drummer hits: how each of them is built and what a blow does to it.

use crate::parts::bank::Bank;
use crate::parts::dice;
use crate::parts::grains::{Blows, Rattle, Wires};
use crate::parts::head::{Skin, Tone, shapes};
use crate::parts::plate::{Alloy, Plate};
use wright_core::SLICE;
use wright_dsp::Rng;
use wright_dsp::svf::{Svf, Tune};

pub const PIECES: usize = 14;
pub const KICK: usize = 0;
pub const SNARE: usize = 1;
pub const TOM: usize = 2;
pub const HAT: usize = 6;
pub const CRASH: usize = 7;
pub const CRASH2: usize = 8;
pub const RIDE: usize = 9;
pub const CHINA: usize = 10;
pub const SPLASH: usize = 11;
pub const COWBELL: usize = 12;
pub const TAMBOURINE: usize = 13;

pub const HEADS: &[&str] = &["Clear, single", "Coated, single", "Clear, double", "Coated, double", "Centre dot", "Oil filled", "Calfskin"];
/// Ringing, brightness, stiffness and snap of the heads.
const HEAD: [(f32, f32, f32, f32); 7] = [
    (1.0, 1.0, 0.0003, 1.0),
    (0.85, 0.8, 0.0004, 0.95),
    (0.72, 0.72, 0.0006, 0.8),
    (0.6, 0.55, 0.0007, 0.65),
    (0.7, 0.8, 0.0006, 1.15),
    (0.36, 0.4, 0.0009, 0.45),
    (0.55, 0.5, 0.0003, 0.55),
];

pub const SHELLS: &[&str] = &["Maple", "Birch", "Mahogany", "Oak", "Steel", "Brass", "Acrylic"];
/// Pitch, decay and strength of the shell, and what it does to the ringing of the head.
const SHELL: [(f32, f32, f32, f32); 7] = [
    (1.0, 0.07, 0.8, 1.0),
    (1.12, 0.055, 0.9, 0.88),
    (0.82, 0.08, 0.8, 1.08),
    (1.06, 0.06, 1.1, 0.95),
    (1.55, 0.34, 1.0, 1.05),
    (1.32, 0.26, 1.0, 1.0),
    (1.2, 0.045, 1.0, 1.1),
];
const SHELL_TONES: [f32; 12] = [410.0, 655.0, 930.0, 1240.0, 1590.0, 2010.0, 2470.0, 2980.0, 3560.0, 4180.0, 4900.0, 5700.0];

pub const STICKS: &[&str] = &["Wood tips", "Nylon tips", "Heavy sticks", "Rods", "Brushes", "Soft mallets", "Hard mallets"];
/// Contact time on a skin and on metal in ms, click, snap, and number of small blows.
const STICK: [(f32, f32, f32, f32, usize); 7] = [
    (2.4, 0.15, 1.0, 1.0, 1),
    (2.2, 0.10, 1.35, 1.05, 1),
    (3.0, 0.19, 1.0, 1.1, 1),
    (1.8, 0.22, 0.55, 0.8, 4),
    (1.2, 0.17, 0.18, 0.5, 6),
    (8.0, 4.0, 0.02, 0.05, 1),
    (4.2, 1.4, 0.1, 0.25, 1),
];

pub const BEATERS: &[&str] = &["Felt", "Wood", "Plastic", "Fleece"];
const BEATER: [(f32, f32, f32); 4] = [(5.6, 0.40, 0.55), (4.0, 1.0, 1.0), (3.6, 1.35, 1.2), (8.5, 0.08, 0.12)];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Art {
    Hit,
    /// Head and hoop at once.
    Rim,
    /// The stick lies on the head and knocks on the hoop.
    Cross,
    Edge,
    Bell,
    /// The two cymbals of a hi-hat are closed with the foot.
    Pedal,
    /// Closed and opened again at once.
    Splash,
    Choke,
    Clap,
}

/// The ten numbers a player can set for each piece, see `T` in `mod.rs`.
pub type Build = [f32; 10];

/// Who plays and with what.
#[derive(Clone, Copy, Debug)]
pub struct Touch {
    pub vel: f32,
    /// Force from the velocity and the chosen dynamics.
    pub force: f32,
    pub stick: usize,
    pub seed: u32,
    /// How much two blows differ, 0 to 1.
    pub human: f32,
    /// Samples until it lands.
    pub wait: f32,
}

/// What a piece gives to the microphones.
#[derive(Clone, Copy)]
pub struct Out {
    pub close: [f32; SLICE],
    pub under: [f32; SLICE],
    pub l: [f32; SLICE],
    pub r: [f32; SLICE],
}

impl Default for Out {
    fn default() -> Self {
        Self { close: [0.0; SLICE], under: [0.0; SLICE], l: [0.0; SLICE], r: [0.0; SLICE] }
    }
}

struct Plan {
    freq: f32,
    inches: f32,
    depth: f32,
    ring: f32,
    dull: f32,
    air: f32,
    near: f32,
    mic: f32,
    level: f32,
    snap_at: f32,
    snap: f32,
}

const PLANS: [Plan; 6] = [
    Plan {
        freq: 51.0,
        inches: 22.0,
        depth: 18.0,
        ring: 0.85,
        dull: 3.2,
        air: 1.0,
        near: 0.055,
        mic: 0.40,
        level: 1.8,
        snap_at: 2900.0,
        snap: 2.0,
    },
    Plan {
        freq: 186.0,
        inches: 14.0,
        depth: 5.5,
        ring: 0.42,
        dull: 5.0,
        air: 0.55,
        near: 0.030,
        mic: 0.70,
        level: 0.62,
        snap_at: 3300.0,
        snap: 1.5,
    },
    Plan {
        freq: 148.0,
        inches: 10.0,
        depth: 8.0,
        ring: 1.15,
        dull: 4.2,
        air: 0.4,
        near: 0.032,
        mic: 0.62,
        level: 0.80,
        snap_at: 2600.0,
        snap: 0.75,
    },
    Plan {
        freq: 118.0,
        inches: 12.0,
        depth: 9.0,
        ring: 1.30,
        dull: 4.2,
        air: 0.5,
        near: 0.034,
        mic: 0.62,
        level: 0.85,
        snap_at: 2400.0,
        snap: 0.75,
    },
    Plan {
        freq: 88.0,
        inches: 14.0,
        depth: 14.0,
        ring: 1.55,
        dull: 4.4,
        air: 0.6,
        near: 0.038,
        mic: 0.60,
        level: 0.95,
        snap_at: 2200.0,
        snap: 0.75,
    },
    Plan {
        freq: 70.0,
        inches: 16.0,
        depth: 16.0,
        ring: 1.80,
        dull: 4.6,
        air: 0.7,
        near: 0.040,
        mic: 0.60,
        level: 1.0,
        snap_at: 2000.0,
        snap: 0.75,
    },
];

const TONES: usize = 88;
const LOWER: usize = 24;

pub struct Drum {
    which: usize,
    rate: f32,
    head: Bank,
    tones: Vec<Tone>,
    count: usize,
    shell: Bank,
    knock: Bank,
    /// The lower head of a snare drum and what lies on it.
    lower: Option<(Bank, Wires)>,
    /// What the wires do to that head, a moment later.
    back: [f32; SLICE],
    blows: Blows,
    hoop: Blows,
    snap: (f32, f32, Svf),
    snap_tune: Tune,
    snap_wait: f32,
    snap_level: f32,
    build: Option<Build>,
    pub seen: bool,
    rng: Rng,
    /// A hand on the head.
    hand: f32,
    hand_time: f32,
    moved: f32,
}

impl Drum {
    pub fn new(which: usize, rate: f32) -> Self {
        Self {
            which,
            rate,
            head: Bank::new(TONES, rate),
            tones: vec![Tone::default(); TONES],
            count: 0,
            shell: Bank::new(SHELL_TONES.len(), rate),
            knock: Bank::new(8, rate),
            lower: (which == SNARE).then(|| (Bank::new(LOWER, rate), Wires::new())),
            back: [0.0; SLICE],
            blows: Blows::default(),
            hoop: Blows::default(),
            snap: (0.0, 0.0, Svf::default()),
            snap_tune: Tune::q(3000.0, 0.7, rate),
            snap_wait: 0.0,
            snap_level: 0.0,
            build: None,
            seen: false,
            rng: Rng::new(which as u32 + 41),
            hand: 1.0,
            hand_time: 0.0,
            moved: 0.0,
        }
    }

    pub fn is_quiet(&self) -> bool {
        self.head.is_quiet()
            && self.shell.is_quiet()
            && self.knock.is_quiet()
            && !self.blows.busy
            && !self.hoop.busy
            && self.snap.0 < 1e-5
            && self.snap_level == 0.0
            && self.lower.as_ref().is_none_or(|l| !l.1.busy && l.0.is_quiet())
    }

    pub fn silence(&mut self) {
        self.head.silence();
        self.shell.silence();
        self.knock.silence();
        self.blows.clear();
        self.hoop.clear();
        self.snap.0 = 0.0;
        self.snap_level = 0.0;
        if let Some((bank, wires)) = &mut self.lower {
            bank.silence();
            wires.clear();
        }
    }

    /// Lowest note in Hz with these settings.
    pub fn pitch(which: usize, b: &Build) -> f32 {
        let p = &PLANS[which.min(5)];
        p.freq * (b[1] / 12.0).exp2() / b[2]
    }

    /// Builds the drum. Returns false if it is already like this.
    pub fn build(&mut self, b: &Build) -> bool {
        if self.build.as_ref() == Some(b) {
            return false;
        }
        self.build = Some(*b);
        let p = &PLANS[self.which];
        let [_, _, size, ring, head, _, _, _, depth, shell] = *b;
        let (long, bright, stiff, _) = HEAD[(head as usize).min(6)];
        let s = SHELL[(shell as usize).min(6)];
        let freq = Self::pitch(self.which, b);
        let radius = p.inches * size * 0.0127;
        let deep = p.depth * depth * 0.0254;
        let skin = Skin {
            freq,
            radius,
            air: p.air * size,
            spring: if self.which == KICK { 0.5 } else { 1.1 } * (0.2 / deep).min(4.0) * radius / 0.15,
            other: if self.which == SNARE { 1.45 } else { 1.12 },
            ring: p.ring * long * s.3 * 12f32.powf(ring * 2.0 - 1.0) * size.sqrt(),
            dull: p.dull * bright * (0.6 + 0.8 * ring),
            stiff,
            near: p.near,
            mic: p.mic,
        };
        self.count = skin.tones(&mut self.tones);
        for (i, t) in self.tones[..self.count].iter().enumerate() {
            self.head.set(i, t.freq, t.t60);
            self.head.gain(i, t.close * p.level, t.over * p.level * 0.55);
        }
        self.head.cut(self.count);
        // Until somebody hits it, it is the air that moves it: evenly, which only round shapes feel.
        for i in 0..self.count {
            let t = self.tones[i];
            let s = &shapes()[t.shape];
            self.head.drive(i, t.share * if s.m == 0 { 1.6 / s.zero } else { 0.15 / s.zero });
        }
        let up = s.0 * (14.0 / (p.inches * size)).powf(0.7) * (p.depth / 9.0 * depth).powf(-0.25);
        for (i, f) in SHELL_TONES.iter().enumerate() {
            self.shell.set(i, f * up * (0.97 + 0.06 * dice(shell as u32, i as u32, 3)), s.1 / (1.0 + 0.09 * i as f32));
            let g = s.2 * if i % 3 == 1 { -0.075 } else { 0.06 };
            self.shell.gain(i, g, g * 0.8);
        }
        // Wood on a hoop, for sidesticks.
        for (i, (f, t, g)) in [
            (465.0, 0.06, 0.5),
            (910.0, 0.055, 0.9),
            (1440.0, 0.045, 1.0),
            (2080.0, 0.035, 0.7),
            (2950.0, 0.028, 0.6),
            (4120.0, 0.020, 0.45),
            (5600.0, 0.014, 0.35),
            (7400.0, 0.010, 0.25),
        ]
        .into_iter()
        .enumerate()
        {
            self.knock.set(i, f * (0.7 + 0.3 * s.0) * (b[1] / 24.0).exp2(), t);
            self.knock.gain(i, 0.30 * g * if i % 2 == 0 { 1.0 } else { -1.0 }, 0.22 * g);
            self.knock.drive(i, 1.0);
        }
        if let Some((lower, _)) = &mut self.lower {
            // The lower head is thin and tight.
            let under =
                Skin { freq: freq * 1.72, ring: skin.ring * 0.62, dull: 4.0, stiff: 0.0002, near: 0.03, mic: 0.65, spring: 0.0, ..skin };
            let mut t = [Tone::default(); LOWER];
            let n = under.tones(&mut t);
            for (i, t) in t[..n].iter().enumerate() {
                let s = &shapes()[t.shape];
                lower.set(i, t.freq, t.t60);
                // Air pushes on it evenly; only round shapes feel that, the others a little.
                lower.drive(i, if s.m == 0 { 1.0 / s.zero } else { 0.12 / s.zero });
                lower.gain(i, t.close * 0.22, 1.0 / t.shape.max(1) as f32);
            }
            lower.cut(n);
        }
        true
    }

    pub fn strike(&mut self, art: Art, t: &Touch, beater: usize, heel: f32) {
        let Some(b) = self.build else { return };
        let p = &PLANS[self.which];
        let kick = self.which == KICK;
        let which = self.which as u32;
        let d = |k: u32| (dice(t.seed, k, which) * 2.0 - 1.0) * t.human;
        let force = t.force * (d(1) * 0.12).exp();
        let (hard, place) = (b[6], b[5]);
        let (_, _, _, snappy) = HEAD[(b[4] as usize).min(6)];
        let ms = self.rate / 1000.0;
        let (contact, click, snap, parts) = if kick {
            let q = BEATER[beater.min(3)];
            (q.0, q.1, q.2, 1)
        } else {
            let q = STICK[t.stick.min(6)];
            (q.0, q.2, q.3, q.4)
        };
        let aim = match art {
            Art::Edge => 0.80,
            Art::Rim => 0.42 + 0.3 * place,
            _ => place,
        };
        let spot = (aim + 0.10 * d(2)).clamp(0.0, 0.97);
        // A softer tip covers more of the skin.
        let wide = contact * if kick { 0.007 } else { 0.0045 } / (p.inches * b[2] * 0.0127);
        let turn = d(3) * 0.5;
        for i in 0..self.count {
            let tone = self.tones[i];
            let s = &shapes()[tone.shape];
            let angle = (s.m as f32 * turn).cos();
            self.head.drive(i, tone.share * s.at(spot) * angle * (-(s.zero * wide).powi(2) * 0.25).exp() * 0.5);
        }
        let quick = 2f32.powf(-1.5 * (hard - 0.5) - 0.55 * (t.vel - 0.6) + 0.25 * d(4));
        let len = contact * quick * ms;
        let rim = art == Art::Rim;
        if art == Art::Cross {
            // The hand lies on the skin.
            self.hand = (-6.9 / (0.05 * self.rate)).exp();
            self.hand_time = 0.12 * self.rate;
            self.hoop.add(t.wait, 0.5 * ms, force * 0.9);
            self.blows.add(t.wait, 1.6 * ms, force * 0.16);
            return;
        }
        self.hand = 1.0;
        self.hand_time = 0.0;
        for k in 0..parts {
            // Rods and brushes arrive one wire after the other.
            let late =
                if parts > 1 { (0.5 + 0.5 * dice(t.seed, k as u32, 11)) * k as f32 * if parts > 4 { 1.7 } else { 0.9 } * ms } else { 0.0 };
            let g = force / parts as f32 * (0.7 + 0.6 * dice(t.seed, k as u32, 12));
            self.blows.add(t.wait + late, len, g * (1.0 - 0.25 * heel * kick as u8 as f32));
            if click > 0.05 {
                self.blows.add(t.wait + late, 0.35 * ms, g * 0.045 * click * (0.5 + hard));
            }
        }
        if kick && heel > 0.05 {
            // The beater stays in the skin and presses on it.
            self.hand = (-6.9 / ((1.4 - 1.15 * heel) * self.rate)).exp();
            self.hand_time = 0.2 * self.rate;
        }
        if rim {
            self.hoop.add(t.wait, 0.4 * ms, force * 0.6);
        }
        self.shell_blow(force, rim, t.wait, len);
        let loud = p.snap
            * snappy
            * snap
            * (0.35 + 1.3 * hard)
            * t.vel.powf(0.7)
            * force
            * if rim { 1.3 } else { 1.0 }
            * if art == Art::Edge { 0.7 } else { 1.0 };
        self.snap_wait = t.wait;
        self.snap_level = loud.max(1e-6);
        self.snap_tune =
            Tune::q(p.snap_at * (0.7 + 0.6 * hard) * (0.12 * d(5)).exp() * if art == Art::Rim { 1.15 } else { 1.0 }, 0.75, self.rate);
    }

    fn shell_blow(&mut self, force: f32, rim: bool, wait: f32, len: f32) {
        // A blow on the head reaches the shell too, only less.
        for i in 0..SHELL_TONES.len() {
            self.shell.drive(i, 1.0);
        }
        if !rim {
            self.hoop.add(wait, (0.35 * len).max(0.0004 * self.rate), force * 0.22);
        }
    }

    /// Lets other drums shake this one, for the buzz of the snare wires and the hum of the toms.
    pub fn process(&mut self, out: &mut Out, n: usize, wires: [f32; 3], shaken: Option<&[f32]>) {
        let Some(b) = self.build else { return };
        let mut force = [0f32; SLICE];
        let mut any = self.blows.fill(&mut force[..n]);
        if let Some(s) = shaken {
            let per = 48_000.0 / self.rate;
            for t in 0..n {
                force[t] += s[t] * per;
            }
            any |= s[..n].iter().any(|x| x.abs() > 1e-7);
        }
        let drop = b[7];
        let swing = self.head.swing();
        // Wide swings stretch the skin.
        let bend = (1.0 + drop * drop * 5.0 * swing.min(2.5)).sqrt();
        let hold = if self.hand_time > 0.0 {
            self.hand_time -= n as f32;
            self.hand
        } else {
            1.0
        };
        let (mut a, mut o) = ([0f32; SLICE], [0f32; SLICE]);
        self.head.process(any.then_some(&force[..n]), bend, hold, &mut a[..n], &mut o[..n]);
        let mut knock = [0f32; SLICE];
        let hoop = self.hoop.fill(&mut knock[..n]);
        let cross = self.hand_time > 0.0 && self.which != KICK;
        let (s, k) = (&mut self.shell, &mut self.knock);
        s.process(hoop.then_some(&knock[..n]), 1.0, 1.0, &mut a[..n], &mut o[..n]);
        k.process((hoop && cross).then_some(&knock[..n]), 1.0, 1.0, &mut a[..n], &mut o[..n]);
        if self.snap_level > 0.0 || self.snap.0 > 1e-5 {
            let keep = (-1.0 / (self.rate * if self.which == KICK { 0.0032 } else { 0.0055 })).exp();
            let scale = (self.rate / 48_000.0).sqrt() * 1.7;
            let rise = 1.0 - (-1.0 / (self.rate * 0.0003)).exp();
            for t in 0..n {
                if self.snap_level > 0.0 {
                    self.snap_wait -= 1.0;
                    if self.snap_wait <= 0.0 {
                        self.snap.0 += self.snap_level;
                        self.snap_level = 0.0;
                    }
                }
                self.snap.0 *= keep;
                self.snap.1 += (self.snap.0 - self.snap.1) * rise;
                let y = self.snap.2.tick(self.rng.both() * self.snap.1 * scale, &self.snap_tune).band;
                a[t] += y;
                o[t] += y * 0.7;
            }
            self.snap.2.settle();
        }
        if let Some((lower, strands)) = &mut self.lower {
            // The air between the heads carries the slow movement down.
            let mut air = [0f32; SLICE];
            let per = 48_000.0 / self.rate;
            for t in 0..n {
                // The others are heard here directly, as pressure on the thin lower head.
                air[t] = (a[t] * 0.085 + shaken.map_or(0.0, |s| s[t] * 180.0)) * per + self.back[t];
            }
            let (mut under, mut place) = ([0f32; SLICE], [0f32; SLICE]);
            lower.process(Some(&air[..n]), 1.0, 1.0, &mut under[..n], &mut place[..n]);
            let mut noise = [0f32; SLICE];
            if wires[0] > 0.001 {
                self.back = [0.0; SLICE];
                strands.process(&place[..n], wires[1], wires[2], self.rate, &mut noise[..n], &mut self.back[..n]);
            } else {
                self.back = [0.0; SLICE];
            }
            for t in 0..n {
                let w = noise[t] * wires[0];
                out.under[t] += under[t] + 0.5 * w;
                a[t] += 0.32 * w;
                o[t] += 0.42 * w;
            }
        }
        let mut most = 0f32;
        for t in 0..n {
            out.close[t] += a[t];
            out.l[t] += o[t];
            out.r[t] += o[t];
            most = most.max(a[t].abs());
        }
        self.moved = most.max(self.moved * 0.95);
    }

    /// Loudness a moment ago, for the picture.
    pub fn level(&self) -> f32 {
        self.moved
    }
}

pub const ALLOYS: &[&str] = &["Brilliant", "Traditional", "Dark", "Dry", "Trashy", "Heavy"];
/// Ringing, border between slow and fast loss, energy that climbs, body, bell.
const ALLOY: [(f32, f32, f32, f32, f32); 6] = [
    (1.0, 1.0, 1.0, 1.0, 1.0),
    (0.9, 0.8, 0.9, 1.1, 0.9),
    (0.75, 0.55, 0.8, 1.35, 0.7),
    (0.38, 0.7, 0.55, 0.9, 0.8),
    (0.5, 0.9, 2.0, 1.2, 0.5),
    (1.35, 1.15, 0.6, 1.1, 1.6),
];

struct Cast {
    first: f32,
    middle: f32,
    top: f32,
    ring: f32,
    dull: f32,
    wash: f32,
    bell: f32,
    bell_level: f32,
    body: f32,
    level: f32,
}

const CASTS: [Cast; 6] = [
    Cast {
        first: 250.0,
        middle: 2300.0,
        top: 18_500.0,
        ring: 3.2,
        dull: 4500.0,
        wash: 1.0,
        bell: 1150.0,
        bell_level: 0.5,
        body: 0.8,
        level: 0.72,
    },
    Cast {
        first: 95.0,
        middle: 1650.0,
        top: 17_000.0,
        ring: 5.6,
        dull: 2600.0,
        wash: 1.5,
        bell: 720.0,
        bell_level: 0.5,
        body: 1.5,
        level: 0.46,
    },
    Cast {
        first: 78.0,
        middle: 1450.0,
        top: 16_500.0,
        ring: 6.6,
        dull: 2300.0,
        wash: 1.5,
        bell: 610.0,
        bell_level: 0.5,
        body: 1.6,
        level: 0.48,
    },
    Cast {
        first: 70.0,
        middle: 1500.0,
        top: 16_500.0,
        ring: 9.5,
        dull: 2100.0,
        wash: 0.6,
        bell: 640.0,
        bell_level: 1.5,
        body: 0.8,
        level: 0.46,
    },
    Cast {
        first: 110.0,
        middle: 1300.0,
        top: 15_500.0,
        ring: 2.6,
        dull: 2500.0,
        wash: 1.6,
        bell: 520.0,
        bell_level: 0.3,
        body: 1.6,
        level: 0.46,
    },
    Cast {
        first: 230.0,
        middle: 2300.0,
        top: 17_500.0,
        ring: 1.9,
        dull: 3800.0,
        wash: 1.5,
        bell: 1250.0,
        bell_level: 0.5,
        body: 1.2,
        level: 0.56,
    },
];

pub struct Cymbal {
    which: usize,
    rate: f32,
    plate: Plate,
    blows: Blows,
    build: Option<Build>,
    pub seen: bool,
    /// How far a hi-hat is open, 0 to 1, and where it is going.
    pub open: f32,
    goal: f32,
    /// Loss per sample from a hand.
    choke: f32,
    tick: (f32, Svf),
    rng: Rng,
    rock: f32,
    moved: f32,
    puff: f32,
}

impl Cymbal {
    /// `which` counts from the hi-hat.
    pub fn new(which: usize, rate: f32) -> Self {
        Self {
            which,
            rate,
            plate: Plate::new(rate),
            blows: Blows::default(),
            build: None,
            seen: false,
            open: 0.0,
            goal: 0.0,
            choke: 1.0,
            tick: (0.0, Svf::default()),
            rng: Rng::new(which as u32 + 91),
            rock: 0.0,
            moved: 0.0,
            puff: 0.0,
        }
    }

    pub fn is_quiet(&self) -> bool {
        self.plate.is_quiet() && !self.blows.busy && self.tick.0 < 1e-5
    }

    pub fn silence(&mut self) {
        self.plate.silence();
        self.blows.clear();
        self.tick.0 = 0.0;
        self.choke = 1.0;
    }

    pub fn build(&mut self, b: &Build) -> bool {
        if self.build.as_ref() == Some(b) {
            return false;
        }
        self.build = Some(*b);
        let c = &CASTS[self.which];
        let [_, tune, size, ring, alloy, _, _, wash, thick, bell] = *b;
        let k = (alloy as usize).min(5);
        let (long, dull, climb, body, dome) = ALLOY[k];
        // Thin and large plates are lower, and give way more easily.
        let up = (tune / 12.0).exp2() * thick.powf(0.45) / size;
        self.plate.shape(&Alloy {
            first: c.first * up,
            middle: (c.middle * up.powf(0.6)).min(3600.0),
            top: c.top.min(self.rate * 0.45),
            ring: c.ring * long * 12f32.powf(ring * 2.0 - 1.0) * size.powf(1.2) * thick.powf(0.3),
            dull: c.dull * dull * up.powf(0.4) * (0.7 + 0.6 * ring),
            wash: c.wash * climb * 8f32.powf(wash * 2.0 - 1.0) / thick,
            bell: c.bell * up,
            bell_level: c.bell_level * dome * bell * 2.0,
            body: c.body * body,
            seed: self.which as u32 * 13 + k as u32 * 101 + 5,
        });
        true
    }

    pub fn strike(&mut self, art: Art, t: &Touch) {
        let Some(b) = self.build else { return };
        let c = &CASTS[self.which];
        let d = |k: u32| (dice(t.seed, k, self.which as u32 + 20) * 2.0 - 1.0) * t.human;
        let ms = self.rate / 1000.0;
        self.choke = 1.0;
        let (_, contact, click, _, parts) = STICK[t.stick.min(6)];
        let hard = b[6];
        let force = t.force * (d(1) * 0.12).exp() * c.level;
        let place = match art {
            Art::Bell => 0.0,
            Art::Edge => 0.95,
            Art::Pedal | Art::Splash => 0.7,
            _ => b[5],
        };
        self.plate.aim(place + 0.08 * d(2), t.seed);
        if matches!(art, Art::Pedal | Art::Splash) {
            // The whole rims meet, which is a longer and duller blow, with a puff of air.
            self.blows.add(t.wait, 0.5 * ms, force * 2.6);
            self.blows.add(t.wait + 1.3 * ms, 0.3 * ms, force * 1.5);
            self.puff = force * 0.25;
            return;
        }
        // The shoulder of a stick is wider than its tip, but the edge gives way.
        let wood = if art == Art::Edge {
            1.1
        } else if art == Art::Bell {
            1.4
        } else {
            0.75
        };
        let len = contact * wood * 2f32.powf(-1.6 * (hard - 0.5) - 0.5 * (t.vel - 0.6)) * ms;
        for k in 0..parts {
            let late = if parts > 1 { dice(t.seed, k as u32, 21) * k as f32 * 1.6 * ms } else { 0.0 };
            self.blows.add(
                t.wait + late,
                len,
                force / (parts as f32).sqrt() * if art == Art::Edge { 1.35 } else { 1.0 } * (0.75 + 0.5 * dice(t.seed, k as u32, 22)),
            );
        }
        self.tick.0 += click * force * (0.3 + hard) * if art == Art::Edge { 0.06 } else { 0.12 };
        self.rock = 0.5 + 0.5 * t.vel;
    }

    /// Moves the pedal; `quick` sets it at once.
    pub fn lift(&mut self, open: f32, quick: bool) {
        self.goal = open;
        if quick {
            self.open = open;
        }
    }

    pub fn choke(&mut self) {
        self.choke = (-6.9 / (0.16 * self.rate)).exp();
    }

    pub fn process(&mut self, out: &mut Out, n: usize, tight: f32) {
        let mut force = [0f32; SLICE];
        let any = self.blows.fill(&mut force[..n]);
        let mut gap = None;
        if self.which == 0 {
            // A foot is not faster than some hundredths of a second.
            let k = 1.0 - (-(n as f32) / (self.rate * 0.012)).exp();
            self.open += (self.goal - self.open) * k;
            self.plate.close(self.open, 0.11 * 6f32.powf(1.0 - 2.0 * tight));
            if self.open < 0.85 {
                gap = Some(0.05 + 5.0 * self.open * self.open);
            }
        }
        let (mut l, mut r) = ([0f32; SLICE], [0f32; SLICE]);
        self.plate.process(any.then_some(&force[..n]), self.choke, gap, &mut l[..n], &mut r[..n]);
        if self.tick.0 > 1e-5 || self.puff > 1e-5 {
            let keep = (-1.0 / (self.rate * 0.0011)).exp();
            let puff = (-1.0 / (self.rate * 0.018)).exp();
            let tune = Tune::q(if self.which == 3 { 5200.0 } else { 4200.0 }, 0.8, self.rate);
            let scale = (self.rate / 48_000.0).sqrt() * 2.0;
            for t in 0..n {
                self.tick.0 *= keep;
                self.puff *= puff;
                let y = self.tick.1.tick(self.rng.both() * (self.tick.0 + 0.3 * self.puff) * scale, &tune).band;
                l[t] += y;
                r[t] += y;
            }
            self.tick.1.settle();
        }
        let mut most = 0f32;
        for t in 0..n {
            out.close[t] += 0.5 * (l[t] + r[t]);
            out.l[t] += l[t];
            out.r[t] += r[t];
            most = most.max(l[t].abs());
        }
        self.rock *= 1.0 - n as f32 / (self.rate * 1.6);
        self.moved = most.max(self.moved * 0.97);
    }

    pub fn level(&self) -> f32 {
        self.moved
    }
}

pub const BELLS: &[&str] = &["Cowbell", "Small cowbell", "Agogo", "Woodblock", "Cha-cha bell"];
/// Partials and decays of small things on a stand.
const BELL: [([f32; 8], f32, f32); 5] = [
    ([562.0, 845.0, 1430.0, 2170.0, 2930.0, 3920.0, 5140.0, 6830.0], 0.32, 0.9),
    ([812.0, 1236.0, 2105.0, 3080.0, 4250.0, 5600.0, 7100.0, 8900.0], 0.24, 0.9),
    ([905.0, 1392.0, 2415.0, 3690.0, 5220.0, 6480.0, 8300.0, 9900.0], 0.75, 0.8),
    ([890.0, 1950.0, 3120.0, 4600.0, 6100.0, 7700.0, 9300.0, 11_000.0], 0.055, 1.6),
    ([690.0, 1020.0, 1790.0, 2560.0, 3610.0, 4720.0, 6050.0, 7900.0], 0.18, 0.9),
];

pub const JINGLES: &[&str] = &["Tambourine", "With a skin", "Shaker", "Cabasa", "Sleigh bells"];

/// Cowbell and tambourine: a few modes, hit by a stick or by many small bodies.
pub struct Small {
    pub which: usize,
    rate: f32,
    bank: Bank,
    blows: Blows,
    rattle: Rattle,
    hiss: Svf,
    build: Option<Build>,
    clap: [f32; 5],
    clap_env: f32,
    clap_force: f32,
    clap_filter: [Svf; 2],
    rng: Rng,
}

const SMALL: usize = 40;

impl Small {
    pub fn new(which: usize, rate: f32) -> Self {
        Self {
            which,
            rate,
            bank: Bank::new(SMALL, rate),
            blows: Blows::default(),
            rattle: Rattle::new(which as u32 + 3),
            hiss: Svf::default(),
            build: None,
            clap: [-1.0; 5],
            clap_env: 0.0,
            clap_force: 0.0,
            clap_filter: Default::default(),
            rng: Rng::new(5 + which as u32),
        }
    }

    pub fn is_quiet(&self) -> bool {
        self.bank.is_quiet() && !self.blows.busy && self.rattle.is_quiet() && self.clap_env < 1e-5 && self.clap.iter().all(|c| *c < 0.0)
    }

    pub fn silence(&mut self) {
        self.bank.silence();
        self.blows.clear();
        self.rattle.stop();
        self.clap_env = 0.0;
        self.clap = [-1.0; 5];
    }

    pub fn build(&mut self, b: &Build) -> bool {
        if self.build.as_ref() == Some(b) {
            return false;
        }
        self.build = Some(*b);
        let up = (b[1] / 12.0).exp2() / b[2];
        let long = 10f32.powf(b[3] * 2.0 - 1.0);
        let kind = b[4] as usize;
        if self.which == COWBELL {
            let (f, t, dull) = BELL[kind.min(4)];
            for (i, f) in f.iter().enumerate() {
                let t = t * long / (1.0 + dull * 0.35 * i as f32);
                let g = [0.9, 1.0, 0.55, 0.5, 0.35, 0.28, 0.2, 0.15][i] * (1.0 + b[9] * if i < 2 { 0.6 } else { -0.3 });
                self.bank.set(i, f * up, t);
                self.bank.gain(i, 0.34 * g * if i % 2 == 0 { 1.0 } else { -1.0 }, 0.3 * g);
            }
            self.bank.cut(8);
        } else {
            // Pairs of thin discs, each with its own modes.
            let base = [5200.0, 5200.0, 6400.0, 5600.0, 3300.0][kind.min(4)] * up;
            let t = [0.16, 0.14, 0.004, 0.006, 0.30][kind.min(4)] * long;
            for i in 0..32 {
                let d = |k: u32| dice(77 + kind as u32, i as u32, k);
                let f = base * [0.62, 1.0, 1.43, 1.95][i % 4] * (0.78 + 0.44 * d(0));
                self.bank.set(i, f.min(self.rate * 0.45), t * (0.6 + 0.8 * d(1)));
                self.bank.drive(i, 1.0);
                let g = 0.12 * (0.5 + d(2)) * if d(3) > 0.5 { 1.0 } else { -1.0 } * [0.55, 1.0, 0.9, 0.6][i % 4];
                self.bank.gain(i, g * (0.6 + 0.8 * d(4)), g * (1.4 - 0.8 * d(4)));
            }
            // The hand on the frame, or the skin.
            for (i, (f, t, g)) in [(210.0, 0.09, 1.0), (355.0, 0.07, 0.8), (520.0, 0.05, 0.6), (840.0, 0.03, 0.5)].into_iter().enumerate() {
                let body = if kind == 1 {
                    1.0
                } else if kind < 2 {
                    0.12
                } else {
                    0.0
                } * b[9]
                    * 2.0;
                self.bank.set(32 + i, f * up, t * long);
                self.bank.drive(32 + i, 0.0);
                self.bank.gain(32 + i, 0.5 * g * body, 0.5 * g * body);
            }
            self.bank.cut(36);
        }
        true
    }

    pub fn strike(&mut self, art: Art, t: &Touch) {
        let Some(b) = self.build else { return };
        let ms = self.rate / 1000.0;
        let d = |k: u32| (dice(t.seed, k, 50 + self.which as u32) * 2.0 - 1.0) * t.human;
        let force = t.force * (d(1) * 0.12).exp();
        if art == Art::Clap {
            for (k, c) in self.clap.iter_mut().enumerate() {
                *c = t.wait + (k as f32 * 9.5 + 3.0 * d(k as u32 + 3)).max(0.0) * ms + 1.0;
            }
            self.clap_force = 0.35 * force;
            self.clap_env = 0.0;
            return;
        }
        if self.which == COWBELL {
            let near = b[5];
            for i in 0..8 {
                self.bank.drive(
                    i,
                    (1.0 + 0.25 * d(10 + i as u32))
                        * if i < 2 { 0.4 + near } else { 1.3 - 0.8 * near }
                        * if art == Art::Edge && i < 2 { 0.4 } else { 1.0 },
                );
            }
            self.blows.add(t.wait, 0.7 * 3f32.powf(0.5 - b[6]) * (1.3 - 0.5 * t.vel) * ms, force);
        } else {
            let shake = b[4] >= 2.0 || art == Art::Edge;
            self.rattle.push(force * if shake { 0.18 } else { 0.12 }, if shake { (18.0 + 60.0 * b[5]) * ms } else { 2.0 * ms });
            if !shake {
                for i in 0..4 {
                    self.bank.kick(32 + i, force * 0.7);
                }
            }
        }
    }

    pub fn process(&mut self, out: &mut Out, n: usize) {
        let Some(b) = self.build else { return };
        let (mut l, mut r) = ([0f32; SLICE], [0f32; SLICE]);
        let mut force = [0f32; SLICE];
        let mut any = self.blows.fill(&mut force[..n]);
        if self.which == TAMBOURINE && !self.rattle.is_quiet() {
            any = true;
            let kind = (b[4] as usize).min(4);
            let beads = [900.0, 800.0, 2600.0, 3800.0, 1300.0][kind] * 4f32.powf(b[7] * 2.0 - 1.0);
            let fade = [0.055, 0.045, 0.028, 0.022, 0.09][kind] * 5f32.powf(b[3] * 2.0 - 1.0);
            let (keep, chance, ring) =
                ((-1.0 / (fade * self.rate)).exp(), (beads / self.rate).min(0.9), (-1.0 / (0.0004 * self.rate)).exp());
            let scale = (self.rate / 48_000.0).sqrt();
            let tune =
                Tune::q((if kind == 3 { 7600.0 } else { 6800.0 } * (b[1] / 12.0).exp2() / b[2]).min(self.rate * 0.4), 0.9, self.rate);
            let grain = if kind == 2 || kind == 3 { 2.6 } else { 0.35 };
            for t in 0..n {
                let x = self.rattle.tick(keep, chance, ring) * scale;
                force[t] += x * 0.9 * 48_000.0 / self.rate;
                let y = self.hiss.tick(x, &tune);
                let y = (y.band + 0.5 * y.high) * grain;
                l[t] += y;
                r[t] += y;
            }
            self.hiss.settle();
        }
        self.bank.process(any.then_some(&force[..n]), 1.0, 1.0, &mut l[..n], &mut r[..n]);
        if self.clap_env > 1e-5 || self.clap.iter().any(|c| *c >= 0.0) {
            // Several hands that are not quite together, then the room between them.
            let (quick, slow) = ((-1.0 / (0.0055 * self.rate)).exp(), (-1.0 / (0.045 * self.rate)).exp());
            let scale = (self.rate / 48_000.0).sqrt() * 2.2;
            let (a, c) = (Tune::q(1150.0, 1.4, self.rate), Tune::q(2600.0, 1.1, self.rate));
            for t in 0..n {
                let mut last = false;
                for (k, c) in self.clap.iter_mut().enumerate() {
                    if *c >= 0.0 {
                        *c -= 1.0;
                        if *c < 0.0 {
                            self.clap_env = self.clap_force * (0.75 + 0.1 * k as f32);
                        } else {
                            last = true;
                        }
                    }
                }
                self.clap_env *= if last { quick } else { slow };
                let x = self.rng.both() * self.clap_env * scale;
                let y = self.clap_filter[0].tick(x, &a).band + 0.7 * self.clap_filter[1].tick(x, &c).band;
                l[t] += y;
                r[t] += y;
            }
        }
        for t in 0..n {
            out.close[t] += 0.5 * (l[t] + r[t]);
            out.l[t] += l[t];
            out.r[t] += r[t];
        }
    }
}
