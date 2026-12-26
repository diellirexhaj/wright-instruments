//! The sounds of Wavewright. In all of them the first macro opens or closes the sound, the
//! second one makes it move more, and the wheel does what fits.

use super::osc::warp;
use super::table::number;
use super::{ALL, ARP, CHAIN, ENV, F, FILTER, LFO, MATRIX, O, OSC, P, WAVES, src};
use crate::kit::arp::{A, LANES, LONGEST};
use crate::kit::chain::{K, beat, fx};
use crate::kit::env::E;
use crate::kit::filter::kind;
use crate::kit::lfo::L;
use crate::kit::sound::Make;
use wright_core::Preset;
use wright_core::common::{C, SYNC};

struct S(Make);

fn new(bank: &str, name: &str) -> S {
    S(Make::new(bank, name, ALL.len(), MATRIX))
}

/// Number of a length of time in the list of beats.
fn sync(name: &str) -> f32 {
    SYNC.iter().position(|s| *s == name).unwrap_or_else(|| panic!("there is no beat {name:?}")) as f32
}

/// Controls that are often moved.
const fn a(o: O) -> usize {
    OSC + o as usize
}
const fn b(o: O) -> usize {
    OSC + O::N + o as usize
}
const fn c(o: O) -> usize {
    OSC + 2 * O::N + o as usize
}
const fn f1(f: F) -> usize {
    FILTER + f as usize
}
const fn f2(f: F) -> usize {
    FILTER + F::N + f as usize
}
/// Knob of an effect; places count from 0.
const fn fx_at(place: usize, k: K) -> usize {
    CHAIN + place * K::N + k as usize
}
const LFO1: usize = src::LFO;
const LFO2: usize = src::LFO + 1;
const LFO3: usize = src::LFO + 2;
const ENV2: usize = src::ENV + 1;
const ENV3: usize = src::ENV + 2;
const M1: usize = src::MACRO;
const M2: usize = src::MACRO + 1;

impl S {
    #[inline(never)]
    fn osc(self, k: usize, table: &str, v: &[(O, f32)]) -> Self {
        let at = OSC + k * O::N;
        S(self.0.group(at, &[(O::ON, 1.0), (O::TABLE, number(table))]).group(at, v))
    }
    #[inline(never)]
    fn a(self, table: &str, v: &[(O, f32)]) -> Self {
        self.osc(0, table, v)
    }
    #[inline(never)]
    fn b(self, table: &str, v: &[(O, f32)]) -> Self {
        self.osc(1, table, v)
    }
    #[inline(never)]
    fn c(self, table: &str, v: &[(O, f32)]) -> Self {
        self.osc(2, table, v)
    }
    /// Copies side by side: number, detune, blend, width.
    #[inline(never)]
    fn many(self, k: usize, copies: f32, detune: f32, blend: f32, width: f32) -> Self {
        S(self.0.group(OSC + k * O::N, &[(O::COPIES, copies), (O::DETUNE, detune), (O::BLEND, blend), (O::WIDTH, width)]))
    }
    #[inline(never)]
    fn sub(self, shape: f32, octave: f32, level: f32) -> Self {
        self.p(&[(P::SUB, 1.0), (P::SUB_SHAPE, shape), (P::SUB_OCT, octave), (P::SUB_LEVEL, level), (P::SUB_TO, 3.0)])
    }
    #[inline(never)]
    fn noise(self, kind: f32, level: f32, colour: f32) -> Self {
        self.p(&[(P::NOISE, 1.0), (P::NOISE_KIND, kind), (P::NOISE_LEVEL, level), (P::NOISE_COLOUR, colour)])
    }
    /// Kind, corner, resonance and how far the second envelope opens it.
    #[inline(never)]
    fn filter(self, k: usize, kind: usize, hz: f32, res: f32, env: f32, v: &[(F, f32)]) -> Self {
        let at = FILTER + k * F::N;
        S(self.0.group(at, &[(F::ON, 1.0), (F::KIND, kind as f32), (F::HZ, hz), (F::RES, res), (F::BY_ENV, env)]).group(at, v))
    }
    #[inline(never)]
    fn f1(self, kind: usize, hz: f32, res: f32, env: f32, v: &[(F, f32)]) -> Self {
        self.filter(0, kind, hz, res, env, v)
    }
    #[inline(never)]
    fn f2(self, kind: usize, hz: f32, res: f32, env: f32, v: &[(F, f32)]) -> Self {
        self.filter(1, kind, hz, res, env, v)
    }
    #[inline(never)]
    fn open(self) -> Self {
        self.values(&[(f1(F::ON), 0.0)])
    }
    /// Envelope `k` from 1 on.
    #[inline(never)]
    fn env(self, k: usize, attack: f32, decay: f32, sustain: f32, release: f32) -> Self {
        S(self.0.group(ENV + (k - 1) * E::N, &[(E::ATTACK, attack), (E::DECAY, decay), (E::SUSTAIN, sustain), (E::RELEASE, release)]))
    }
    /// Slow wave `k` from 1 on. The speed is a number of turns in a second or a beat.
    #[inline(never)]
    fn lfo(self, k: usize, wave: &str, speed: Speed, v: &[(L, f32)]) -> Self {
        let at = LFO + (k - 1) * L::N;
        let m = match speed {
            Hz(f) => self.0.group(at, &[(L::RATE, f)]),
            Beat(b) => self.0.group(at, &[(L::SYNC, sync(b))]),
        };
        let m = match wave {
            "Chance" => m.group(at, &[(L::KIND, 1.0)]),
            "Drift" => m.group(at, &[(L::KIND, 2.0)]),
            "Chaos" => m.group(at, &[(L::KIND, 3.0)]),
            _ => m.wave(WAVES[k - 1], wave),
        };
        S(m.group(at, v))
    }
    #[inline(never)]
    fn lfo_steps(self, k: usize, heights: &[f32], beat: &'static str) -> Self {
        let at = LFO + (k - 1) * L::N;
        S(self.0.group(at, &[(L::SYNC, sync(beat))]).steps(WAVES[k - 1], heights))
    }
    #[inline(never)]
    fn link(self, from: usize, to: usize, amount: f32) -> Self {
        S(self.0.link(from, to, amount))
    }
    #[inline(never)]
    fn via(self, from: usize, to: usize, amount: f32, via: usize) -> Self {
        S(self.0.link_by(from, to, amount, via, 0))
    }
    #[inline(never)]
    fn p(self, v: &[(P, f32)]) -> Self {
        S(self.0.group(0, v))
    }
    #[inline(never)]
    fn values(self, v: &[(usize, f32)]) -> Self {
        S(self.0.set(v))
    }
    /// Effect at a place from 1 on, with its three knobs and the mix.
    #[inline(never)]
    fn fx(self, place: usize, kind: usize, one: f32, two: f32, three: f32, mix: f32) -> Self {
        S(self
            .0
            .group(CHAIN + (place - 1) * K::N, &[(K::KIND, kind as f32), (K::ONE, one), (K::TWO, two), (K::THREE, three), (K::MIX, mix)]))
    }
    #[inline(never)]
    fn rack(self, v: &[(C, f32)]) -> Self {
        S(self.0.fx(v))
    }
    #[inline(never)]
    fn hall(self, decay: f32, mix: f32) -> Self {
        self.rack(&[(C::REVERB, 1.0), (C::REVERB_KIND, 2.0), (C::REVERB_DECAY, decay), (C::REVERB_MIX, mix)])
    }
    #[inline(never)]
    fn echo(self, beat: &str, back: f32, mix: f32) -> Self {
        self.rack(&[(C::DELAY, 1.0), (C::DELAY_KIND, 2.0), (C::DELAY_SYNC, sync(beat)), (C::DELAY_BACK, back), (C::DELAY_MIX, mix)])
    }
    #[inline(never)]
    fn chorus(self, mix: f32) -> Self {
        self.rack(&[(C::CHORUS, 1.0), (C::CHORUS_KIND, 1.0), (C::CHORUS_MIX, mix)])
    }
    #[inline(never)]
    fn mono(self, glide: f32) -> Self {
        self.p(&[(P::VOICE_MODE, 2.0), (P::GLIDE, glide)])
    }
    /// One voice whose envelopes begin again with every key.
    #[inline(never)]
    fn solo(self, glide: f32) -> Self {
        self.p(&[(P::VOICE_MODE, 1.0), (P::GLIDE, glide)])
    }
    /// Order, beat, octaves, length and the loudness and pitch of the steps.
    #[inline(never)]
    fn arp(self, mode: f32, beat: &str, octaves: f32, gate: f32, level: &[f32], pitch: &[f32]) -> Self {
        let fill = |v: &[f32]| (0..LONGEST).map(|k| v[k % v.len()]).collect::<Vec<_>>();
        let steps = level.len().max(pitch.len()) as f32;
        let m = self
            .0
            .group(ARP, &[(A::ON, 1.0), (A::MODE, mode), (A::RATE, sync(beat)), (A::OCTAVES, octaves), (A::GATE, gate), (A::STEPS, steps)]);
        S(m.array(LANES[0].0, fill(level)).array(LANES[1].0, fill(pitch)))
    }
    #[inline(never)]
    fn level(self, db: f32) -> Preset {
        self.p(&[(P::LEVEL, db)]).0.p
    }
}

enum Speed {
    Hz(f32),
    Beat(&'static str),
}
use Speed::{Beat, Hz};

/// Keeps every sound a function of its own. All of them in one take the compiler many minutes.
#[inline(never)]
fn one(sound: impl Fn() -> Preset) -> Preset {
    sound()
}

/// Saw, square, triangle and sine in one table: 0, 0.25, 0.5 and 0.75 are sine, triangle, saw, square.
const SHAPES: &str = "Basic shapes";
const SAW: f32 = 0.5;
const SQUARE: f32 = 0.75;
const TRIANGLE: f32 = 0.25;

/// What many basses have in common. All of them sound an octave below the key.
impl S {
    /// The same wave twice in the middle, one too low and one too high by so many cents.
    #[inline(never)]
    fn pair(self, table: &str, place: f32, cents: f32, level: f32) -> Self {
        let set = |fine: f32| [(O::OCTAVE, -1.0), (O::PLACE, place), (O::FINE, fine), (O::LEVEL, level)];
        self.a(table, &set(-cents)).b(table, &set(cents))
    }
    /// A sine for the bottom, which nothing bends or filters.
    #[inline(never)]
    fn bottom(self, level: f32) -> Self {
        self.sub(0.0, -1.0, level)
    }
    /// The second filter keeps the lowest part of the oscillators away from that sine.
    #[inline(never)]
    fn floor(self, hz: f32) -> Self {
        self.f2(kind::HIGH12, hz, 0.0, 0.0, &[(F::KEYS, 0.0)]).p(&[(P::ROW, 1.0)])
    }
    /// The second filter behind the first one.
    #[inline(never)]
    fn then(self, kind: usize, hz: f32, res: f32, v: &[(F, f32)]) -> Self {
        self.f2(kind, hz, res, 0.0, v).p(&[(P::ROW, 1.0)])
    }
    /// Where the two macros and the wheel go.
    #[inline(never)]
    fn hands(self, one: (usize, f32), two: (usize, f32), wheel: (usize, f32)) -> Self {
        self.link(M1, one.0, one.1).link(M2, two.0, two.1).link(src::WHEEL, wheel.0, wheel.1)
    }
    /// The lows go into the middle.
    #[inline(never)]
    fn narrow(self, place: usize, width: f32) -> Self {
        self.fx(place, fx::WIDTH, width, 0.55, 0.5, 1.0)
    }
}

/// Waves that beat against each other above a bottom that stands still. The second macro lets
/// them beat faster or move further.
#[rustfmt::skip]
fn reeses(v: &mut Vec<Preset>) {
    use O::*;
    const R: &str = "Reese basses";
    const HZ: usize = f1(F::HZ);
    const HZ2: usize = f2(F::HZ);
    v.push(one(|| new(R, "Two slow saws").pair(SHAPES, SAW, 7.0, 0.7).bottom(0.75).f1(kind::LADDER, 520.0, 0.1, 0.0, &[(F::DRIVE, 0.2)]).floor(95.0).hands((HZ, 0.35), (b(FINE), 0.08), (HZ, 0.25)).mono(0.05).level(9.3)));
    v.push(one(|| new(R, "Three loose saws").pair(SHAPES, SAW, 13.0, 0.65).c(SHAPES, &[(OCTAVE, -1.0), (PLACE, SAW), (FINE, 4.0), (LEVEL, 0.6)]).bottom(0.8).f1(kind::LOW24, 1300.0, 0.15, 0.0, &[]).floor(110.0).hands((HZ, 0.3), (c(FINE), 0.12), (f1(F::RES), 0.5)).mono(0.04).level(8.8)));
    v.push(one(|| new(R, "Jungle cellar").pair(SHAPES, SAW, 15.0, 0.75).bottom(0.8).f1(kind::LADDER18, 250.0, 0.2, 0.0, &[(F::DRIVE, 0.6), (F::MORE, 0.5)]).floor(70.0).lfo(1, "Drift", Hz(0.4), &[]).link(LFO1, HZ, 0.07).hands((HZ, 0.35), (b(FINE), 0.1), (HZ, 0.3))
        .fx(1, fx::TUBE, 0.35, 0.6, 0.45, 0.7).mono(0.06).level(7.2)));
    v.push(one(|| new(R, "Neuro notches").pair("High-pass saw", 0.22, 17.0, 0.75).bottom(0.75).f1(kind::NOTCHES, 620.0, 0.55, 0.0, &[(F::MORE, 0.35), (F::DRIVE, 0.2)]).then(kind::LADDER, 1900.0, 0.2, &[(F::DRIVE, 0.4)]).lfo(1, "Sine", Beat("1/2"), &[]).lfo(2, "Triangle", Beat("1 bar"), &[])
        .link(LFO1, HZ, 0.18).link(LFO2, f1(F::MORE), 0.3).hands((HZ2, 0.25), (f1(F::RES), 0.4), (HZ, 0.3)).fx(1, fx::BANDS, 0.5, 0.35, 0.5, 0.8).fx(2, fx::CLIP, 0.3, 0.5, 0.7, 0.7).narrow(3, 0.55).mono(0.03).level(8.0)));
    v.push(one(|| new(R, "Moving band").pair("High-pass saw", 0.12, 11.0, 0.8).bottom(0.85).f1(kind::BAND24, 430.0, 0.45, 0.0, &[(F::MIX, 0.92)]).lfo(1, "Triangle", Beat("2 bars"), &[]).link(LFO1, HZ, 0.17).hands((HZ, 0.3), (f1(F::RES), 0.35), (HZ, 0.3)).mono(0.05).level(8.7)));
    v.push(one(|| new(R, "Comb walk").pair(SHAPES, SAW, 9.0, 0.6).bottom(0.8).f1(kind::COMB, 210.0, 0.62, 0.0, &[(F::MORE, 0.35), (F::KEYS, 0.0)]).floor(120.0).lfo(1, "Drift", Hz(0.35), &[]).lfo(2, "Sine", Hz(0.13), &[]).link(LFO1, HZ, 0.12).link(LFO2, HZ, 0.1)
        .hands((f1(F::MORE), -0.3), (f1(F::RES), 0.3), (HZ, 0.3)).mono(0.05).level(7.6)));
    v.push(one(|| new(R, "Phaser floor").pair("High-pass saw", 0.16, 10.0, 0.7).bottom(0.8).f1(kind::PHASER8, 420.0, 0.55, 0.0, &[(F::MORE, 0.35), (F::KEYS, 0.1)]).then(kind::LOW24, 1500.0, 0.1, &[]).lfo(1, "Sine", Hz(0.21), &[]).link(LFO1, HZ, 0.2).hands((HZ2, 0.3), (f1(F::RES), 0.4), (HZ, 0.35)).mono(0.05).level(9.8)));
    v.push(one(|| new(R, "Vacuum cleaner").a("Three saws", &[(OCTAVE, -1.0), (PLACE, 0.35), (LEVEL, 0.65)]).many(0, 3.0, 0.45, 1.0, 0.5).b("Pulse width", &[(OCTAVE, -1.0), (PLACE, 0.25), (LEVEL, 0.55), (FINE, 9.0)]).c(SHAPES, &[(PLACE, SAW), (LEVEL, 0.45), (FINE, -12.0)])
        .f1(kind::LOW24, 2600.0, 0.15, 0.0, &[]).floor(140.0).bottom(0.85).env(3, 0.0, 0.14, 0.0, 0.1).link(ENV3, P::TUNE as usize, -0.11).lfo(1, "Sine", Hz(4.6), &[]).link(LFO1, b(PLACE), 0.22).hands((HZ, 0.25), (a(DETUNE), 0.3), (P::TUNE as usize, 0.25))
        .fx(1, fx::COPIES, 0.6, 0.35, 0.3, 0.5).narrow(2, 0.5).mono(0.07).level(8.3)));
    v.push(one(|| new(R, "Wide above, narrow below").a(SHAPES, &[(OCTAVE, -1.0), (PLACE, SAW), (LEVEL, 0.7)]).many(0, 7.0, 0.46, 1.0, 1.0).b("Saw and octave", &[(OCTAVE, -1.0), (PLACE, 0.5), (LEVEL, 0.5)]).many(1, 4.0, 0.38, 1.0, 0.8).f1(kind::LOW24, 3800.0, 0.1, 0.0, &[]).floor(170.0).bottom(0.9)
        .hands((HZ, 0.3), (a(DETUNE), 0.3), (HZ, 0.25)).narrow(1, 0.7).mono(0.05).level(6.5)));
    v.push(one(|| new(R, "Drill slide").pair("Sine to saw", 0.95, 9.0, 0.6).sub(0.0, -1.0, 0.85).f1(kind::LADDER, 800.0, 0.35, 0.22, &[(F::DRIVE, 0.35)]).floor(90.0).env(1, 0.0, 1.8, 0.75, 0.1).env(2, 0.0, 0.4, 0.2, 0.1).hands((HZ, 0.35), (fx_at(0, K::ONE), 0.4), (HZ, 0.3)).fx(1, fx::TUBE, 0.6, 0.6, 0.6, 0.8).mono(0.16).level(3.9)));
    v.push(one(|| new(R, "Garage two step").pair("Saw to square", 0.75, 14.0, 0.65).bottom(0.7).f1(kind::LADDER, 330.0, 0.35, 0.3, &[(F::DRIVE, 0.25)]).floor(100.0).env(1, 0.0, 0.7, 0.8, 0.06).env(2, 0.0, 0.22, 0.3, 0.1).lfo(1, "Triangle", Hz(0.5), &[]).link(LFO1, a(PLACE), 0.2)
        .hands((HZ, 0.35), (b(FINE), 0.1), (f1(F::RES), 0.35)).solo(0.0).level(4.3)));
    v.push(one(|| new(R, "Growl in triplets").a("Growl", &[(OCTAVE, -1.0), (PLACE, 0.4), (LEVEL, 0.7), (FINE, -10.0)]).b("Snarl", &[(OCTAVE, -1.0), (PLACE, 0.35), (LEVEL, 0.55), (FINE, 12.0)]).bottom(0.9).f1(kind::DIRTY, 900.0, 0.45, 0.0, &[(F::DRIVE, 0.3)]).then(kind::VOWELS, 1000.0, 0.4, &[(F::MIX, 0.5), (F::MORE, 0.4)])
        .lfo(1, "Sine", Beat("1/4 T"), &[(L::MODE, 1.0)]).link(LFO1, a(PLACE), 0.38).link(LFO1, HZ, 0.2).link(LFO1, f2(F::MORE), 0.35).hands((HZ, 0.3), (b(PLACE), 0.5), (a(PLACE), 0.4)).fx(1, fx::BANDS, 0.6, 0.3, 0.55, 0.85).fx(2, fx::CLIP, 0.35, 0.6, 0.75, 0.6).narrow(3, 0.5).mono(0.04).level(3.3)));
    v.push(one(|| new(R, "Liquid evening").pair("Sine to saw", 0.3, 6.0, 0.7).c(SHAPES, &[(OCTAVE, 0.0), (PLACE, TRIANGLE), (FINE, 5.0), (LEVEL, 0.35)]).bottom(0.85).f1(kind::LOW12, 640.0, 0.05, 0.0, &[]).floor(135.0).env(1, 0.02, 0.8, 0.9, 0.3).lfo(1, "Sine", Hz(0.18), &[]).link(LFO1, HZ, 0.08)
        .hands((HZ, 0.35), (c(LEVEL), 0.4), (HZ, 0.25)).fx(1, fx::COPIES, 0.45, 0.35, 0.4, 0.45).narrow(2, 0.6).mono(0.07).level(6.4)));
    v.push(one(|| new(R, "Techno rumble").pair(SHAPES, SAW, 6.0, 0.75).bottom(0.6).noise(2.0, 0.55, 0.5).f1(kind::LOW24, 230.0, 0.25, 0.0, &[(F::DRIVE, 0.3)]).floor(60.0).lfo(1, "Chaos", Hz(0.8), &[]).link(LFO1, HZ, 0.09).hands((HZ, 0.35), (fx_at(1, K::MIX), 0.4), (HZ, 0.3))
        .fx(1, fx::TUBE, 0.5, 0.65, 0.35, 0.8).fx(2, fx::ROOM, 0.3, 0.3, 0.1, 0.6).fx(3, fx::LOW, 0.46, 0.1, 0.0, 1.0).narrow(4, 0.45).mono(0.03).level(11.4)));
    v.push(one(|| new(R, "Low end of a film").a(SHAPES, &[(OCTAVE, -1.0), (PLACE, SAW), (LEVEL, 0.65)]).many(0, 4.0, 0.36, 1.0, 0.7).b("Bowed", &[(OCTAVE, -1.0), (PLACE, 0.4), (LEVEL, 0.6), (FINE, 6.0)]).many(1, 3.0, 0.3, 1.0, 0.6).bottom(0.8).f1(kind::LOW48, 330.0, 0.15, 0.0, &[]).floor(80.0).env(1, 0.35, 1.0, 1.0, 1.6)
        .lfo(1, "Sine", Beat("4 bars"), &[]).link(LFO1, HZ, 0.1).hands((HZ, 0.35), (a(DETUNE), 0.3), (HZ, 0.35)).fx(1, fx::ROOM, 0.8, 0.6, 0.25, 0.3).narrow(2, 0.6).mono(0.12).level(9.0)));
    v.push(one(|| new(R, "Weight of a train").pair("Dull to bright", 0.5, 10.0, 0.5).sub(1.0, -1.0, 0.95).f1(kind::LADDER12, 420.0, 0.1, 0.0, &[(F::DRIVE, 0.3)]).floor(110.0).lfo(1, "Sine", Hz(0.3), &[]).link(LFO1, a(PLACE), 0.12).link(LFO1, b(PLACE), -0.12).hands((HZ, 0.4), (P::SUB_LEVEL as usize, -0.3), (HZ, 0.3)).mono(0.06).level(6.6)));
    v.push(one(|| new(R, "Mouths below").pair(SHAPES, SAW, 10.0, 0.7).bottom(0.75).f1(kind::VOWELS, 900.0, 0.5, 0.0, &[(F::MIX, 0.88), (F::MORE, 0.45), (F::DRIVE, 0.2)]).floor(120.0).lfo(1, "Triangle", Beat("1 bar"), &[]).link(LFO1, f1(F::MORE), 0.45).hands((HZ, 0.2), (f1(F::RES), 0.35), (f1(F::MORE), 0.5)).fx(1, fx::TUBE, 0.25, 0.5, 0.7, 0.6).mono(0.05).level(8.5)));
    v.push(one(|| new(R, "Slow opening").pair(SHAPES, SAW, 8.0, 0.7).many(0, 2.0, 0.22, 1.0, 0.4).many(1, 2.0, 0.26, 1.0, 0.4).bottom(0.75).f1(kind::LADDER, 150.0, 0.25, 0.4, &[(F::DRIVE, 0.3)]).floor(110.0).env(1, 0.03, 1.0, 1.0, 0.5).env(2, 3.4, 2.0, 0.7, 0.5).hands((HZ, 0.3), (f1(F::RES), 0.4), (HZ, 0.3)).mono(0.05).level(9.6)));
    v.push(one(|| new(R, "Cellar stab").pair("Two saws", 0.4, 22.0, 0.7).many(0, 3.0, 0.5, 1.0, 0.7).many(1, 3.0, 0.5, 1.0, 0.7).bottom(0.7).f1(kind::LOW24, 480.0, 0.25, 0.4, &[(F::DRIVE, 0.2)]).floor(110.0).env(1, 0.0, 0.42, 0.0, 0.12).env(2, 0.0, 0.2, 0.0, 0.1).link(src::VEL, f1(F::BY_ENV), 0.15)
        .hands((HZ, 0.3), (a(DETUNE), 0.25), (HZ, 0.25)).fx(1, fx::TUBE, 0.3, 0.5, 0.6, 0.6).narrow(2, 0.6).hall(0.9, 0.08).level(8.0)));
    v.push(one(|| new(R, "One saw, bent phase").a("High-pass saw", &[(OCTAVE, -1.0), (PLACE, 0.14), (BEND1, warp::LATE), (BY1, 0.45), (BEND2, warp::FM_SELF), (BY2, 0.45), (LEVEL, 0.8)]).bottom(0.8).f1(kind::NOTCHES, 800.0, 0.5, 0.0, &[(F::MORE, 0.45)]).then(kind::LOW24, 3000.0, 0.1, &[]).lfo(1, "Triangle", Hz(1.1), &[]).lfo(2, "Sine", Hz(0.71), &[])
        .link(LFO1, a(BY1), 0.42).link(LFO2, a(BY2), 0.45).link(LFO2, HZ, 0.2).hands((HZ, 0.3), (a(BY1), 0.4), (a(BY2), 0.5)).mono(0.04).level(9.6)));
    v.push(one(|| new(R, "Walking table").a("Two saws", &[(OCTAVE, -1.0), (PLACE, 0.5), (LEVEL, 0.8)]).bottom(0.75).f1(kind::LADDER, 1000.0, 0.2, 0.0, &[(F::DRIVE, 0.2)]).floor(110.0).lfo(1, "Triangle", Hz(0.34), &[]).link(LFO1, a(PLACE), 0.48).hands((HZ, 0.3), (LFO, 0.2), (HZ, 0.25)).mono(0.05).level(9.4)));
    v.push(one(|| new(R, "Three saws, no order").a("Three saws", &[(OCTAVE, -1.0), (PLACE, 0.5), (LEVEL, 0.75)]).b("Three saws", &[(PLACE, 0.5), (LEVEL, 0.35)]).bottom(0.8).f1(kind::DIRTY, 760.0, 0.35, 0.0, &[]).floor(100.0).lfo(1, "Chaos", Hz(0.9), &[]).lfo(2, "Drift", Hz(1.7), &[]).link(LFO1, a(PLACE), 0.45).link(LFO2, b(PLACE), 0.45)
        .hands((HZ, 0.3), (b(LEVEL), 0.4), (f1(F::RES), 0.35)).mono(0.05).level(6.0)));
    v.push(one(|| new(R, "Throat in sync").pair(SHAPES, SAW, 9.0, 0.7).values(&[(a(BEND1), warp::SYNC), (b(BEND1), warp::SYNC), (a(BY1), 0.22), (b(BY1), 0.3)]).bottom(0.8).f1(kind::LOW24, 1900.0, 0.15, 0.0, &[]).floor(140.0).lfo(1, "Sine", Beat("1 bar"), &[]).lfo(2, "Triangle", Beat("1/2"), &[]).link(LFO1, a(BY1), 0.12).link(LFO2, b(BY1), 0.12)
        .hands((HZ, -0.3), (a(BY1), 0.35), (b(BY1), 0.35)).mono(0.04).level(8.0)));
    v.push(one(|| new(R, "Fifth in the dark").pair(SHAPES, SAW, 6.0, 0.65).c(SHAPES, &[(OCTAVE, -1.0), (SEMI, 7.0), (PLACE, SAW), (FINE, 9.0), (LEVEL, 0.55)]).many(2, 2.0, 0.3, 1.0, 0.5).bottom(0.8).f1(kind::LADDER, 620.0, 0.2, 0.0, &[(F::DRIVE, 0.3)]).floor(100.0).lfo(1, "Sine", Hz(0.24), &[]).link(LFO1, HZ, 0.09)
        .hands((HZ, 0.35), (c(LEVEL), 0.4), (HZ, 0.25)).mono(0.06).level(8.7)));
    v.push(one(|| new(R, "Square marsh").pair("Pulse width", 0.5, 8.0, 0.65).bottom(0.75).f1(kind::LOW24, 1900.0, 0.2, 0.0, &[]).floor(110.0).lfo(1, "Triangle", Hz(0.43), &[]).lfo(2, "Triangle", Hz(0.29), &[(L::PHASE, 0.3)]).link(LFO1, a(PLACE), 0.3).link(LFO2, b(PLACE), 0.3).hands((HZ, 0.35), (a(PLACE), 0.4), (HZ, 0.25)).mono(0.05).level(8.9)));
    v.push(one(|| new(R, "Cold comb").pair("Comb saw", 0.45, 7.0, 0.75).bottom(0.8).f1(kind::COMB_MINUS, 330.0, 0.45, 0.0, &[(F::MIX, 0.6), (F::MORE, 0.2)]).then(kind::LOW24, 2600.0, 0.1, &[]).lfo(1, "Triangle", Beat("2 bars"), &[]).lfo(2, "Drift", Hz(0.6), &[]).link(LFO1, a(PLACE), 0.4).link(LFO2, b(PLACE), 0.35).hands((HZ2, 0.25), (f1(F::MIX), 0.4), (a(PLACE), 0.4)).mono(0.05).level(7.1)));
    v.push(one(|| new(R, "Rusty flanger").pair(SHAPES, SAW, 11.0, 0.7).bottom(0.8).f1(kind::LADDER, 1400.0, 0.1, 0.0, &[(F::DRIVE, 0.35)]).floor(130.0).hands((HZ, 0.3), (fx_at(0, K::THREE), 0.12), (fx_at(0, K::TWO), 0.4)).fx(1, fx::FLANGER, 0.42, 0.55, 0.83, 0.6).narrow(2, 0.5).mono(0.05).level(8.8)));
    v.push(one(|| new(R, "Bits in the basement").pair("Stepped saw", 0.55, 13.0, 0.38).bottom(0.95).f1(kind::RATE, 1500.0, 0.2, 0.0, &[(F::MORE, 0.45), (F::KEYS, 0.0)]).then(kind::LOW24, 2200.0, 0.15, &[]).lfo(1, "Drift", Hz(0.7), &[]).link(LFO1, HZ, 0.14).hands((HZ2, 0.25), (a(PLACE), 0.4), (HZ, 0.3)).mono(0.04).level(7.2)));
    v.push(one(|| new(R, "Iron ring").a(SHAPES, &[(OCTAVE, -1.0), (PLACE, SAW), (BEND1, warp::RING_B), (BY1, 0.75), (LEVEL, 0.75)]).b(SHAPES, &[(OCTAVE, -1.0), (SEMI, 7.0), (PLACE, 0.65), (FINE, 21.0), (LEVEL, 0.4)]).bottom(0.85).f1(kind::PEAKS, 900.0, 0.65, 0.0, &[(F::MORE, 0.7)]).floor(110.0).lfo(1, "Sine", Hz(0.3), &[]).link(LFO1, HZ, 0.14)
        .hands((HZ, 0.3), (a(BY1), 0.25), (f1(F::MORE), 0.4)).fx(1, fx::TUBE, 0.3, 0.6, 0.6, 0.6).mono(0.04).level(6.3)));
    v.push(one(|| new(R, "Halftime monster").a("Monster", &[(OCTAVE, -1.0), (PLACE, 0.45), (LEVEL, 0.7)]).many(0, 3.0, 0.42, 1.0, 0.5).b("Chainsaw", &[(OCTAVE, -1.0), (FINE, 14.0), (PLACE, 0.3), (LEVEL, 0.5)]).bottom(0.9).f1(kind::DIRTY, 700.0, 0.5, 0.0, &[(F::DRIVE, 0.4)]).floor(110.0)
        .lfo_steps(1, &[0.8, 0.3, 1.0, 0.15, 0.6, 0.0, 0.9, 0.4], "2 bars").link(LFO1, a(PLACE), 0.4).link(LFO1, HZ, 0.14).values(&[(LFO + L::SMOOTH as usize, 0.35)]).hands((HZ, 0.3), (b(PLACE), 0.5), (a(PLACE), 0.4)).fx(1, fx::BANDS, 0.65, 0.3, 0.55, 0.85).narrow(2, 0.6).mono(0.05).level(10.2)));
    v.push(one(|| new(R, "Roller").pair("High-pass saw", 0.14, 12.0, 0.7).bottom(0.75).f1(kind::LADDER, 560.0, 0.3, 0.0, &[(F::DRIVE, 0.3)]).then(kind::NOTCH, 500.0, 0.4, &[(F::MORE, 0.6)]).lfo(1, "Fall", Beat("1/8"), &[]).lfo(2, "Triangle", Beat("2 bars"), &[]).link(LFO1, HZ, 0.12).link(LFO2, HZ2, 0.17).hands((HZ, 0.3), (f1(F::RES), 0.35), (HZ, 0.25)).mono(0.03).level(11.1)));
    v.push(one(|| new(R, "Soft parallel lines").pair("Round square", 0.25, 6.0, 0.7).c(SHAPES, &[(OCTAVE, 1.0), (PLACE, TRIANGLE), (FINE, -11.0), (LEVEL, 0.6)]).bottom(0.85).f1(kind::LOW12, 2200.0, 0.0, 0.0, &[]).floor(140.0).env(1, 0.012, 0.8, 0.9, 0.2).hands((a(PLACE), 0.4), (c(FINE), -0.08), (HZ, 0.3)).mono(0.08).level(4.0)));
    v.push(one(|| new(R, "Worn tape").pair(SHAPES, 0.4, 4.0, 0.7).bottom(0.7).noise(3.0, 0.12, 0.6).f1(kind::LOW12, 1500.0, 0.05, 0.0, &[(F::DRIVE, 0.3)]).floor(90.0).lfo(1, "Drift", Hz(0.9), &[]).lfo(2, "Drift", Hz(0.7), &[]).link(LFO1, a(FINE), 0.09).link(LFO2, b(FINE), 0.09).hands((HZ, 0.35), (fx_at(0, K::ONE), 0.5), (HZ, 0.25))
        .fx(1, fx::TUBE, 0.3, 0.7, 0.4, 0.8).mono(0.06).level(5.5)));
    v.push(one(|| new(R, "Bent by its twin").a(SHAPES, &[(OCTAVE, -1.0), (PLACE, 0.0), (BEND1, warp::FM_B), (BY1, 0.62), (BEND2, warp::FM_C), (BY2, 0.3), (LEVEL, 0.8)]).b(SHAPES, &[(OCTAVE, -1.0), (PLACE, 0.0), (FINE, 13.0), (LEVEL, 0.0)]).c(SHAPES, &[(PLACE, 0.0), (FINE, -17.0), (LEVEL, 0.0)]).bottom(0.8).f1(kind::LOW24, 2400.0, 0.05, 0.0, &[]).floor(110.0)
        .hands((a(BY1), 0.3), (a(BY2), 0.4), (a(BY2), 0.4)).mono(0.05).level(6.1)));
    v.push(one(|| new(R, "Two of them talking").pair("Talking saw", 0.4, 9.0, 0.75).many(0, 2.0, 0.3, 1.0, 0.4).bottom(0.8).f1(kind::LOW24, 2800.0, 0.1, 0.0, &[]).floor(130.0).lfo(1, "Sine", Beat("1 bar"), &[]).lfo(2, "Drift", Hz(1.2), &[]).link(LFO1, a(PLACE), 0.4).link(LFO2, b(PLACE), 0.4).hands((HZ, 0.25), (a(DETUNE), 0.3), (a(PLACE), 0.4)).mono(0.05).level(7.8)));
}

/// Short ones for quick lines. The first macro opens them, the second one gives them more bite.
#[rustfmt::skip]
fn pluck_basses(v: &mut Vec<Preset>) {
    use O::*;
    const B: &str = "Pluck basses";
    const HZ: usize = f1(F::HZ);
    const SNAP: usize = f1(F::BY_ENV);
    v.push(one(|| new(B, "Slap house").a("Bent saw", &[(OCTAVE, -1.0), (PLACE, 0.45), (CHANCE, 0.0)]).b("Sync saw", &[(OCTAVE, -1.0), (PLACE, 0.1), (LEVEL, 0.4), (CHANCE, 0.0)]).bottom(0.65).f1(kind::LADDER, 260.0, 0.35, 0.5, &[(F::DRIVE, 0.35)]).env(1, 0.0, 0.34, 0.0, 0.07).env(2, 0.0, 0.13, 0.0, 0.08).link(src::VEL, SNAP, 0.15)
        .hands((HZ, 0.3), (b(PLACE), 0.4), (HZ, 0.3)).fx(1, fx::CLIP, 0.25, 0.4, 0.7, 0.6).solo(0.0).level(9.6)));
    v.push(one(|| new(B, "Future hop").a("Three saws", &[(OCTAVE, -1.0), (PLACE, 0.3), (LEVEL, 0.7)]).many(0, 5.0, 0.42, 0.9, 1.0).b("Saw and octave", &[(OCTAVE, 0.0), (LEVEL, 0.4)]).many(1, 3.0, 0.35, 0.9, 1.0).bottom(0.75).f1(kind::LOW24, 420.0, 0.2, 0.6, &[]).floor(150.0).env(1, 0.0, 0.3, 0.0, 0.1).env(2, 0.0, 0.16, 0.0, 0.1)
        .hands((HZ, 0.3), (a(DETUNE), 0.3), (HZ, 0.25)).narrow(1, 0.7).solo(0.0).level(11.7)));
    v.push(one(|| new(B, "Organ in the cellar").a("Drawbars", &[(OCTAVE, -1.0), (PLACE, 0.2), (CHANCE, 0.0)]).b("Click and tone", &[(OCTAVE, 0.0), (PLACE, 0.6), (LEVEL, 0.22), (CHANCE, 0.0)]).f1(kind::LOW24, 900.0, 0.0, 0.2, &[]).env(1, 0.0, 0.42, 0.0, 0.06).env(2, 0.0, 0.05, 0.0, 0.05).p(&[(P::TOUCH, 0.35)]).hands((a(PLACE), 0.4), (b(LEVEL), 0.5), (HZ, 0.3)).fx(1, fx::TUBE, 0.25, 0.55, 0.5, 0.7).solo(0.0).level(11.1)));
    v.push(one(|| new(B, "Rubber ball").a(SHAPES, &[(OCTAVE, -1.0), (PLACE, TRIANGLE), (CHANCE, 0.0)]).b(SHAPES, &[(OCTAVE, -1.0), (PLACE, SQUARE), (LEVEL, 0.35), (CHANCE, 0.0)]).f1(kind::DIRTY, 230.0, 0.62, 0.32, &[]).env(1, 0.0, 0.38, 0.0, 0.08).env(2, 0.0, 0.17, 0.0, 0.1).env(3, 0.0, 0.05, 0.0, 0.05).link(ENV3, P::TUNE as usize, 0.06).link(src::VEL, SNAP, 0.15)
        .hands((HZ, 0.3), (f1(F::RES), 0.25), (HZ, 0.25)).solo(0.0).level(6.3)));
    v.push(one(|| new(B, "Wooden peg").a("Struck bar", &[(OCTAVE, -1.0), (PLACE, 0.35), (CHANCE, 0.0)]).bottom(0.45).noise(1.0, 0.0, 0.5).f1(kind::LOW24, 900.0, 0.1, 0.2, &[(F::KEYS, 0.6)]).env(1, 0.0, 0.26, 0.0, 0.08).env(2, 0.0, 0.05, 0.0, 0.05).env(3, 0.0, 0.018, 0.0, 0.02).link(ENV3, P::NOISE_LEVEL as usize, 0.5).link(ENV2, a(PLACE), -0.3)
        .link(src::VEL, HZ, 0.12).hands((HZ, 0.3), (P::NOISE_LEVEL as usize, 0.2), (HZ, 0.25)).solo(0.0).level(11.1)));
    v.push(one(|| new(B, "Palm on the string").a("Plucked", &[(OCTAVE, -1.0), (PLACE, 0.65), (CHANCE, 0.0)]).b("Struck string", &[(OCTAVE, -1.0), (PLACE, 0.5), (LEVEL, 0.4), (FINE, 5.0)]).f1(kind::LADDER12, 210.0, 0.1, 0.38, &[(F::MORE, 0.6)]).env(1, 0.0, 0.2, 0.0, 0.05).env(2, 0.0, 0.045, 0.0, 0.05).link(src::VEL, SNAP, 0.2)
        .hands((HZ, 0.35), (a(PLACE), 0.3), (HZ, 0.25)).solo(0.0).level(16.1)));
    v.push(one(|| new(B, "Acid without a slide").a(SHAPES, &[(OCTAVE, -1.0), (PLACE, SAW), (CHANCE, 0.0)]).f1(kind::DIODE, 210.0, 0.8, 0.5, &[(F::DRIVE, 0.3)]).env(1, 0.0, 0.3, 0.0, 0.03).env(2, 0.0, 0.19, 0.0, 0.05).link(src::VEL, SNAP, 0.2).hands((HZ, 0.35), (f1(F::RES), 0.15), (HZ, 0.35)).fx(1, fx::CLIP, 0.3, 0.3, 0.75, 0.6).solo(0.0).level(14.7)));
    v.push(one(|| new(B, "Trap thumb").a("FM 3 to 2", &[(OCTAVE, -1.0), (PLACE, 0.15), (LEVEL, 0.55), (CHANCE, 0.0)]).sub(0.0, -1.0, 0.8).open().env(1, 0.0, 0.65, 0.0, 0.12).env(2, 0.0, 0.07, 0.0, 0.1).env(3, 0.0, 0.16, 0.0, 0.1).link(ENV2, a(PLACE), 0.6).link(ENV3, a(LEVEL), 0.35).values(&[(a(LEVEL), 0.25)]).link(src::VEL, a(PLACE), 0.15)
        .hands((a(PLACE), 0.3), (a(LEVEL), 0.3), (a(PLACE), 0.3)).fx(1, fx::TUBE, 0.3, 0.55, 0.6, 0.6).solo(0.0).level(8.4)));
    v.push(one(|| new(B, "Afternoon in Lagos").a("Plucked", &[(OCTAVE, -1.0), (PLACE, 0.3), (CHANCE, 0.0)]).b("Reed", &[(OCTAVE, 0.0), (PLACE, 0.3), (LEVEL, 0.25), (CHANCE, 0.0)]).bottom(0.5).f1(kind::LOW12, 700.0, 0.1, 0.25, &[(F::KEYS, 0.5)]).env(1, 0.0, 0.48, 0.0, 0.09).env(2, 0.0, 0.1, 0.0, 0.1).env(3, 0.0, 0.08, 0.0, 0.05).link(ENV3, b(LEVEL), 0.3).values(&[(b(LEVEL), 0.05)])
        .link(src::VEL, HZ, 0.15).hands((HZ, 0.3), (b(LEVEL), 0.3), (HZ, 0.25)).hall(0.6, 0.06).level(7.0)));
    v.push(one(|| new(B, "Square two step").a("Sine to square", &[(OCTAVE, -1.0), (PLACE, 0.8), (CHANCE, 0.0)]).f1(kind::LADDER18, 270.0, 0.4, 0.42, &[(F::DRIVE, 0.2)]).env(1, 0.0, 0.34, 0.0, 0.05).env(2, 0.0, 0.1, 0.0, 0.05).values(&[(ENV + E::HOLD as usize, 0.03)]).link(src::VEL, SNAP, 0.15).hands((HZ, 0.35), (f1(F::RES), 0.35), (HZ, 0.25)).solo(0.0).level(13.7)));
    v.push(one(|| new(B, "Thin pulse").a("Pulse width", &[(OCTAVE, -1.0), (PLACE, 0.72), (CHANCE, 0.0), (LEVEL, 0.8)]).f1(kind::LOW24, 600.0, 0.45, 0.35, &[]).floor(70.0).env(1, 0.0, 0.24, 0.0, 0.05).env(2, 0.0, 0.08, 0.0, 0.05).env(3, 0.0, 0.2, 0.0, 0.1).link(ENV3, a(PLACE), 0.25).hands((HZ, 0.3), (a(PLACE), -0.5), (HZ, 0.25)).solo(0.0).level(12.0)));
    v.push(one(|| new(B, "Click, then floor").a("Click and tone", &[(OCTAVE, -1.0), (PLACE, 0.85), (CHANCE, 0.0), (LEVEL, 0.5)]).sub(1.0, -1.0, 0.85).f1(kind::LOW12, 5200.0, 0.0, 0.0, &[]).env(1, 0.0, 0.7, 0.0, 0.1).env(3, 0.0, 0.03, 0.0, 0.03).link(ENV3, a(LEVEL), 0.5).values(&[(a(LEVEL), 0.12)]).hands((a(LEVEL), 0.4), (a(PLACE), -0.5), (HZ, -0.3)).solo(0.0).level(8.2)));
    v.push(one(|| new(B, "Octave hop").a("Saw to square", &[(OCTAVE, -1.0), (PLACE, 0.4), (CHANCE, 0.0)]).b("Saw to square", &[(OCTAVE, 0.0), (PLACE, 0.9), (LEVEL, 0.0), (CHANCE, 0.0)]).f1(kind::LADDER, 480.0, 0.25, 0.35, &[]).env(1, 0.0, 0.36, 0.0, 0.06).env(2, 0.0, 0.14, 0.0, 0.05)
        .env(3, 0.045, 0.1, 0.0, 0.05).link(ENV3, b(LEVEL), 0.75).hands((HZ, 0.3), (b(LEVEL), 0.4), (HZ, 0.25)).solo(0.0).level(16.0)));
    v.push(one(|| new(B, "Pew").a(SHAPES, &[(OCTAVE, -1.0), (PLACE, 0.6), (LEVEL, 0.45), (CHANCE, 0.0)]).bottom(0.6).f1(kind::LADDER, 170.0, 0.93, 0.62, &[(F::KEYS, 0.5)]).env(1, 0.0, 0.3, 0.0, 0.05).env(2, 0.0, 0.11, 0.0, 0.05).link(src::VEL, SNAP, 0.12).hands((HZ, 0.25), (SNAP, 0.12), (HZ, 0.3)).solo(0.0).level(15.3)));
    v.push(one(|| new(B, "Round pebble").a(SHAPES, &[(OCTAVE, -1.0), (PLACE, 0.0), (CHANCE, 0.0), (BEND1, warp::FM_SELF), (BY1, 0.1), (LEVEL, 0.8)]).open().env(1, 0.0, 0.3, 0.0, 0.08).env(2, 0.0, 0.08, 0.0, 0.05).link(ENV2, a(BY1), 0.55).env(3, 0.0, 0.03, 0.0, 0.03).link(ENV3, P::TUNE as usize, 0.1).link(src::VEL, a(BY1), 0.15).hands((a(BY1), 0.5), (a(PLACE), 0.15), (a(BY1), 0.4)).solo(0.0).level(10.0)));
    v.push(one(|| new(B, "Burnt fuse").a(SHAPES, &[(OCTAVE, -1.0), (PLACE, SAW), (BEND1, warp::FOLD), (BY1, 0.35), (CHANCE, 0.0)]).b("Grinder", &[(OCTAVE, -1.0), (PLACE, 0.4), (LEVEL, 0.4)]).bottom(0.6).f1(kind::LADDER, 500.0, 0.2, 0.35, &[(F::DRIVE, 0.6)]).env(1, 0.0, 0.28, 0.0, 0.05).env(2, 0.0, 0.12, 0.0, 0.05).link(ENV2, a(BY1), 0.4)
        .hands((HZ, 0.3), (a(BY1), 0.4), (b(PLACE), 0.4)).fx(1, fx::CLIP, 0.6, 0.9, 0.65, 0.8).solo(0.0).level(13.1)));
    v.push(one(|| new(B, "Dub plate").a("Round square", &[(OCTAVE, -1.0), (PLACE, 0.4), (CHANCE, 0.0)]).b(SHAPES, &[(OCTAVE, 0.0), (SEMI, 7.0), (PLACE, SAW), (LEVEL, 0.25)]).f1(kind::LOW24, 300.0, 0.3, 0.3, &[]).env(1, 0.0, 0.26, 0.0, 0.08).env(2, 0.0, 0.1, 0.0, 0.1).hands((HZ, 0.35), (f1(F::RES), 0.4), (HZ, 0.3))
        .rack(&[(C::DELAY, 1.0), (C::DELAY_KIND, 3.0), (C::DELAY_SYNC, 8.0), (C::DELAY_BACK, 0.4), (C::DELAY_MIX, 0.13)]).solo(0.0).level(11.0)));
    v.push(one(|| new(B, "Thump in a small room").a("Parabola", &[(OCTAVE, -1.0), (PLACE, 0.3), (CHANCE, 0.0)]).bottom(0.5).f1(kind::LADDER12, 320.0, 0.15, 0.3, &[(F::DRIVE, 0.25)]).env(1, 0.0, 0.22, 0.0, 0.06).env(2, 0.0, 0.07, 0.0, 0.05).link(src::VEL, HZ, 0.12).hands((HZ, 0.35), (fx_at(0, K::MIX), 0.4), (HZ, 0.25)).fx(1, fx::ROOM, 0.28, 0.12, 0.45, 0.25).narrow(2, 0.6).solo(0.0).level(17.8)));
    v.push(one(|| new(B, "Metal bucket").a("Rust", &[(OCTAVE, -1.0), (PLACE, 0.5), (CHANCE, 0.0)]).b("Plate", &[(OCTAVE, -1.0), (PLACE, 0.3), (LEVEL, 0.35), (CHANCE, 0.0)]).bottom(0.65).f1(kind::PEAKS, 520.0, 0.5, 0.12, &[(F::MORE, 0.55), (F::MIX, 0.7)]).env(1, 0.0, 0.33, 0.0, 0.07).env(2, 0.0, 0.1, 0.0, 0.05).link(ENV2, a(PLACE), 0.4)
        .hands((HZ, 0.3), (b(LEVEL), 0.4), (a(PLACE), 0.4)).solo(0.0).level(12.3)));
    v.push(one(|| new(B, "Digital knuckle").a("Fewer steps", &[(OCTAVE, -1.0), (PLACE, 0.55), (CHANCE, 0.0)]).f1(kind::RATE, 2600.0, 0.0, -0.18, &[(F::MORE, 0.4)]).then(kind::LOW24, 1800.0, 0.1, &[]).env(1, 0.0, 0.25, 0.0, 0.04).env(2, 0.0, 0.09, 0.0, 0.05).env(3, 0.0, 0.05, 0.0, 0.05).link(ENV3, a(PLACE), 0.4).hands((f2(F::HZ), 0.25), (a(PLACE), 0.4), (HZ, -0.3)).solo(0.0).level(12.4)));
    v.push(one(|| new(B, "Vowel pop").a(SHAPES, &[(OCTAVE, -1.0), (PLACE, SAW), (CHANCE, 0.0)]).bottom(0.6).f1(kind::VOWELS, 850.0, 0.55, 0.0, &[(F::MORE, 0.75), (F::MIX, 0.9), (F::DRIVE, 0.3)]).floor(100.0).env(1, 0.0, 0.32, 0.0, 0.06).env(2, 0.0, 0.16, 0.0, 0.05).link(ENV2, f1(F::MORE), -0.7).link(src::VEL, HZ, 0.06).hands((HZ, 0.15), (f1(F::RES), 0.35), (f1(F::MORE), -0.4)).solo(0.0).level(15.6)));
    v.push(one(|| new(B, "Twang in a pipe").a("Spike", &[(OCTAVE, -1.0), (PLACE, 0.6), (CHANCE, 0.0), (LEVEL, 0.6)]).f1(kind::COMB_DARK, 130.8, 0.8, 0.0, &[(F::KEYS, 1.0), (F::MORE, 0.3)]).then(kind::LOW24, 1500.0, 0.1, &[]).env(1, 0.0, 0.5, 0.0, 0.08).env(2, 0.0, 0.05, 0.0, 0.05).link(ENV2, a(LEVEL), 0.3).values(&[(a(LEVEL), 0.45)]).link(src::VEL, f2(F::HZ), 0.12)
        .hands((f2(F::HZ), 0.25), (f1(F::RES), 0.2), (f1(F::MORE), -0.3)).solo(0.0).level(15.3)));
    v.push(one(|| new(B, "Bite in sync").a(SHAPES, &[(OCTAVE, -1.0), (PLACE, SAW), (BEND1, warp::SYNC), (BY1, 0.12), (CHANCE, 0.0)]).bottom(0.6).f1(kind::LOW24, 2600.0, 0.1, 0.0, &[]).env(1, 0.0, 0.28, 0.0, 0.05).env(2, 0.0, 0.13, 0.0, 0.05).link(ENV2, a(BY1), 0.42).link(src::VEL, a(BY1), 0.12).hands((HZ, 0.25), (a(BY1), 0.3), (a(BY1), 0.3)).solo(0.0).level(12.0)));
    v.push(one(|| new(B, "Thumb piano, two octaves down").a("Tines", &[(OCTAVE, -1.0), (PLACE, 0.45), (CHANCE, 0.0)]).b("Bowl", &[(OCTAVE, 0.0), (PLACE, 0.6), (LEVEL, 0.0), (CHANCE, 0.0)]).open().env(1, 0.0, 0.6, 0.0, 0.12).env(3, 0.0, 0.09, 0.0, 0.05).link(ENV3, a(PLACE), -0.4).link(ENV3, b(LEVEL), 0.5).hands((a(PLACE), -0.4), (b(LEVEL), 0.3), (a(PLACE), -0.3)).fx(1, fx::TUBE, 0.2, 0.5, 0.55, 0.5).level(10.8)));
    v.push(one(|| new(B, "Phase pluck").a(SHAPES, &[(OCTAVE, -1.0), (PLACE, 0.0), (BEND1, warp::EARLY), (BY1, 0.02), (CHANCE, 0.0), (LEVEL, 0.8)]).b(SHAPES, &[(OCTAVE, 0.0), (PLACE, 0.0), (BEND1, warp::SQUEEZE), (BY1, 0.0), (LEVEL, 0.35), (CHANCE, 0.0)]).open().env(1, 0.0, 0.35, 0.0, 0.06).env(2, 0.0, 0.15, 0.0, 0.05).link(ENV2, a(BY1), 0.6).link(ENV2, b(BY1), 0.6)
        .hands((a(BY1), 0.3), (b(LEVEL), 0.4), (a(BY1), 0.25)).solo(0.0).level(8.2)));
    v.push(one(|| new(B, "Talking thumb").a("Talking saw", &[(OCTAVE, -1.0), (PLACE, 0.1), (CHANCE, 0.0)]).bottom(0.55).f1(kind::LOW24, 1600.0, 0.1, 0.0, &[]).env(1, 0.0, 0.4, 0.0, 0.06).env(2, 0.0, 0.22, 0.0, 0.05).link(ENV2, a(PLACE), 0.55).hands((HZ, 0.3), (a(PLACE), 0.4), (a(PLACE), 0.4)).fx(1, fx::TUBE, 0.35, 0.5, 0.6, 0.7).solo(0.0).level(12.0)));
    v.push(one(|| new(B, "Puff of air").a("Dull to bright", &[(OCTAVE, -1.0), (PLACE, 0.1), (CHANCE, 0.0)]).noise(1.0, 0.0, 0.6).p(&[(P::NOISE_TO, 0.0)]).f1(kind::BAND12, 900.0, 0.2, 0.15, &[(F::MIX, 0.55)]).env(1, 0.0, 0.3, 0.0, 0.08).env(2, 0.0, 0.06, 0.0, 0.05).link(ENV2, P::NOISE_LEVEL as usize, 0.75).link(ENV2, a(PLACE), 0.3).hands((HZ, 0.3), (P::NOISE_LEVEL as usize, 0.25), (HZ, 0.3)).solo(0.0).level(16.0)));
    v.push(one(|| new(B, "Power pluck").a(SHAPES, &[(OCTAVE, -1.0), (PLACE, SAW), (STACK, 6.0)]).many(0, 3.0, 0.2, 0.8, 0.4).bottom(0.55).f1(kind::LADDER, 380.0, 0.2, 0.45, &[(F::DRIVE, 0.45)]).env(1, 0.0, 0.38, 0.0, 0.06).env(2, 0.0, 0.15, 0.0, 0.05).link(src::VEL, SNAP, 0.15).hands((HZ, 0.3), (fx_at(0, K::ONE), 0.4), (HZ, 0.25)).fx(1, fx::CLIP, 0.4, 0.5, 0.65, 0.7).narrow(2, 0.5).solo(0.0).level(13.7)));
    v.push(one(|| new(B, "Old console").a("Old console", &[(OCTAVE, -1.0), (PLACE, 0.15), (CHANCE, 0.0)]).open().env(1, 0.0, 0.2, 0.0, 0.03).env(2, 0.0, 0.07, 0.0, 0.03).link(ENV2, a(PLACE), 0.6).hands((a(PLACE), 0.4), (fx_at(0, K::TWO), 0.3), (a(PLACE), 0.4)).fx(1, fx::CRUSH, 0.55, 0.1, 0.8, 0.6).solo(0.0).level(14.6)));
    v.push(one(|| new(B, "Band hop").a("Saw and octave", &[(OCTAVE, -1.0), (PLACE, 0.7), (LEVEL, 0.8)]).bottom(0.75).f1(kind::BAND24, 260.0, 0.5, 0.4, &[(F::KEYS, 0.5)]).env(1, 0.0, 0.36, 0.0, 0.07).env(2, 0.0, 0.2, 0.0, 0.05).link(src::VEL, SNAP, 0.12).hands((HZ, 0.3), (f1(F::RES), 0.35), (HZ, 0.25)).solo(0.0).level(11.7)));
    v.push(one(|| new(B, "Velvet thumb").a("Low-pass saw", &[(OCTAVE, -1.0), (PLACE, 0.12), (CHANCE, 0.0)]).b("Low-pass saw", &[(OCTAVE, -1.0), (PLACE, 0.1), (FINE, 6.0), (LEVEL, 0.5)]).open().env(1, 0.0, 0.55, 0.0, 0.1).env(2, 0.0, 0.2, 0.0, 0.1).link(ENV2, a(PLACE), 0.32).link(ENV2, b(PLACE), 0.25).link(src::VEL, a(PLACE), 0.08).hands((a(PLACE), 0.25), (b(LEVEL), 0.4), (a(PLACE), 0.2)).fx(1, fx::TUBE, 0.3, 0.6, 0.45, 0.8).solo(0.0).level(11.2)));
    v.push(one(|| new(B, "Garage wire").pair("Bite", 0.2, 15.0, 0.6).bottom(0.6).f1(kind::LADDER, 420.0, 0.3, 0.4, &[(F::DRIVE, 0.2)]).floor(90.0).env(1, 0.0, 0.45, 0.0, 0.05).env(2, 0.0, 0.1, 0.0, 0.05).link(src::VEL, SNAP, 0.15).hands((HZ, 0.3), (a(PLACE), 0.5), (HZ, 0.25)).solo(0.0).level(12.0)));
    v.push(one(|| new(B, "Drill tap").a("FM of itself", &[(OCTAVE, -1.0), (PLACE, 0.2), (CHANCE, 0.0)]).sub(0.0, -1.0, 0.55).f1(kind::TUBE, 130.8, 0.35, 0.0, &[(F::KEYS, 1.0), (F::MIX, 0.35), (F::MORE, 0.5)]).env(1, 0.0, 0.52, 0.0, 0.07).env(2, 0.0, 0.06, 0.0, 0.05).link(ENV2, a(PLACE), 0.7).env(3, 0.0, 0.05, 0.0, 0.05).link(ENV3, P::TUNE as usize, 0.12)
        .hands((a(PLACE), 0.4), (f1(F::MIX), 0.4), (a(PLACE), 0.3)).fx(1, fx::TUBE, 0.4, 0.65, 0.5, 0.8).solo(0.06).level(2.9)));
    v.push(one(|| new(B, "Glass marble").a("FM 1 to 5", &[(OCTAVE, -1.0), (PLACE, 0.05), (CHANCE, 0.0)]).b("Glass", &[(OCTAVE, 0.0), (PLACE, 0.2), (LEVEL, 0.0), (CHANCE, 0.0)]).open().env(1, 0.0, 0.42, 0.0, 0.08).env(2, 0.0, 0.05, 0.0, 0.05).env(3, 0.0, 0.14, 0.0, 0.05).link(ENV2, a(PLACE), 0.55).link(ENV3, b(LEVEL), 0.42).link(src::VEL, a(PLACE), 0.15).hands((a(PLACE), 0.3), (b(LEVEL), 0.3), (a(PLACE), 0.3)).echo("1/16", 0.2, 0.06).solo(0.0).level(9.7)));
    v.push(one(|| new(B, "Two peaks crossing").a("Two peaks cross", &[(OCTAVE, -1.0), (PLACE, 0.05), (CHANCE, 0.0)]).bottom(0.65).f1(kind::LOW12, 3800.0, 0.0, 0.0, &[]).env(1, 0.0, 0.34, 0.0, 0.05).env(2, 0.0, 0.26, 0.0, 0.05).link(ENV2, a(PLACE), 0.75).hands((HZ, -0.35), (a(PLACE), 0.3), (a(PLACE), 0.3)).solo(0.0).level(13.5)));
}

/// All other new ones, bank by bank.
#[rustfmt::skip]
fn others(v: &mut Vec<Preset>) {
    use O::*;
    const HZ: usize = f1(F::HZ);
    const TUNE: usize = P::TUNE as usize;
    const NOISE: usize = P::NOISE_LEVEL as usize;
    const LOUD: usize = P::LEVEL as usize;

    // ---- Bass ----
    v.push(one(|| new("Bass", "Long eight").a(SHAPES, &[(OCTAVE, -1.0), (PLACE, 0.0), (CHANCE, 0.0), (LEVEL, 0.85)]).open().env(1, 0.0, 2.6, 0.0, 0.25).env(3, 0.0, 0.06, 0.0, 0.05).link(ENV3, TUNE, 0.3).hands((fx_at(0, K::ONE), 0.4), (TUNE, -0.05), (a(PLACE), 0.2)).fx(1, fx::TUBE, 0.22, 0.6, 0.4, 0.8).solo(0.0).level(-0.7)));
    v.push(one(|| new("Bass", "Eight with knuckles").a(SHAPES, &[(OCTAVE, -1.0), (PLACE, 0.02), (CHANCE, 0.0), (LEVEL, 0.85)]).noise(0.0, 0.0, 0.7).open().env(1, 0.0, 1.7, 0.0, 0.12).env(3, 0.0, 0.035, 0.0, 0.03).link(ENV3, TUNE, 0.5).link(ENV3, NOISE, 0.35).hands((fx_at(0, K::ONE), 0.35), (fx_at(1, K::MIX), 0.4), (fx_at(0, K::ONE), 0.3))
        .fx(1, fx::CLIP, 0.55, 0.65, 0.5, 0.9).fx(2, fx::FOLD, 0.2, 0.5, 0.4, 0.25).solo(0.0).level(-4.5)));
    v.push(one(|| new("Bass", "Sliding eight").a(SHAPES, &[(OCTAVE, -1.0), (PLACE, 0.08), (CHANCE, 0.0), (LEVEL, 0.85)]).f1(kind::LOW12, 700.0, 0.0, 0.0, &[]).env(1, 0.0, 3.4, 0.35, 0.1).env(3, 0.0, 0.09, 0.0, 0.05).link(ENV3, TUNE, 0.15).hands((a(PLACE), 0.25), (P::GLIDE as usize, 0.3), (HZ, 0.3)).fx(1, fx::TUBE, 0.42, 0.7, 0.45, 0.85).mono(0.11).level(4.2)));
    v.push(one(|| new("Bass", "Only the floor").a("Trapeze", &[(OCTAVE, -1.0), (PLACE, 0.0), (CHANCE, 0.0)]).f1(kind::LOW24, 190.0, 0.0, 0.0, &[(F::KEYS, 0.8)]).env(1, 0.006, 0.5, 1.0, 0.09).hands((HZ, 0.3), (a(PLACE), 0.6), (HZ, 0.25)).mono(0.05).level(9.1)));
    v.push(one(|| new("Bass", "Church pedal").a("Church organ", &[(OCTAVE, -1.0), (PLACE, 0.2), (LEVEL, 0.7)]).b("Drawbars", &[(OCTAVE, -2.0), (PLACE, 0.1), (LEVEL, 0.55)]).noise(6.0, 0.1, 0.5).f1(kind::LOW12, 900.0, 0.0, 0.0, &[]).env(1, 0.04, 0.2, 1.0, 0.25).hands((HZ, 0.35), (a(PLACE), 0.6), (NOISE, 0.4)).fx(1, fx::ROOM, 0.7, 0.55, 0.4, 0.35).level(3.7)));
    v.push(one(|| new("Bass", "Electric finger").a("Struck string", &[(OCTAVE, -1.0), (PLACE, 0.45), (CHANCE, 0.0)]).b("Plucked", &[(OCTAVE, -1.0), (PLACE, 0.6), (LEVEL, 0.4), (CHANCE, 0.0)]).f1(kind::LADDER12, 480.0, 0.1, 0.22, &[(F::KEYS, 0.4), (F::DRIVE, 0.2)]).env(1, 0.002, 2.4, 0.25, 0.1).env(2, 0.0, 0.35, 0.1, 0.1).noise(3.0, 0.1, 0.4).link(src::VEL, HZ, 0.15)
        .hands((HZ, 0.3), (b(PLACE), 0.3), (HZ, 0.2)).mono(0.035).level(13.8)));
    v.push(one(|| new("Bass", "Wobble in threes").a("Low-pass square", &[(OCTAVE, -1.0), (PLACE, 0.35), (LEVEL, 0.75)]).b("Yawn", &[(OCTAVE, -1.0), (PLACE, 0.3), (LEVEL, 0.5), (FINE, 7.0)]).bottom(0.75).f1(kind::LOW24, 3000.0, 0.1, 0.0, &[]).lfo(1, "Sine", Beat("1/8 T"), &[(L::MODE, 1.0)]).lfo(2, "Steps", Beat("1 bar"), &[])
        .link(LFO1, a(PLACE), 0.28).via(LFO1, b(PLACE), 0.4, LFO2).hands((HZ, 0.25), (b(LEVEL), 0.4), (a(PLACE), 0.3)).fx(1, fx::TUBE, 0.35, 0.5, 0.65, 0.7).mono(0.03).level(4.9)));

    // ---- Leads ----
    v.push(one(|| new("Leads", "Saxophone on the stairs").a("Reed", &[(OCTAVE, 0.0), (PLACE, 0.35), (CHANCE, 0.0)]).b("Brass", &[(PLACE, 0.4), (LEVEL, 0.4), (FINE, 4.0)]).noise(1.0, 0.16, 0.65).p(&[(P::NOISE_TO, 0.0)]).f1(kind::LOW24, 1500.0, 0.15, 0.18, &[(F::KEYS, 0.5), (F::DRIVE, 0.25)]).env(1, 0.035, 0.6, 0.85, 0.14).env(2, 0.05, 0.4, 0.5, 0.2).env(3, 0.0, 0.07, 0.0, 0.05).link(ENV3, TUNE, -0.03)
        .lfo(1, "Sine", Hz(5.1), &[(L::FADE, 0.7)]).link(LFO1, a(FINE), 0.07).link(LFO1, HZ, 0.015).hands((HZ, 0.3), (NOISE, 0.3), (a(PLACE), 0.4)).link(src::PRESS, HZ, 0.15).fx(1, fx::TUBE, 0.25, 0.65, 0.6, 0.6).mono(0.05).hall(1.8, 0.2).level(14.0)));
    v.push(one(|| new("Leads", "Alto and smoke").a("Clarinet", &[(PLACE, 0.75), (CHANCE, 0.0), (LEVEL, 0.65)]).b("Nasal", &[(PLACE, 0.4), (LEVEL, 0.45), (CHANCE, 0.0)]).noise(6.0, 0.35, 0.55).f1(kind::PEAKS, 900.0, 0.25, 0.08, &[(F::MORE, 0.45), (F::KEYS, 0.3), (F::MIX, 0.7)]).env(1, 0.06, 0.8, 0.8, 0.22).env(2, 0.08, 0.5, 0.4, 0.2).lfo(1, "Sine", Hz(4.7), &[(L::FADE, 0.9)]).link(LFO1, a(FINE), 0.06).link(LFO1, b(FINE), 0.06)
        .hands((HZ, 0.25), (NOISE, 0.55), (a(PLACE), -0.5)).mono(0.07).echo("1/4", 0.25, 0.12).hall(2.6, 0.26).level(12.6)));
    v.push(one(|| new("Leads", "Tenor growl").a("Reed", &[(OCTAVE, -1.0), (PLACE, 0.6), (CHANCE, 0.0)]).b("Growl", &[(OCTAVE, -1.0), (PLACE, 0.35), (LEVEL, 0.35)]).f1(kind::LOW24, 1900.0, 0.2, 0.1, &[(F::DRIVE, 0.4), (F::KEYS, 0.4)]).env(1, 0.025, 0.5, 0.9, 0.12).env(2, 0.03, 0.3, 0.4, 0.1).lfo(1, "Triangle", Hz(27.0), &[]).lfo(2, "Sine", Hz(5.4), &[(L::FADE, 0.5)]).link(LFO1, a(LEVEL), 0.12).link(LFO2, a(FINE), 0.08)
        .hands((HZ, 0.3), (b(LEVEL), 0.4), (b(LEVEL), 0.4)).fx(1, fx::TUBE, 0.4, 0.7, 0.55, 0.8).mono(0.045).hall(1.4, 0.14).level(16.1)));
    v.push(one(|| new("Leads", "Whine from the west coast").a(SHAPES, &[(OCTAVE, 1.0), (PLACE, 0.38), (CHANCE, 0.0)]).f1(kind::LADDER, 2600.0, 0.2, 0.0, &[(F::KEYS, 0.3)]).env(1, 0.006, 0.4, 0.95, 0.1).lfo(1, "Sine", Hz(5.6), &[(L::FADE, 0.35)]).link(LFO1, a(FINE), 0.07).hands((HZ, 0.3), (a(PLACE), 0.3), (P::GLIDE as usize, 0.25)).mono(0.13).echo("1/8", 0.25, 0.12).hall(1.2, 0.1).level(12.5)));
    v.push(one(|| new("Leads", "Too much sugar").a("Pulse train", &[(PLACE, 0.07), (LEVEL, 0.6)]).many(0, 4.0, 0.34, 0.9, 0.9).b("Child", &[(OCTAVE, 0.0), (PLACE, 0.4), (LEVEL, 0.45)]).c(SHAPES, &[(OCTAVE, 1.0), (PLACE, SAW), (LEVEL, 0.35)]).many(2, 5.0, 0.4, 1.0, 1.0).f1(kind::HIGH12, 260.0, 0.0, 0.0, &[]).env(3, 0.0, 0.05, 0.0, 0.05).link(ENV3, TUNE, 0.25).env(1, 0.0, 0.3, 0.75, 0.12)
        .hands((HZ, 0.25), (b(PLACE), 0.5), (b(PLACE), 0.5)).fx(1, fx::BANDS, 0.45, 0.3, 0.6, 0.7).fx(2, fx::CRUSH, 0.3, 0.12, 0.9, 0.3).solo(0.03).echo("1/8 dot", 0.3, 0.16).level(11.0)));
    v.push(one(|| new("Leads", "Reed at dusk").a("Bagpipe", &[(PLACE, 0.15), (CHANCE, 0.0), (LEVEL, 0.55)]).b("Clarinet", &[(PLACE, 0.2), (LEVEL, 0.55), (CHANCE, 0.0)]).noise(6.0, 0.25, 0.5).f1(kind::LOW24, 1700.0, 0.1, 0.0, &[(F::KEYS, 0.6)]).env(1, 0.09, 0.5, 0.9, 0.3).lfo(1, "Sine", Hz(5.9), &[(L::FADE, 1.0)]).link(LFO1, a(FINE), 0.1).link(LFO1, b(FINE), 0.1).lfo(2, "Drift", Hz(1.2), &[]).link(LFO2, LOUD, 0.03)
        .hands((HZ, 0.3), (a(LEVEL), 0.3), (a(PLACE), 0.4)).mono(0.12).hall(3.6, 0.32).level(10.2)));
    v.push(one(|| new("Leads", "Hands in the air").a(SHAPES, &[(PLACE, SAW), (LEVEL, 0.65)]).many(0, 9.0, 0.5, 0.75, 1.0).b(SHAPES, &[(OCTAVE, -1.0), (PLACE, SAW), (LEVEL, 0.5)]).many(1, 5.0, 0.4, 0.8, 0.8).c("Three saws", &[(OCTAVE, 1.0), (PLACE, 0.4), (LEVEL, 0.35)]).many(2, 5.0, 0.55, 1.0, 1.0).noise(0.0, 0.14, 0.8).f1(kind::LOW24, 9000.0, 0.05, 0.0, &[]).floor(140.0).env(1, 0.002, 0.6, 0.9, 0.3)
        .hands((HZ, -0.5), (a(DETUNE), 0.25), (HZ, -0.4)).fx(1, fx::BANDS, 0.35, 0.4, 0.5, 0.6).echo("1/8 dot", 0.35, 0.18).hall(3.0, 0.24).level(6.3)));
    v.push(one(|| new("Leads", "Hand over an aerial").a("Sine to saw", &[(OCTAVE, 0.0), (PLACE, 0.12), (CHANCE, 0.0)]).open().env(1, 0.12, 0.3, 1.0, 0.25).lfo(1, "Sine", Hz(6.0), &[]).link(LFO1, a(FINE), 0.16).lfo(2, "Drift", Hz(2.0), &[]).link(LFO2, a(FINE), 0.05).hands((a(PLACE), 0.4), (LFO, 0.08), (LOUD, -0.4)).mono(0.32).hall(2.8, 0.28).level(6.9)));
    v.push(one(|| new("Leads", "Drill flute").a("Flute", &[(OCTAVE, 0.0), (PLACE, 0.35), (CHANCE, 0.0)]).b("Harmonica", &[(PLACE, 0.1), (LEVEL, 0.2)]).noise(6.0, 0.3, 0.6).f1(kind::LOW24, 2400.0, 0.15, 0.0, &[(F::KEYS, 0.4)]).env(1, 0.02, 0.5, 0.55, 0.12).env(3, 0.0, 0.04, 0.0, 0.05).link(ENV3, NOISE, 0.35).link(ENV3, TUNE, -0.03).lfo(1, "Sine", Hz(5.0), &[(L::FADE, 0.5)]).link(LFO1, LOUD, 0.03)
        .hands((HZ, -0.3), (NOISE, 0.3), (a(PLACE), 0.4)).solo(0.02).echo("1/8 dot", 0.3, 0.15).hall(1.7, 0.2).level(5.8)));
    v.push(one(|| new("Leads", "Broken phone line").a("Modem", &[(OCTAVE, -1.0), (PLACE, 0.3), (CHANCE, 0.0)]).b("Yell", &[(PLACE, 0.2), (LEVEL, 0.4)]).f1(kind::BAND12, 1400.0, 0.35, 0.0, &[(F::DRIVE, 0.5), (F::KEYS, 0.2)]).lfo(1, "Chance", Beat("1/16"), &[]).link(LFO1, a(PLACE), 0.25).hands((HZ, 0.25), (fx_at(0, K::TWO), 0.3), (a(PLACE), 0.5)).fx(1, fx::CRUSH, 0.5, 0.25, 0.7, 0.8).fx(2, fx::CLIP, 0.4, 0.5, 0.7, 0.6).mono(0.03).level(11.9)));

    // ---- Plucks ----
    v.push(one(|| new("Plucks", "Bottles on a wall").a("Flute", &[(OCTAVE, 1.0), (PLACE, 0.05), (CHANCE, 0.0)]).noise(6.0, 0.0, 0.6).open().env(1, 0.0, 0.28, 0.0, 0.14).env(3, 0.0, 0.05, 0.0, 0.05).link(ENV3, NOISE, 0.8).link(ENV3, TUNE, -0.02).link(src::CHANCE, a(PAN), 0.3).hands((a(PLACE), 0.5), (NOISE, 0.35), (a(PLACE), 0.4)).echo("1/8", 0.3, 0.16).hall(1.6, 0.22).level(12.0)));
    v.push(one(|| new("Plucks", "Strings, plucked").a("Bowed", &[(PLACE, 0.5), (LEVEL, 0.65)]).many(0, 4.0, 0.3, 1.0, 0.9).b("Plucked", &[(PLACE, 0.5), (LEVEL, 0.5), (OCTAVE, 0.0)]).f1(kind::LOW12, 900.0, 0.1, 0.3, &[(F::KEYS, 0.6)]).env(1, 0.002, 0.32, 0.0, 0.2).env(2, 0.0, 0.07, 0.0, 0.1).link(src::VEL, HZ, 0.15).hands((HZ, 0.3), (a(DETUNE), 0.35), (HZ, 0.25)).hall(2.2, 0.28).level(12.6)));
    v.push(one(|| new("Plucks", "Steel sun").a("Struck bar", &[(OCTAVE, 0.0), (PLACE, 0.1), (LEVEL, 0.4), (CHANCE, 0.0)]).b("FM 2 to 1", &[(PLACE, 0.25), (LEVEL, 0.6), (CHANCE, 0.0)]).open().env(1, 0.0, 0.55, 0.0, 0.3).env(3, 0.0, 0.12, 0.0, 0.1).link(ENV3, b(PLACE), 0.35).lfo(1, "Sine", Hz(6.3), &[]).link(LFO1, LOUD, 0.03).hands((b(PLACE), 0.35), (a(LEVEL), 0.4), (LFO, 0.08)).fx(1, fx::COPIES, 0.5, 0.25, 0.3, 0.4).hall(1.5, 0.16).level(11.8)));
    v.push(one(|| new("Plucks", "Dream in reverse").a("Crystal", &[(OCTAVE, 0.0), (PLACE, 0.3), (LEVEL, 0.5)]).many(0, 2.0, 0.25, 1.0, 1.0).b("Sine to saw", &[(PLACE, 0.2), (LEVEL, 0.5)]).f1(kind::LOW24, 1500.0, 0.3, 0.25, &[(F::KEYS, 0.5)]).env(1, 0.0, 0.5, 0.0, 0.5).env(2, 0.0, 0.4, 0.0, 0.3).hands((HZ, 0.3), (fx_at(0, K::MIX), 0.4), (a(PLACE), 0.4)).fx(1, fx::ECHO, beat("1/8 T"), 0.72, 0.5, 0.45).fx(2, fx::SHIMMER, 0.45, 0.6, 0.5, 0.4).level(14.5)));
    v.push(one(|| new("Plucks", "Dark trap pluck").a("FM 1 to 3", &[(PLACE, 0.1), (CHANCE, 0.0)]).b("Bell", &[(OCTAVE, -1.0), (PLACE, 0.4), (LEVEL, 0.35), (CHANCE, 0.0)]).f1(kind::LOW24, 1300.0, 0.1, 0.12, &[(F::KEYS, 0.3)]).env(1, 0.0, 0.5, 0.0, 0.2).env(2, 0.0, 0.08, 0.0, 0.1).link(ENV2, a(PLACE), 0.35).lfo(1, "Drift", Hz(0.8), &[]).link(LFO1, a(FINE), 0.05).link(LFO1, b(FINE), 0.05).hands((HZ, 0.3), (b(LEVEL), 0.3), (HZ, 0.25))
        .echo("1/4", 0.3, 0.14).hall(2.4, 0.24).level(9.4)));
    v.push(one(|| new("Plucks", "Trance over water").a("Two saws", &[(PLACE, 0.25), (LEVEL, 0.6)]).many(0, 3.0, 0.38, 0.9, 1.0).b("Pulse width", &[(OCTAVE, 1.0), (PLACE, 0.4), (LEVEL, 0.3)]).f1(kind::DIRTY, 650.0, 0.4, 0.42, &[]).env(1, 0.0, 0.42, 0.0, 0.3).env(2, 0.0, 0.2, 0.0, 0.2).lfo(1, "Triangle", Beat("4 bars"), &[]).link(LFO1, HZ, 0.12).hands((HZ, 0.3), (f1(F::RES), 0.35), (HZ, 0.25)).echo("1/8 dot", 0.55, 0.34).hall(2.6, 0.2).level(11.4)));

    // ---- Bells ----
    v.push(one(|| new("Bells", "Ice cream van").a("Tines", &[(OCTAVE, 1.0), (PLACE, 0.25), (CHANCE, 0.0)]).b("Octaves", &[(OCTAVE, 0.0), (PLACE, 0.4), (LEVEL, 0.25)]).open().env(1, 0.0, 0.9, 0.0, 0.6).lfo(1, "Drift", Hz(3.0), &[]).link(LFO1, a(FINE), 0.1).link(LFO1, b(FINE), 0.1).link(src::CHANCE, a(FINE), 0.04).hands((a(PLACE), -0.25), (LFO, 0.1), (b(LEVEL), 0.4)).fx(1, fx::CRUSH, 0.35, 0.12, 0.6, 0.5).hall(1.2, 0.14).level(10.9)));
    v.push(one(|| new("Bells", "Bell for a hard beat").a("Chimes", &[(OCTAVE, 0.0), (PLACE, 0.45), (LEVEL, 0.5), (CHANCE, 0.0)]).b("FM 1 to 5", &[(PLACE, 0.35), (LEVEL, 0.55), (CHANCE, 0.0)]).open().env(1, 0.0, 1.3, 0.0, 0.7).env(3, 0.0, 0.4, 0.0, 0.3).link(ENV3, b(PLACE), 0.3).link(ENV3, a(LEVEL), 0.2).hands((b(PLACE), 0.3), (a(LEVEL), 0.3), (b(PLACE), 0.3)).fx(1, fx::TUBE, 0.25, 0.6, 0.65, 0.5).echo("1/8 dot", 0.3, 0.12).hall(2.0, 0.2).level(8.0)));
    v.push(one(|| new("Bells", "Slow gong").a("Gong", &[(OCTAVE, -1.0), (PLACE, 0.1), (LEVEL, 0.7)]).many(0, 3.0, 0.24, 1.0, 1.0).b("Gong", &[(OCTAVE, -1.0), (PLACE, 0.4), (SEMI, 5.0), (FINE, 31.0), (LEVEL, 0.45)]).many(1, 2.0, 0.3, 1.0, 1.0).open().env(1, 0.02, 5.0, 0.0, 3.5).env(3, 0.5, 2.5, 0.0, 2.0).link(ENV3, a(PLACE), 0.45).hands((a(PLACE), 0.3), (b(LEVEL), 0.4), (b(PLACE), 0.4)).hall(5.5, 0.34).level(4.8)));
    v.push(one(|| new("Bells", "Wind chimes").a("Struck bar", &[(OCTAVE, 2.0), (PLACE, 0.6), (LEVEL, 0.55), (CHANCE, 0.0)]).b("Primes", &[(OCTAVE, 2.0), (PLACE, 0.05), (LEVEL, 0.2)]).open().env(1, 0.0, 1.1, 0.0, 0.9).arp(6.0, "1/16 T", 2.0, 0.8, &[0.9, 0.0, 0.5, 0.0, 0.0, 0.7, 0.4, 0.0, 0.8, 0.0, 0.0], &[0.0, 0.0, 7.0, 0.0, 0.0, 2.0, 12.0, 0.0, 5.0]).p(&[(P::APART, 0.8)]).hands((a(PLACE), -0.4), (ARP + A::CHANCE as usize, -0.5), (b(LEVEL), 0.4)).hall(4.0, 0.36).level(15.1)));
    v.push(one(|| new("Bells", "Prayer bell, filtered").a("Bowl", &[(OCTAVE, 0.0), (PLACE, 0.2), (LEVEL, 0.65)]).many(0, 2.0, 0.18, 1.0, 0.7).b("Bell", &[(OCTAVE, 0.0), (PLACE, 0.1), (LEVEL, 0.35)]).f1(kind::PHASER4, 700.0, 0.3, 0.0, &[(F::MORE, 0.4)]).lfo(1, "Sine", Hz(0.33), &[]).link(LFO1, HZ, 0.2).env(1, 0.0, 3.4, 0.0, 2.4).hands((b(LEVEL), 0.3), (f1(F::RES), 0.45), (HZ, 0.3)).hall(4.6, 0.36).level(9.2)));

    // ---- Keys ----
    v.push(one(|| new("Keys", "Rainy window").a("Tines", &[(PLACE, 0.75), (CHANCE, 0.0)]).b(SHAPES, &[(PLACE, 0.1), (LEVEL, 0.45), (CHANCE, 0.0)]).noise(3.0, 0.16, 0.55).f1(kind::LOW12, 1300.0, 0.0, 0.1, &[]).env(1, 0.002, 1.8, 0.0, 0.3).env(2, 0.0, 0.3, 0.0, 0.2).lfo(1, "Drift", Hz(1.6), &[]).lfo(2, "Sine", Hz(0.8), &[]).link(LFO1, a(FINE), 0.12).link(LFO1, b(FINE), 0.12).link(LFO2, a(FINE), 0.05).link(LFO2, b(FINE), 0.05)
        .hands((HZ, 0.3), (fx_at(0, K::TWO), 0.3), (LFO, 0.1)).fx(1, fx::CRUSH, 0.38, 0.1, 0.45, 0.7).fx(2, fx::TUBE, 0.25, 0.65, 0.35, 0.7).hall(1.2, 0.12).level(2.9)));
    v.push(one(|| new("Keys", "Slow jam tines").a("FM 1 to 1", &[(PLACE, 0.18), (CHANCE, 0.0), (LEVEL, 0.65)]).b("Tines", &[(OCTAVE, 0.0), (PLACE, 0.35), (LEVEL, 0.35), (CHANCE, 0.0)]).c("Sine to saw", &[(PLACE, 0.1), (LEVEL, 0.3), (FINE, 6.0)]).open().env(1, 0.0, 3.0, 0.1, 0.5).env(3, 0.0, 0.5, 0.0, 0.3).link(ENV3, a(PLACE), 0.18).link(src::VEL, a(PLACE), 0.2).lfo(1, "Sine", Hz(3.4), &[]).link(LFO1, a(PAN), 0.18).link(LFO1, b(PAN), -0.18)
        .hands((a(PLACE), 0.3), (b(LEVEL), 0.35), (LFO, 0.1)).fx(1, fx::PHASER, 0.3, 0.5, 0.2, 0.35).chorus(0.35).hall(2.0, 0.18).level(5.4)));
    v.push(one(|| new("Keys", "Warped upright").a("Struck string", &[(PLACE, 0.55), (LEVEL, 0.7)]).many(0, 3.0, 0.24, 1.0, 0.5).b("Struck string", &[(PLACE, 0.75), (OCTAVE, 0.0), (FINE, 17.0), (LEVEL, 0.35)]).f1(kind::LOW24, 2400.0, 0.0, 0.12, &[(F::KEYS, 0.6)]).env(1, 0.0, 1.9, 0.0, 0.25).env(2, 0.0, 0.4, 0.0, 0.2).lfo(1, "Sine", Hz(0.55), &[]).link(LFO1, TUNE, 0.004).link(src::VEL, HZ, 0.12)
        .hands((HZ, -0.35), (b(LEVEL), 0.35), (LFO, 0.15)).fx(1, fx::TUBE, 0.3, 0.7, 0.45, 0.7).hall(1.0, 0.14).level(6.8)));
    v.push(one(|| new("Keys", "House organ, second drawer").a("Drawbars", &[(PLACE, 0.08), (CHANCE, 0.0), (LEVEL, 0.75)]).b("Click and tone", &[(OCTAVE, 1.0), (PLACE, 0.7), (LEVEL, 0.15), (CHANCE, 0.0)]).f1(kind::LOW24, 1700.0, 0.1, 0.0, &[]).env(1, 0.0, 0.5, 0.35, 0.07).p(&[(P::TOUCH, 0.25)]).hands((a(PLACE), 0.35), (b(LEVEL), 0.45), (HZ, 0.3)).fx(1, fx::CLIP, 0.25, 0.3, 0.55, 0.6).hall(1.1, 0.12).level(2.1)));
    v.push(one(|| new("Keys", "Toy organ").a("Harmonica", &[(OCTAVE, 0.0), (PLACE, 0.25), (CHANCE, 0.0)]).b("Harmonica", &[(OCTAVE, 0.0), (PLACE, 0.5), (FINE, 14.0), (LEVEL, 0.45)]).noise(6.0, 0.14, 0.5).f1(kind::BAND12, 1500.0, 0.05, 0.0, &[(F::MIX, 0.6)]).env(1, 0.03, 0.1, 1.0, 0.06).lfo(1, "Drift", Hz(2.0), &[]).link(LFO1, LOUD, 0.02).p(&[(P::TOUCH, 0.1)]).hands((HZ, 0.25), (b(LEVEL), 0.35), (b(FINE), 0.1)).hall(0.9, 0.12).level(2.8)));

    // ---- Pads ----
    v.push(one(|| new("Pads", "Wide and patient").a(SHAPES, &[(PLACE, SAW), (LEVEL, 0.55)]).many(0, 6.0, 0.42, 0.9, 1.0).b("Saw to square", &[(OCTAVE, -1.0), (PLACE, 0.6), (LEVEL, 0.45)]).many(1, 3.0, 0.32, 0.9, 0.7).f1(kind::LADDER, 420.0, 0.15, 0.22, &[]).env(1, 0.6, 1.0, 0.95, 1.8).env(2, 1.6, 3.0, 0.55, 1.6).lfo(1, "Sine", Hz(0.12), &[]).link(LFO1, HZ, 0.06).hands((HZ, 0.35), (a(DETUNE), 0.3), (HZ, 0.3)).fx(1, fx::COPIES, 0.45, 0.4, 0.5, 0.4).hall(3.0, 0.24).level(10.8)));
    v.push(one(|| new("Pads", "Fog with teeth").a("Phaser saw", &[(PLACE, 0.4), (LEVEL, 0.55)]).many(0, 3.0, 0.4, 1.0, 1.0).b("Scattered", &[(OCTAVE, 1.0), (PLACE, 0.5), (LEVEL, 0.3)]).noise(4.0, 0.22, 0.6).f1(kind::BAND12, 800.0, 0.2, 0.0, &[(F::MIX, 0.8)]).env(1, 1.2, 1.0, 1.0, 2.6).lfo(1, "Drift", Hz(0.25), &[]).lfo(2, "Triangle", Hz(0.07), &[]).link(LFO1, HZ, 0.15).link(LFO2, a(PLACE), 0.5).link(LFO1, b(PLACE), 0.35)
        .hands((HZ, 0.3), (b(LEVEL), 0.4), (NOISE, 0.4)).hall(5.0, 0.4).level(15.5)));
    v.push(one(|| new("Pads", "Drone under the bridge").a("Rust", &[(OCTAVE, -2.0), (PLACE, 0.3), (LEVEL, 0.6)]).many(0, 3.0, 0.3, 1.0, 0.9).b("Fifths", &[(OCTAVE, -1.0), (PLACE, 0.5), (LEVEL, 0.5), (FINE, 5.0)]).many(1, 2.0, 0.26, 1.0, 1.0).f1(kind::LOW24, 900.0, 0.2, 0.0, &[(F::DRIVE, 0.2)]).env(1, 1.8, 1.0, 1.0, 3.5).lfo(1, "Chaos", Hz(0.15), &[]).link(LFO1, a(PLACE), 0.3).link(LFO1, HZ, 0.08).hands((HZ, 0.35), (a(PLACE), 0.4), (b(PLACE), 0.4)).fx(1, fx::ROOM, 0.9, 0.75, 0.3, 0.45).level(8.6)));
    v.push(one(|| new("Pads", "Chords made of breath").a("Flute", &[(PLACE, 0.2), (LEVEL, 0.55)]).many(0, 4.0, 0.3, 1.0, 1.0).noise(6.0, 0.5, 0.6).p(&[(P::NOISE_TO, 0.0)]).f1(kind::VOWELS, 1000.0, 0.25, 0.0, &[(F::MORE, 0.75), (F::MIX, 0.5)]).env(1, 0.7, 1.0, 0.9, 1.6).lfo(1, "Sine", Hz(0.2), &[]).link(LFO1, f1(F::MORE), 0.2).link(LFO1, NOISE, 0.12).hands((a(PLACE), 0.4), (NOISE, 0.3), (f1(F::MORE), -0.5)).hall(3.6, 0.34).level(5.8)));

    // ---- Voices ----
    v.push(one(|| new("Voices", "Thirty singers").a("Choir", &[(PLACE, 0.1), (LEVEL, 0.55)]).many(0, 7.0, 0.36, 1.0, 1.0).b("Vowels", &[(PLACE, 0.75), (LEVEL, 0.45)]).many(1, 5.0, 0.32, 1.0, 0.9).noise(6.0, 0.18, 0.6).f1(kind::LOW24, 3400.0, 0.0, 0.0, &[]).env(1, 0.35, 0.8, 0.9, 0.9).lfo(1, "Sine", Hz(4.9), &[(L::FADE, 0.8)]).lfo(2, "Drift", Hz(0.5), &[]).link(LFO1, a(FINE), 0.035).link(LFO1, b(FINE), -0.03).link(LFO2, a(PLACE), 0.12)
        .hands((HZ, 0.25), (a(PLACE), 0.6), (b(PLACE), -0.5)).hall(3.2, 0.34).level(11.4)));
    v.push(one(|| new("Voices", "Boys in the gallery").a("Child", &[(OCTAVE, 0.0), (PLACE, 0.3), (LEVEL, 0.55)]).many(0, 5.0, 0.28, 1.0, 0.9).b("Flute", &[(PLACE, 0.2), (LEVEL, 0.35)]).many(1, 2.0, 0.2, 1.0, 1.0).f1(kind::LOW12, 4200.0, 0.0, 0.0, &[]).env(1, 0.18, 0.6, 0.9, 0.7).env(3, 0.3, 1.5, 0.4, 0.5).link(ENV3, a(PLACE), 0.3).lfo(1, "Sine", Hz(5.6), &[(L::FADE, 1.0)]).link(LFO1, a(FINE), 0.03).hands((a(PLACE), 0.4), (b(LEVEL), 0.4), (a(PLACE), -0.3)).hall(5.0, 0.42).level(9.5)));
    v.push(one(|| new("Voices", "Low men, closed mouths").a("Throat", &[(OCTAVE, -1.0), (PLACE, 0.05), (LEVEL, 0.6)]).many(0, 5.0, 0.3, 1.0, 0.8).b("Sine to saw", &[(OCTAVE, -1.0), (PLACE, 0.25), (LEVEL, 0.5)]).many(1, 3.0, 0.24, 1.0, 0.6).f1(kind::LOW24, 700.0, 0.1, 0.0, &[]).env(1, 0.3, 0.5, 1.0, 0.8).lfo(1, "Sine", Hz(4.3), &[(L::FADE, 0.9)]).link(LFO1, a(FINE), 0.03).hands((HZ, 0.35), (a(PLACE), 0.6), (HZ, 0.3)).hall(3.8, 0.34).level(4.4)));
    v.push(one(|| new("Voices", "Chopped from a record").a("Talking pulse", &[(PLACE, 0.3), (LEVEL, 0.6)]).many(0, 2.0, 0.24, 1.0, 0.6).b("Whisper", &[(PLACE, 0.4), (LEVEL, 0.4)]).f1(kind::VOWELS, 1150.0, 0.45, 0.0, &[(F::MORE, 0.1), (F::MIX, 0.65)]).env(1, 0.005, 0.3, 0.3, 0.08).env(3, 0.0, 0.18, 0.0, 0.1).link(ENV3, f1(F::MORE), 0.55).link(ENV3, TUNE, -0.045).link(src::CHANCE, f1(F::MORE), 0.12).hands((HZ, 0.15), (f1(F::MORE), 0.5), (TUNE, 0.25))
        .fx(1, fx::CRUSH, 0.35, 0.18, 0.7, 0.5).echo("1/8 dot", 0.3, 0.16).hall(1.4, 0.16).level(20.3)));
    v.push(one(|| new("Voices", "Machine that says yes").a("Talking saw", &[(PLACE, 0.1), (CHANCE, 0.0), (OCTAVE, -1.0)]).b("Overtone singer", &[(OCTAVE, -1.0), (PLACE, 0.1), (LEVEL, 0.4)]).f1(kind::PEAKS, 500.0, 0.6, 0.0, &[(F::MORE, 0.65), (F::MIX, 0.6)]).env(1, 0.004, 0.5, 0.9, 0.09).env(3, 0.0, 0.32, 0.0, 0.1).link(ENV3, a(PLACE), 0.6).link(ENV3, HZ, 0.15).link(ENV3, b(PLACE), 0.5).hands((HZ, 0.2), (b(LEVEL), 0.4), (a(PLACE), 0.6)).fx(1, fx::TUBE, 0.3, 0.5, 0.7, 0.6).mono(0.06).level(15.9)));

    // ---- Strings and brass ----
    v.push(one(|| new("Strings and brass", "Sixty bows").a("Bowed", &[(PLACE, 0.3), (LEVEL, 0.55)]).many(0, 8.0, 0.42, 1.0, 1.0).b("Strings", &[(PLACE, 0.5), (OCTAVE, 0.0), (LEVEL, 0.5)]).many(1, 6.0, 0.36, 1.0, 0.9).f1(kind::LOW12, 2600.0, 0.0, 0.08, &[(F::KEYS, 0.4)]).env(1, 0.16, 0.6, 0.9, 0.45).env(2, 0.3, 0.8, 0.5, 0.4).lfo(1, "Sine", Hz(5.3), &[(L::FADE, 0.6)]).link(LFO1, a(FINE), 0.03).link(LFO1, b(FINE), -0.025).link(src::VEL, HZ, 0.12)
        .hands((HZ, 0.3), (a(DETUNE), 0.25), (HZ, 0.25)).hall(2.6, 0.28).level(4.2)));
    v.push(one(|| new("Strings and brass", "Basses, slowly").a("Bowed", &[(OCTAVE, -1.0), (PLACE, 0.15), (LEVEL, 0.65)]).many(0, 5.0, 0.32, 1.0, 0.7).b("Bowed", &[(OCTAVE, -2.0), (PLACE, 0.5), (LEVEL, 0.45)]).many(1, 3.0, 0.26, 1.0, 0.4).noise(1.0, 0.07, 0.55).f1(kind::LOW24, 720.0, 0.1, 0.1, &[]).env(1, 0.45, 1.0, 1.0, 0.9).env(2, 1.4, 1.5, 0.6, 0.8).hands((HZ, 0.35), (b(LEVEL), 0.35), (HZ, 0.35)).hall(3.4, 0.3).level(4.0)));
    v.push(one(|| new("Strings and brass", "Ballroom machine").a("Strings", &[(PLACE, 0.8), (LEVEL, 0.55)]).b("Strings", &[(OCTAVE, 1.0), (PLACE, 0.6), (LEVEL, 0.45), (FINE, 7.0)]).f1(kind::HIGH12, 320.0, 0.05, 0.0, &[]).env(1, 0.05, 0.4, 1.0, 0.35).hands((HZ, -0.3), (b(LEVEL), 0.35), (HZ, 0.3)).fx(1, fx::COPIES, 0.55, 0.65, 0.45, 0.85).fx(2, fx::PHASER, 0.35, 0.55, 0.3, 0.45).hall(1.6, 0.2).level(8.2)));
    v.push(one(|| new("Strings and brass", "Brass on the one").a("Brass", &[(PLACE, 0.5), (LEVEL, 0.65)]).many(0, 3.0, 0.28, 1.0, 0.7).b("Brass", &[(OCTAVE, -1.0), (PLACE, 0.65), (LEVEL, 0.45)]).many(1, 2.0, 0.22, 1.0, 0.4).f1(kind::LADDER, 700.0, 0.1, 0.4, &[(F::DRIVE, 0.25)]).env(1, 0.008, 0.35, 0.3, 0.1).env(2, 0.018, 0.22, 0.2, 0.1).env(3, 0.0, 0.05, 0.0, 0.05).link(ENV3, TUNE, -0.03).link(src::VEL, f1(F::BY_ENV), 0.12)
        .hands((HZ, 0.3), (a(PLACE), 0.4), (HZ, 0.25)).fx(1, fx::BANDS, 0.3, 0.3, 0.55, 0.6).hall(1.3, 0.16).level(14.8)));
    v.push(one(|| new("Strings and brass", "Horns behind the hill").a("Brass", &[(OCTAVE, -1.0), (PLACE, 0.25), (LEVEL, 0.7)]).many(0, 4.0, 0.26, 1.0, 0.8).c("Sine to saw", &[(OCTAVE, -1.0), (PLACE, 0.2), (LEVEL, 0.4)]).f1(kind::LOW24, 520.0, 0.05, 0.14, &[(F::KEYS, 0.5)]).env(1, 0.12, 0.8, 0.9, 0.6).env(2, 0.5, 1.2, 0.6, 0.5).link(src::VEL, HZ, 0.12).hands((HZ, 0.35), (a(PLACE), 0.4), (HZ, 0.35)).hall(4.4, 0.4).level(0.0)));
    v.push(one(|| new("Strings and brass", "End of the world").a("Brass", &[(OCTAVE, -2.0), (PLACE, 0.8), (LEVEL, 0.7)]).many(0, 5.0, 0.4, 1.0, 0.8).b("Growl", &[(OCTAVE, -1.0), (PLACE, 0.3), (LEVEL, 0.45)]).many(1, 3.0, 0.35, 1.0, 1.0).f1(kind::LADDER, 380.0, 0.2, 0.35, &[(F::DRIVE, 0.5)]).env(1, 0.03, 2.2, 0.6, 1.6).env(2, 0.12, 1.6, 0.25, 1.0).hands((HZ, 0.3), (b(PLACE), 0.5), (HZ, 0.3)).fx(1, fx::CLIP, 0.45, 0.6, 0.6, 0.7).fx(2, fx::ROOM, 0.85, 0.7, 0.4, 0.4).level(5.0)));

    // ---- Chords and stabs ----
    v.push(one(|| new("Chords and stabs", "Minor in a warehouse").a(SHAPES, &[(PLACE, SAW), (STACK, 9.0), (LEVEL, 0.75)]).many(0, 8.0, 0.25, 1.0, 0.8).f1(kind::LADDER, 520.0, 0.35, 0.42, &[(F::DRIVE, 0.3), (F::KEYS, 0.1)]).env(1, 0.0, 0.3, 0.0, 0.15).env(2, 0.0, 0.16, 0.0, 0.1).hands((HZ, 0.3), (f1(F::RES), 0.35), (HZ, 0.3)).fx(1, fx::CLIP, 0.3, 0.4, 0.65, 0.6).echo("1/8 dot", 0.4, 0.22).hall(1.6, 0.16).level(18.0)));
    v.push(one(|| new("Chords and stabs", "Nineties piano chord").a("Struck string", &[(PLACE, 0.95), (STACK, 8.0), (LEVEL, 0.7)]).many(0, 8.0, 0.2, 1.0, 0.7).b("Tines", &[(OCTAVE, 1.0), (PLACE, 0.2), (LEVEL, 0.25)]).f1(kind::HIGH12, 180.0, 0.0, 0.0, &[]).env(1, 0.0, 0.9, 0.0, 0.12).hands((a(PLACE), -0.4), (b(LEVEL), 0.4), (HZ, 0.3)).fx(1, fx::CLIP, 0.4, 0.4, 0.75, 0.7).hall(1.4, 0.16).level(9.0)));
    v.push(one(|| new("Chords and stabs", "Dub chord in the rain").a("Low-pass saw", &[(PLACE, 0.4), (STACK, 9.0), (LEVEL, 0.7)]).many(0, 4.0, 0.2, 1.0, 0.7).c("Low-pass saw", &[(SEMI, 10.0), (PLACE, 0.38), (LEVEL, 0.4)]).noise(4.0, 0.12, 0.6).f1(kind::BAND12, 600.0, 0.25, 0.12, &[(F::MIX, 0.75), (F::KEYS, 0.1)]).env(1, 0.002, 0.22, 0.0, 0.2).env(2, 0.0, 0.12, 0.0, 0.1).lfo(1, "Sine", Beat("4 bars"), &[]).link(LFO1, HZ, 0.12)
        .hands((HZ, 0.3), (c(LEVEL), 0.3), (HZ, 0.3)).rack(&[(C::DELAY, 1.0), (C::DELAY_KIND, 3.0), (C::DELAY_SYNC, 8.0), (C::DELAY_BACK, 0.68), (C::DELAY_MIX, 0.36)]).hall(3.0, 0.22).level(15.4)));
    v.push(one(|| new("Chords and stabs", "Garage chord").a("Drawbars", &[(PLACE, 0.3), (STACK, 9.0), (LEVEL, 0.65)]).many(0, 4.0, 0.12, 1.0, 0.5).b("Pulse width", &[(SEMI, 10.0), (PLACE, 0.3), (LEVEL, 0.35)]).c("Pulse width", &[(OCTAVE, 1.0), (SEMI, 2.0), (PLACE, 0.3), (LEVEL, 0.3)]).f1(kind::LOW24, 2200.0, 0.1, 0.12, &[]).env(1, 0.0, 0.32, 0.25, 0.06).env(2, 0.0, 0.1, 0.0, 0.1).p(&[(P::TOUCH, 0.3)]).hands((HZ, 0.3), (c(LEVEL), 0.35), (HZ, 0.25)).chorus(0.25).hall(1.0, 0.14).level(9.4)));
    v.push(one(|| new("Chords and stabs", "Seventh with dust").a("FM 1 to 1", &[(PLACE, 0.15), (STACK, 9.0), (LEVEL, 0.65), (CHANCE, 0.0)]).many(0, 4.0, 0.15, 1.0, 0.6).b("FM 1 to 1", &[(SEMI, 10.0), (PLACE, 0.12), (LEVEL, 0.42)]).noise(3.0, 0.2, 0.55).f1(kind::LOW12, 1100.0, 0.0, 0.0, &[]).env(1, 0.004, 1.6, 0.0, 0.35).lfo(1, "Drift", Hz(1.1), &[]).link(LFO1, TUNE, 0.006).hands((HZ, 0.3), (NOISE, 0.35), (TUNE, -0.04)).fx(1, fx::CRUSH, 0.42, 0.12, 0.4, 0.7).hall(1.4, 0.14).level(10.4)));

    // ---- Sequences ----
    v.push(one(|| new("Sequences", "Tunnel at six in the morning").a("Low-pass square", &[(OCTAVE, -1.0), (PLACE, 0.3), (CHANCE, 0.0)]).bottom(0.5).open().env(1, 0.0, 0.16, 0.0, 0.05).env(3, 0.0, 0.1, 0.0, 0.05).link(ENV3, a(PLACE), 0.2).lfo(1, "Triangle", Beat("4 bars"), &[]).link(LFO1, a(PLACE), 0.16).solo(0.0).arp(8.0, "1/16", 1.0, 0.6, &[0.9, 0.5, 0.7, 0.5, 0.9, 0.5, 0.8, 0.6], &[0.0, 0.0, 0.0, 3.0, 0.0, 0.0, -2.0, 0.0])
        .hands((a(PLACE), 0.25), (fx_at(0, K::MIX), 0.4), (a(PLACE), 0.2)).fx(1, fx::ECHO, beat("1/8 T"), 0.5, 0.35, 0.3).level(9.3)));
    v.push(one(|| new("Sequences", "Melody for a lift").a("FM 1 to 2", &[(PLACE, 0.15), (CHANCE, 0.0)]).b("Struck bar", &[(OCTAVE, 1.0), (PLACE, 0.5), (LEVEL, 0.3)]).open().env(1, 0.0, 0.3, 0.0, 0.25).arp(0.0, "1/8 T", 3.0, 0.7, &[1.0, 0.7, 0.8, 0.0, 0.7, 0.9], &[0.0, 0.0, 0.0, 0.0, 12.0, 0.0]).link(src::OTHER, a(PAN), 0.25).hands((a(PLACE), 0.35), (b(LEVEL), 0.4), (a(PLACE), 0.3)).echo("1/8", 0.4, 0.2).hall(2.0, 0.2).level(10.9)));
    v.push(one(|| new("Sequences", "Bits that gallop").a("Square family", &[(OCTAVE, 0.0), (PLACE, 0.2), (CHANCE, 0.0)]).f1(kind::DIRTY, 900.0, 0.5, 0.25, &[]).env(1, 0.0, 0.1, 0.0, 0.03).env(2, 0.0, 0.07, 0.0, 0.05).lfo(1, "Chance", Beat("1/4"), &[]).link(LFO1, a(PLACE), 0.3).solo(0.0).arp(2.0, "1/32", 2.0, 0.5, &[1.0, 0.0, 0.6, 0.8, 0.9, 0.0, 0.0, 0.0], &[0.0]).hands((HZ, 0.3), (a(PLACE), 0.5), (HZ, 0.3)).echo("1/8 dot", 0.35, 0.18).level(16.6)));

    // ---- Atmospheres ----
    v.push(one(|| new("Atmospheres", "Record without music").a("Noise in a loop", &[(OCTAVE, -2.0), (PLACE, 0.2), (LEVEL, 0.25)]).noise(3.0, 0.9, 0.55).f1(kind::LOW12, 2400.0, 0.1, 0.0, &[(F::KEYS, 0.1)]).p(&[(P::NOISE_TO, 0.0)]).env(1, 0.3, 1.0, 1.0, 0.8).lfo(1, "Sine", Hz(0.55), &[]).link(LFO1, a(LEVEL), 0.12).hands((HZ, 0.3), (a(LEVEL), 0.4), (HZ, -0.3)).fx(1, fx::TUBE, 0.3, 0.6, 0.45, 0.7).level(15.1)));
    v.push(one(|| new("Atmospheres", "City under water").a("Random walk", &[(OCTAVE, -1.0), (PLACE, 0.2), (LEVEL, 0.5)]).many(0, 4.0, 0.7, 1.0, 1.0).b("Gong", &[(PLACE, 0.6), (LEVEL, 0.35)]).many(1, 3.0, 0.6, 1.0, 1.0).noise(2.0, 0.4, 0.5).p(&[(P::NOISE_TO, 0.0)]).f1(kind::LOW24, 420.0, 0.35, 0.0, &[]).env(1, 1.5, 1.0, 1.0, 3.0).lfo(1, "Drift", Hz(0.3), &[]).lfo(2, "Chance", Hz(0.7), &[(L::SMOOTH, 0.6)]).link(LFO1, HZ, 0.12).link(LFO2, b(PLACE), 0.4).link(LFO2, a(PLACE), 0.3)
        .hands((HZ, 0.3), (b(LEVEL), 0.4), (HZ, 0.3)).fx(1, fx::PHASER, 0.15, 0.7, 0.5, 0.5).fx(2, fx::ROOM, 0.95, 0.75, 0.3, 0.5).level(17.3)));
    v.push(one(|| new("Atmospheres", "Metal dust").a("Dust", &[(OCTAVE, 0.0), (PLACE, 0.2), (LEVEL, 0.45)]).many(0, 5.0, 0.9, 1.0, 1.0).b("Crystal", &[(OCTAVE, 1.0), (PLACE, 0.5), (LEVEL, 0.3)]).f1(kind::HIGH24, 900.0, 0.2, 0.0, &[]).env(1, 0.8, 1.0, 1.0, 2.0).lfo(1, "Chance", Hz(5.0), &[]).link(LFO1, a(PLACE), 0.35).link(LFO1, b(PAN), 0.4).link(LFO1, b(LEVEL), 0.15).hands((HZ, -0.3), (LFO, 0.2), (b(LEVEL), 0.4)).fx(1, fx::ROOM, 0.8, 0.65, 0.7, 0.5).level(16.8)));

    // ---- Risers and falls ----
    v.push(one(|| new("Risers and falls", "Four bars up").a("Three saws", &[(PLACE, 0.4), (LEVEL, 0.55)]).many(0, 5.0, 0.6, 1.0, 1.0).noise(0.0, 0.35, 0.6).p(&[(P::NOISE_TO, 0.0)]).f1(kind::LOW24, 300.0, 0.3, 0.6, &[]).env(1, 1.2, 0.1, 1.0, 0.4).env(2, 8.0, 0.1, 1.0, 0.5).values(&[(ENV + E::N + E::RISE as usize, 0.0)]).link(ENV2, TUNE, 0.25).hands((HZ, 0.25), (NOISE, 0.4), (TUNE, 0.25)).hall(3.0, 0.25).level(8.9)));
    v.push(one(|| new("Risers and falls", "One bar of steam").noise(0.0, 0.8, 0.7).p(&[(P::NOISE_TO, 0.0)]).a("Noise in a loop", &[(OCTAVE, 1.0), (PLACE, 0.8), (LEVEL, 0.2)]).f1(kind::BAND12, 350.0, 0.45, 0.62, &[(F::KEYS, 0.2)]).env(1, 1.6, 0.05, 1.0, 0.12).env(2, 2.0, 0.1, 1.0, 0.2).values(&[(ENV + E::N + E::RISE as usize, -0.2)]).lfo(1, "Fall", Beat("1/16"), &[]).via(LFO1, LOUD, 0.2, M2).link(M1, f1(F::RES), 0.35).link(src::WHEEL, HZ, 0.25).echo("1/8", 0.35, 0.18).hall(1.8, 0.2).level(24.0)));
    v.push(one(|| new("Risers and falls", "Everything falls").a("Chainsaw", &[(PLACE, 0.4), (LEVEL, 0.55)]).many(0, 4.0, 0.5, 1.0, 1.0).b("Sync saw", &[(PLACE, 0.5), (LEVEL, 0.4)]).f1(kind::LADDER, 220.0, 0.35, 0.6, &[]).env(1, 0.0, 3.4, 0.0, 0.6).env(2, 0.0, 3.0, 0.0, 0.5).env(3, 0.0, 3.0, 0.0, 0.5).values(&[(ENV + 2 * E::N + E::FALL as usize, 0.1)]).link(ENV3, TUNE, 0.45).link(ENV3, b(PLACE), 0.4).values(&[(TUNE, -18.0)])
        .hands((HZ, 0.25), (a(PLACE), 0.5), (TUNE, 0.2)).echo("1/8 dot", 0.45, 0.2).hall(3.5, 0.28).level(18.5)));
    v.push(one(|| new("Risers and falls", "Floor gives way").a(SHAPES, &[(OCTAVE, -1.0), (PLACE, 0.05), (CHANCE, 0.0), (LEVEL, 0.9)]).noise(2.0, 0.3, 0.5).open().env(1, 0.0, 2.4, 0.0, 0.5).env(3, 0.0, 1.4, 0.0, 0.3).link(ENV3, TUNE, 0.5).link(ENV3, NOISE, 0.2).hands((a(PLACE), 0.35), (TUNE, -0.2), (a(PLACE), 0.3)).fx(1, fx::TUBE, 0.4, 0.6, 0.4, 0.8).fx(2, fx::ROOM, 0.8, 0.55, 0.3, 0.2).solo(0.0).level(-1.1)));

    // ---- Drum hits ----
    v.push(one(|| new("Drum hits", "Tight kick").a(SHAPES, &[(OCTAVE, -1.0), (PLACE, 0.0), (CHANCE, 0.0), (LEVEL, 0.95)]).noise(0.0, 0.0, 0.8).open().env(1, 0.0, 0.3, 0.0, 0.08).env(3, 0.0, 0.045, 0.0, 0.04).env(4, 0.0, 0.006, 0.0, 0.01).link(ENV3, TUNE, 0.5).link(ENV3 + 1, NOISE, 0.5).hands((fx_at(0, K::ONE), 0.35), (NOISE, 0.15), (TUNE, 0.1)).fx(1, fx::CLIP, 0.35, 0.5, 0.6, 0.8).solo(0.0).p(&[(P::TOUCH, 0.4)]).level(1.5)));
    v.push(one(|| new("Drum hits", "Snare from a tin").a(SHAPES, &[(OCTAVE, 0.0), (PLACE, 0.1), (CHANCE, 0.0), (LEVEL, 0.6)]).b("Plate", &[(OCTAVE, 0.0), (PLACE, 0.6), (LEVEL, 0.3), (CHANCE, 0.0)]).noise(0.0, 0.75, 0.75).open().env(1, 0.0, 0.2, 0.0, 0.08).env(3, 0.0, 0.03, 0.0, 0.03).link(ENV3, TUNE, 0.2).env(2, 0.0, 0.1, 0.0, 0.05).link(ENV2, a(LEVEL), 0.25).hands((P::NOISE_COLOUR as usize, 0.15), (b(LEVEL), 0.4), (NOISE, 0.2)).fx(1, fx::CLIP, 0.4, 0.5, 0.8, 0.7).fx(2, fx::ROOM, 0.3, 0.15, 0.6, 0.2).solo(0.0).level(13.6)));
    v.push(one(|| new("Drum hits", "Closed hat").a("Random tones", &[(OCTAVE, 4.0), (PLACE, 0.4), (LEVEL, 0.4), (KEYS, 0.0), (SEMI, 5.0)]).b("Plate", &[(OCTAVE, 3.0), (SEMI, 3.0), (KEYS, 0.0), (PLACE, 0.2), (LEVEL, 0.4)]).noise(0.0, 0.5, 0.95).p(&[(P::NOISE_TO, 0.0)]).f1(kind::HIGH24, 6500.0, 0.1, 0.0, &[(F::KEYS, 0.2)]).env(1, 0.0, 0.07, 0.0, 0.04).link(src::VEL, ENV + E::DECAY as usize, 0.04).hands((HZ, 0.1), (ENV + E::DECAY as usize, 0.12), (ENV + E::DECAY as usize, 0.1)).solo(0.0).level(24.0)));
    v.push(one(|| new("Drum hits", "Laser tom").a("Laser", &[(OCTAVE, -1.0), (PLACE, 0.02), (CHANCE, 0.0)]).open().env(1, 0.0, 0.42, 0.0, 0.1).env(3, 0.0, 0.2, 0.0, 0.1).link(ENV3, TUNE, 0.35).link(ENV3, a(PLACE), 0.2).hands((a(PLACE), 0.4), (ENV + 2 * E::N + E::DECAY as usize, 0.1), (TUNE, 0.2)).hall(0.9, 0.14).level(13.9)));
    v.push(one(|| new("Drum hits", "Hands together").a("Noise in a loop", &[(OCTAVE, 1.0), (PLACE, 0.6), (LEVEL, 0.15), (KEYS, 0.0)]).noise(0.0, 0.9, 0.6).p(&[(P::NOISE_TO, 0.0)]).f1(kind::BAND12, 1300.0, 0.3, 0.0, &[(F::KEYS, 0.4)]).env(1, 0.0, 0.2, 0.0, 0.1).lfo(1, "Fall", Hz(85.0), &[(L::MODE, 2.0)]).lfo(2, "Fall", Hz(28.0), &[(L::MODE, 1.0)]).env(3, 0.0, 0.03, 0.0, 0.02).via(LFO1 + 1, NOISE, 0.5, ENV3).hands((HZ, 0.15), (fx_at(0, K::MIX), 0.4), (HZ, -0.15)).fx(1, fx::ROOM, 0.35, 0.25, 0.7, 0.3).solo(0.0).level(20.6)));
}

/// Sounds of hard and fast music that were missing.
#[rustfmt::skip]
fn hard(v: &mut Vec<Preset>) {
    use O::*;
    const HZ: usize = f1(F::HZ);
    const TUNE: usize = P::TUNE as usize;
    v.push(one(|| new("Leads", "Vacuum lead").a("Pulse width", &[(PLACE, 0.3), (LEVEL, 0.65)]).many(0, 3.0, 0.42, 1.0, 0.7).b(SHAPES, &[(OCTAVE, -1.0), (PLACE, SAW), (LEVEL, 0.6)]).many(1, 3.0, 0.36, 1.0, 0.5).c("Pulse width", &[(OCTAVE, -1.0), (PLACE, 0.2), (FINE, 9.0), (LEVEL, 0.45)]).f1(kind::LOW24, 5200.0, 0.1, 0.0, &[]).env(3, 0.0, 0.16, 0.0, 0.1).link(ENV3, TUNE, -0.14)
        .lfo(1, "Sine", Hz(5.0), &[]).link(LFO1, a(PLACE), 0.24).link(LFO1, c(PLACE), -0.22).hands((HZ, -0.4), (a(DETUNE), 0.3), (TUNE, 0.25)).fx(1, fx::COPIES, 0.6, 0.4, 0.3, 0.6).mono(0.09).hall(1.4, 0.14).level(11.5)));
    v.push(one(|| new("Leads", "Vacuum lead, falling").a("Three saws", &[(PLACE, 0.4), (LEVEL, 0.65)]).many(0, 3.0, 0.5, 1.0, 0.8).b("Pulse width", &[(OCTAVE, -1.0), (PLACE, 0.35), (LEVEL, 0.6)]).f1(kind::DIRTY, 3400.0, 0.3, 0.0, &[(F::DRIVE, 0.3)]).env(1, 0.0, 0.2, 1.0, 0.5).env(3, 0.05, 1.6, 0.0, 0.4).link(ENV3, TUNE, 0.38).values(&[(TUNE, -12.0)]).lfo(1, "Sine", Hz(6.2), &[]).link(LFO1, b(PLACE), 0.3)
        .hands((HZ, -0.35), (ENV + 2 * E::N + E::DECAY as usize, 0.25), (TUNE, 0.2)).fx(1, fx::FLANGER, 0.25, 0.5, 0.7, 0.35).mono(0.06).echo("1/8 dot", 0.35, 0.18).level(6.8)));
    v.push(one(|| new("Chords and stabs", "Vacuum chord").a("Pulse width", &[(PLACE, 0.3), (STACK, 9.0), (LEVEL, 0.7)]).many(0, 8.0, 0.3, 1.0, 0.9).b(SHAPES, &[(OCTAVE, -1.0), (PLACE, SAW), (LEVEL, 0.5)]).many(1, 2.0, 0.4, 1.0, 0.4).f1(kind::LOW24, 3800.0, 0.15, 0.0, &[]).env(1, 0.0, 0.6, 0.6, 0.12).env(3, 0.0, 0.11, 0.0, 0.1).link(ENV3, TUNE, -0.12).lfo(1, "Sine", Hz(5.6), &[]).link(LFO1, a(PLACE), 0.24)
        .hands((HZ, -0.4), (a(DETUNE), 0.3), (TUNE, 0.25)).fx(1, fx::COPIES, 0.6, 0.4, 0.3, 0.5).fx(2, fx::CLIP, 0.3, 0.5, 0.7, 0.5).hall(1.2, 0.12).level(0.7)));
    v.push(one(|| new("Leads", "Screech, one note").a(SHAPES, &[(PLACE, SAW), (BEND1, warp::SYNC), (BY1, 0.35), (LEVEL, 0.75)]).many(0, 2.0, 0.3, 1.0, 0.5).f1(kind::BAND12, 1900.0, 0.72, 0.0, &[(F::DRIVE, 0.6), (F::KEYS, 0.4)]).lfo(1, "Fall", Beat("1/8"), &[(L::MODE, 1.0), (L::SMOOTH, 0.1)]).link(LFO1, HZ, 0.12).link(LFO1, a(BY1), 0.15).hands((HZ, 0.15), (a(BY1), 0.4), (HZ, 0.2))
        .fx(1, fx::CLIP, 0.75, 0.8, 0.75, 0.9).fx(2, fx::TONE, 0.35, 0.72, 0.6, 1.0).mono(0.03).hall(1.0, 0.1).level(3.5)));
    v.push(one(|| new("Leads", "Screech that talks").a("Yell", &[(PLACE, 0.3), (LEVEL, 0.7)]).b(SHAPES, &[(PLACE, SAW), (BEND1, warp::FM_SELF), (BY1, 0.4), (LEVEL, 0.5), (FINE, 8.0)]).f1(kind::VOWELS, 1350.0, 0.7, 0.0, &[(F::MORE, 0.3), (F::MIX, 0.85), (F::DRIVE, 0.5)]).lfo_steps(1, &[0.1, 0.8, 0.3, 1.0, 0.0, 0.6, 0.9, 0.2], "1/2").values(&[(LFO + L::SMOOTH as usize, 0.3), (LFO + L::MODE as usize, 1.0)])
        .link(LFO1, f1(F::MORE), 0.45).link(LFO1, a(PLACE), 0.3).hands((HZ, 0.15), (b(BY1), 0.4), (f1(F::MORE), 0.5)).fx(1, fx::CLIP, 0.7, 0.7, 0.75, 0.9).fx(2, fx::BANDS, 0.4, 0.25, 0.55, 0.5).mono(0.03).echo("1/8", 0.25, 0.12).level(18.3)));
    v.push(one(|| new("Leads", "Screech in fifths").a(SHAPES, &[(PLACE, SAW), (STACK, 6.0), (BEND1, warp::SOFT_SYNC), (BY1, 0.3), (LEVEL, 0.7)]).many(0, 3.0, 0.22, 1.0, 0.6).f1(kind::PEAKS, 1500.0, 0.75, 0.0, &[(F::MORE, 0.45), (F::DRIVE, 0.5), (F::KEYS, 0.5)]).lfo(1, "Sine", Beat("1/4"), &[(L::MODE, 1.0)]).link(LFO1, HZ, 0.14).hands((HZ, 0.15), (a(BY1), 0.45), (HZ, 0.2))
        .fx(1, fx::CLIP, 0.7, 0.85, 0.7, 0.9).fx(2, fx::PHASER, 0.4, 0.5, 0.65, 0.4).mono(0.04).hall(1.3, 0.13).level(13.0)));
    v.push(one(|| new("Leads", "Raw screech").a("Chainsaw", &[(PLACE, 0.6), (LEVEL, 0.75)]).b("Grinder", &[(OCTAVE, 1.0), (PLACE, 0.4), (LEVEL, 0.45)]).noise(0.0, 0.2, 0.7).f1(kind::DIRTY, 2300.0, 0.8, 0.0, &[(F::DRIVE, 0.7), (F::KEYS, 0.3)]).lfo(1, "Chaos", Hz(7.0), &[]).link(LFO1, HZ, 0.13).link(LFO1, a(PLACE), 0.3).hands((HZ, 0.13), (b(PLACE), 0.5), (HZ, 0.2))
        .fx(1, fx::RECTIFY, 0.4, 0.7, 0.7, 0.5).fx(2, fx::CLIP, 0.85, 1.0, 0.7, 1.0).mono(0.02).level(10.8)));
    v.push(one(|| new("Chords and stabs", "Orchestra hit, twelve bits").a("Strings", &[(PLACE, 0.8), (STACK, 8.0), (LEVEL, 0.6)]).many(0, 8.0, 0.3, 1.0, 0.8).b("Brass", &[(OCTAVE, -1.0), (PLACE, 0.85), (LEVEL, 0.6)]).many(1, 3.0, 0.3, 1.0, 0.6).c("Struck bar", &[(OCTAVE, -2.0), (PLACE, 0.3), (LEVEL, 0.6), (CHANCE, 0.0)]).noise(0.0, 0.0, 0.55).f1(kind::LOW24, 5200.0, 0.0, 0.0, &[]).env(1, 0.002, 0.55, 0.0, 0.25).env(3, 0.0, 0.07, 0.0, 0.05).link(ENV3, P::NOISE_LEVEL as usize, 0.5).link(ENV3, TUNE, 0.012)
        .hands((HZ, -0.35), (b(LEVEL), 0.35), (HZ, 0.2)).fx(1, fx::CRUSH, 0.36, 0.22, 0.75, 0.9).fx(2, fx::ROOM, 0.55, 0.32, 0.6, 0.3).p(&[(P::APART, 0.4)]).level(10.2)));
    v.push(one(|| new("Chords and stabs", "Orchestra hit, minor").a("Bowed", &[(PLACE, 0.65), (STACK, 9.0), (LEVEL, 0.65)]).many(0, 12.0, 0.3, 1.0, 1.0).b("Brass", &[(OCTAVE, -1.0), (PLACE, 0.6), (STACK, 9.0), (LEVEL, 0.5)]).many(1, 4.0, 0.2, 1.0, 0.7).c("Gong", &[(OCTAVE, -2.0), (PLACE, 0.4), (LEVEL, 0.55)]).noise(2.0, 0.0, 0.6).f1(kind::LOW12, 3600.0, 0.0, 0.0, &[(F::KEYS, 0.3)]).env(1, 0.004, 0.8, 0.0, 0.5).env(3, 0.0, 0.16, 0.0, 0.05).link(ENV3, P::NOISE_LEVEL as usize, 0.7)
        .hands((HZ, 0.25), (c(LEVEL), 0.35), (HZ, -0.3)).hall(2.8, 0.32).level(10.2)));
    v.push(one(|| new("Chords and stabs", "Rave hit").a(SHAPES, &[(PLACE, SAW), (STACK, 9.0), (LEVEL, 0.7)]).many(0, 4.0, 0.1, 1.0, 0.4).b("Struck string", &[(OCTAVE, 1.0), (PLACE, 0.9), (STACK, 6.0), (LEVEL, 0.45)]).many(1, 3.0, 0.1, 1.0, 0.4).f1(kind::LADDER, 1600.0, 0.3, 0.2, &[(F::DRIVE, 0.4), (F::KEYS, 0.2)]).env(1, 0.0, 0.24, 0.0, 0.05).env(2, 0.0, 0.1, 0.0, 0.05).env(3, 0.0, 0.03, 0.0, 0.03).link(ENV3, TUNE, 0.06)
        .hands((HZ, 0.25), (fx_at(0, K::TWO), 0.25), (HZ, 0.25)).fx(1, fx::CRUSH, 0.42, 0.3, 0.7, 0.8).fx(2, fx::CLIP, 0.4, 0.6, 0.7, 0.6).fx(3, fx::ROOM, 0.4, 0.2, 0.6, 0.2).level(19.6)));
    v.push(one(|| new("Bass", "Reversed bass, offbeat").a(SHAPES, &[(OCTAVE, -1.0), (PLACE, SAW), (CHANCE, 0.0), (LEVEL, 0.75)]).many(0, 2.0, 0.25, 1.0, 0.3).sub(0.0, -1.0, 0.7).f1(kind::LADDER, 300.0, 0.3, 0.45, &[(F::DRIVE, 0.4)]).env(1, 0.17, 0.05, 0.0, 0.03).env(2, 0.17, 0.05, 0.0, 0.03).hands((HZ, 0.3), (ENV + E::ATTACK as usize, 0.1), (HZ, 0.25)).fx(1, fx::CLIP, 0.6, 0.6, 0.6, 0.85).narrow(2, 0.5).solo(0.0).level(6.7)));
    v.push(one(|| new("Chords and stabs", "Metal hit, tuned").a("Rust", &[(PLACE, 0.7), (LEVEL, 0.65), (CHANCE, 0.0)]).b("Plate", &[(OCTAVE, -1.0), (PLACE, 0.6), (LEVEL, 0.55), (CHANCE, 0.0)]).c("Primes", &[(OCTAVE, 1.0), (PLACE, 0.5), (LEVEL, 0.3)]).noise(5.0, 0.0, 0.7).f1(kind::HIGH12, 160.0, 0.0, 0.0, &[]).env(1, 0.0, 0.5, 0.0, 0.3).env(3, 0.0, 0.05, 0.0, 0.05).link(ENV3, P::NOISE_LEVEL as usize, 0.6).link(ENV3, a(PLACE), 0.25)
        .hands((a(PLACE), -0.5), (c(LEVEL), 0.4), (b(PLACE), 0.3)).fx(1, fx::CLIP, 0.5, 0.6, 0.65, 0.7).fx(2, fx::ROOM, 0.45, 0.28, 0.7, 0.25).level(16.3)));
}

#[rustfmt::skip]
pub fn all() -> Vec<Preset> {
    use O::*;
    let mut v = Vec::new();

    // ---- first impressions ----
    v.push(one(|| new("Movement", "Northern lights").a("Vowels", &[(PLACE, 0.2), (LEVEL, 0.62)]).many(0, 4.0, 0.35, 0.8, 0.9).b("Glass", &[(OCTAVE, 1.0), (LEVEL, 0.42), (PLACE, 0.3)]).many(1, 2.0, 0.3, 0.7, 1.0)
        .c("Strings", &[(OCTAVE, -1.0), (LEVEL, 0.5)]).many(2, 2.0, 0.4, 0.8, 0.6).f1(kind::LOW24, 1500.0, 0.2, 0.0, &[(F::KEYS, 0.4)]).env(1, 0.9, 2.0, 0.85, 2.6)
        .lfo(1, "Sine", Beat("4 bars"), &[]).lfo(2, "Drift", Hz(0.3), &[]).lfo(3, "Triangle", Beat("2 bars"), &[])
        .link(LFO1, a(PLACE), 0.35).link(LFO2, b(PLACE), 0.3).link(LFO3, f1(F::HZ), 0.14).link(M1, f1(F::HZ), 0.3).link(M2, a(BY1), 0.6).link(src::WHEEL, b(LEVEL), 0.4)
        .values(&[(a(BEND1), warp::BOTH)]).fx(1, fx::COPIES, 0.4, 0.4, 0.5, 0.5).fx(2, fx::SHIMMER, 0.55, 0.45, 0.6, 0.45).echo("1/4", 0.4, 0.2).level(6.3)));
    v.push(one(|| new("Bass", "Tectonic").a("Growl", &[(OCTAVE, -1.0), (PLACE, 0.2), (BEND1, warp::FM_B), (BY1, 0.35)]).b("Basic shapes", &[(OCTAVE, -1.0), (LEVEL, 0.0), (CHANCE, 0.0)]).sub(0.0, -1.0, 0.75)
        .f1(kind::LADDER, 420.0, 0.35, 0.25, &[(F::DRIVE, 0.45)]).f2(kind::VOWELS, 1000.0, 0.4, 0.0, &[(F::MIX, 0.55)]).p(&[(P::ROW, 1.0)]).env(2, 0.0, 0.5, 0.3, 0.2)
        .lfo(1, "Gallop", Beat("1/2"), &[(L::MODE, 1.0)]).link(LFO1, a(PLACE), 0.4).link(LFO1, f1(F::HZ), 0.22).link(LFO1, f2(F::MORE), 0.5).link(M1, f1(F::HZ), 0.35).link(M2, a(BY1), 0.5).link(src::WHEEL, a(PLACE), 0.5)
        .fx(1, fx::BANDS, 0.55, 0.35, 0.55, 0.8).fx(2, fx::TUBE, 0.25, 0.6, 0.8, 0.7).mono(0.05).level(12.0)));
    v.push(one(|| new("Leads", "Seven suns").a("Two saws", &[(PLACE, 0.0), (LEVEL, 0.72)]).many(0, 7.0, 0.42, 0.75, 0.85).b("Saw to square", &[(OCTAVE, 1.0), (LEVEL, 0.35), (PLACE, 0.4)]).many(1, 5.0, 0.38, 0.8, 1.0)
        .f1(kind::LOW24, 5200.0, 0.15, 0.15, &[(F::KEYS, 0.5)]).env(1, 0.003, 0.8, 0.85, 0.28).env(2, 0.0, 0.35, 0.2, 0.3).link(M1, f1(F::HZ), -0.4).link(M2, a(DETUNE), 0.35).link(src::WHEEL, f1(F::HZ), 0.2)
        .lfo(1, "Sine", Hz(5.4), &[(L::FADE, 0.6)]).via(LFO1, a(FINE), 0.12, src::PRESS).echo("1/8 dot", 0.35, 0.2).hall(1.9, 0.18).level(0.9)));
    v.push(one(|| new("Plucks", "Glass orchard").a("Glass", &[(PLACE, 0.15), (LEVEL, 0.6)]).many(0, 2.0, 0.2, 1.0, 0.8).b("Sine to saw", &[(LEVEL, 0.5), (PLACE, 0.4)])
        .f1(kind::LOW24, 700.0, 0.2, 0.5, &[(F::KEYS, 0.6)]).env(1, 0.0, 1.1, 0.0, 0.9).env(2, 0.0, 0.35, 0.0, 0.4).link(ENV2, a(PLACE), 0.3).link(M1, f1(F::HZ), 0.35).link(src::VEL, f1(F::BY_ENV), 0.15).link(M2, a(BY1), 0.6)
        .values(&[(a(BEND1), warp::BOTH)]).echo("1/8 dot", 0.45, 0.3).hall(2.4, 0.25).level(9.5)));

    // ---- Bass ----
    v.push(one(|| new("Bass", "Solid ground").a("Saw to square", &[(OCTAVE, -1.0), (PLACE, 0.5), (CHANCE, 0.0)]).sub(0.0, -1.0, 0.7).f1(kind::LADDER, 320.0, 0.25, 0.42, &[(F::DRIVE, 0.3)]).env(1, 0.0, 0.8, 0.75, 0.12).env(2, 0.0, 0.28, 0.12, 0.15)
        .link(M1, f1(F::HZ), 0.4).link(M2, f1(F::RES), 0.4).link(src::WHEEL, f1(F::HZ), 0.3).link(src::VEL, f1(F::BY_ENV), 0.12).mono(0.03).level(7.8)));
    v.push(one(|| new("Bass", "Reese hall").a("Two saws", &[(OCTAVE, -1.0), (PLACE, 0.35)]).many(0, 4.0, 0.5, 1.0, 0.7).b("Two saws", &[(OCTAVE, -1.0), (FINE, 9.0), (PLACE, 0.6)]).many(1, 3.0, 0.45, 1.0, 0.9).sub(0.0, -1.0, 0.8)
        .f1(kind::LADDER, 480.0, 0.15, 0.0, &[(F::DRIVE, 0.4)]).f2(kind::NOTCHES, 700.0, 0.3, 0.0, &[(F::MORE, 0.3)]).p(&[(P::ROW, 1.0)]).lfo(1, "Sine", Beat("2 bars"), &[]).link(LFO1, f2(F::HZ), 0.3)
        .link(M1, f1(F::HZ), 0.4).link(M2, f2(F::MORE), 0.6).link(src::WHEEL, f1(F::HZ), 0.35).fx(1, fx::TUBE, 0.2, 0.5, 0.7, 0.6).fx(2, fx::WIDTH, 0.6, 0.45, 0.5, 1.0).mono(0.06).level(9.0)));
    v.push(one(|| new("Bass", "Rubber tyre").a("Bent saw", &[(OCTAVE, -1.0), (CHANCE, 0.0)]).sub(1.0, -1.0, 0.45).f1(kind::DIRTY, 240.0, 0.55, 0.38, &[]).env(1, 0.0, 0.5, 0.5, 0.1).env(2, 0.0, 0.22, 0.0, 0.1).link(ENV2, a(PLACE), 0.6)
        .link(M1, f1(F::HZ), 0.35).link(M2, f1(F::RES), 0.35).link(src::VEL, a(PLACE), 0.2).mono(0.04).level(8.6)));
    v.push(one(|| new("Bass", "Metro line").a("Pulse width", &[(OCTAVE, -1.0), (PLACE, 0.3), (CHANCE, 0.0)]).b("FM 1 to 2", &[(OCTAVE, -1.0), (LEVEL, 0.5), (CHANCE, 0.0)]).f1(kind::LADDER18, 380.0, 0.45, 0.4, &[(F::DRIVE, 0.35)]).env(1, 0.0, 0.3, 0.0, 0.08).env(2, 0.0, 0.18, 0.0, 0.1)
        .link(ENV2, b(PLACE), 0.6).link(M1, f1(F::HZ), 0.35).link(M2, b(PLACE), 0.5).link(src::VEL, f1(F::HZ), 0.12).solo(0.0).level(16.4)));
    v.push(one(|| new("Bass", "Jaw").a("Talking saw", &[(OCTAVE, -1.0), (BEND1, warp::SYNC), (BY1, 0.15)]).many(0, 2.0, 0.25, 1.0, 0.4).sub(0.0, -1.0, 0.7).f1(kind::VOWELS, 900.0, 0.55, 0.0, &[(F::MIX, 0.75)]).lfo(1, "Sine", Beat("1/4"), &[(L::MODE, 1.0)])
        .link(LFO1, a(PLACE), 0.5).link(LFO1, f1(F::MORE), 0.5).values(&[(f1(F::MORE), 0.5), (a(PLACE), 0.5)]).link(M1, f1(F::HZ), 0.25).link(M2, a(BY1), 0.5).link(src::WHEEL, f1(F::MORE), 0.4)
        .fx(1, fx::CLIP, 0.35, 0.4, 0.75, 0.8).fx(2, fx::BANDS, 0.5, 0.3, 0.6, 0.7).mono(0.04).level(13.1)));
    v.push(one(|| new("Bass", "Submarine").a("Sine to square", &[(OCTAVE, -2.0), (PLACE, 0.18), (CHANCE, 0.0), (TO, 3.0)]).b("Basic shapes", &[(OCTAVE, -1.0), (LEVEL, 0.28), (PLACE, 0.25)]).f1(kind::LOW24, 500.0, 0.1, 0.0, &[]).env(1, 0.004, 1.0, 0.9, 0.14)
        .link(M1, a(PLACE), 0.5).link(M2, b(LEVEL), 0.4).link(src::WHEEL, a(PLACE), 0.3).fx(1, fx::TUBE, 0.25, 0.65, 0.5, 0.7).mono(0.07).level(5.1)));
    v.push(one(|| new("Bass", "Grindstone").a("Grinder", &[(OCTAVE, -1.0), (PLACE, 0.35)]).b("Snarl", &[(OCTAVE, -1.0), (LEVEL, 0.5), (PLACE, 0.3)]).many(1, 3.0, 0.35, 0.8, 0.9).sub(0.0, -1.0, 0.75).f1(kind::LADDER_BAND, 700.0, 0.4, 0.0, &[(F::MIX, 0.7)])
        .lfo_steps(1, &[0.9, 0.2, 0.6, 0.1, 1.0, 0.4, 0.0, 0.7], "1 bar").link(LFO1, a(PLACE), 0.4).link(LFO1, f1(F::HZ), 0.3).link(M1, f1(F::HZ), 0.3).link(M2, b(PLACE), 0.6).link(src::WHEEL, a(PLACE), 0.4)
        .fx(1, fx::FOLD, 0.2, 0.5, 0.7, 0.45).fx(2, fx::BANDS, 0.6, 0.25, 0.6, 0.8).fx(3, fx::WIDTH, 0.6, 0.5, 0.5, 1.0).mono(0.03).level(11.1)));
    v.push(one(|| new("Bass", "Wooden floor").a("Plucked", &[(OCTAVE, -1.0), (PLACE, 0.4), (CHANCE, 0.0)]).sub(0.0, -1.0, 0.5).noise(3.0, 0.12, 0.6).f1(kind::LOW24, 420.0, 0.1, 0.35, &[(F::KEYS, 0.5)]).env(1, 0.0, 0.9, 0.0, 0.12).env(2, 0.0, 0.2, 0.0, 0.1)
        .link(M1, f1(F::HZ), 0.4).link(M2, a(PLACE), 0.5).link(src::VEL, f1(F::BY_ENV), 0.2).level(4.2)));
    v.push(one(|| new("Bass", "Acid rain").a("Basic shapes", &[(OCTAVE, -1.0), (PLACE, 0.5), (CHANCE, 0.0)]).f1(kind::DIODE, 260.0, 0.78, 0.42, &[(F::DRIVE, 0.25)]).env(1, 0.0, 0.6, 0.6, 0.06).env(2, 0.0, 0.24, 0.0, 0.1).link(M1, f1(F::HZ), 0.4).link(M2, f1(F::RES), 0.2)
        .link(src::VEL, f1(F::BY_ENV), 0.2).link(src::WHEEL, f1(F::HZ), 0.4).arp(5.0, "1/16", 2.0, 0.55, &[1.0, 0.6, 0.0, 0.8, 0.6, 1.0, 0.6, 0.0], &[0.0, 0.0, 0.0, 12.0, 0.0, 0.0, 3.0, 0.0]).fx(1, fx::CLIP, 0.25, 0.3, 0.8, 0.6).mono(0.04).level(12.2)));
    v.push(one(|| new("Bass", "Dub chamber").a("Round square", &[(OCTAVE, -1.0), (PLACE, 0.25), (CHANCE, 0.0)]).sub(0.0, -1.0, 0.8).f1(kind::LOW24, 260.0, 0.15, 0.12, &[]).env(1, 0.003, 0.7, 0.6, 0.18).env(2, 0.0, 0.3, 0.0, 0.2).link(M1, f1(F::HZ), 0.4).link(M2, a(PLACE), 0.4)
        .link(src::WHEEL, f1(F::HZ), 0.3).rack(&[(C::DELAY, 1.0), (C::DELAY_KIND, 3.0), (C::DELAY_SYNC, 8.0), (C::DELAY_BACK, 0.45), (C::DELAY_MIX, 0.16)]).mono(0.05).level(6.0)));
    v.push(one(|| new("Bass", "Wire fence").a("Struck string", &[(OCTAVE, -1.0), (PLACE, 0.7)]).many(0, 2.0, 0.25, 1.0, 0.5).b("Sync saw", &[(OCTAVE, -1.0), (LEVEL, 0.3), (PLACE, 0.1)]).f1(kind::LADDER, 900.0, 0.2, 0.35, &[(F::DRIVE, 0.3)]).env(1, 0.0, 1.6, 0.2, 0.15).env(2, 0.0, 0.4, 0.0, 0.2)
        .link(ENV2, b(PLACE), 0.3).link(M1, f1(F::HZ), 0.3).link(M2, b(PLACE), 0.4).link(src::VEL, f1(F::HZ), 0.15).fx(1, fx::PHASER, 0.25, 0.5, 0.3, 0.4).level(10.5)));
    v.push(one(|| new("Bass", "Two stroke").a("Engine", &[(OCTAVE, -1.0), (PLACE, 0.3)]).b("Chainsaw", &[(OCTAVE, -1.0), (LEVEL, 0.45)]).sub(3.0, -1.0, 0.35).f1(kind::DIRTY, 600.0, 0.45, 0.0, &[(F::DRIVE, 0.4)]).lfo(1, "Fall", Beat("1/8"), &[(L::MODE, 1.0)])
        .link(LFO1, f1(F::HZ), 0.25).link(LFO1, a(PLACE), 0.4).link(M1, f1(F::HZ), 0.35).link(M2, b(PLACE), 0.6).link(src::WHEEL, b(PLACE), 0.5).mono(0.03).fx(1, fx::TUBE, 0.35, 0.7, 0.65, 0.7).level(8.8)));

    // ---- Leads ----
    v.push(one(|| new("Leads", "Clean cut").a("Sync saw", &[(PLACE, 0.25), (CHANCE, 0.0)]).b("Basic shapes", &[(PLACE, 0.5), (LEVEL, 0.45)]).f1(kind::LOW24, 4500.0, 0.1, 0.0, &[]).env(3, 0.0, 0.5, 0.15, 0.2).link(ENV3, a(PLACE), 0.45).lfo(1, "Sine", Hz(5.6), &[(L::FADE, 0.5)]).via(LFO1, a(FINE), 0.1, src::WHEEL)
        .via(LFO1, b(FINE), 0.1, src::WHEEL).link(M1, f1(F::HZ), -0.4).link(M2, a(PLACE), 0.4).link(src::PRESS, a(PLACE), 0.3).mono(0.05).echo("1/8", 0.35, 0.2).hall(1.6, 0.15).level(13.5)));
    v.push(one(|| new("Leads", "Whistler").a("Flute", &[(OCTAVE, 1.0), (PLACE, 0.1)]).noise(6.0, 0.25, 0.65).f1(kind::LOW24, 3000.0, 0.1, 0.1, &[(F::KEYS, 0.6)]).env(1, 0.05, 0.5, 0.85, 0.2).lfo(1, "Sine", Hz(5.2), &[(L::FADE, 0.4)]).link(LFO1, a(FINE), 0.06).via(LFO1, a(FINE), 0.12, src::WHEEL)
        .link(M1, f1(F::HZ), 0.3).link(M2, a(PLACE), 0.7).link(src::PRESS, a(PLACE), 0.4).mono(0.09).hall(2.6, 0.3).level(8.7)));
    v.push(one(|| new("Leads", "Wide awake").a("Three saws", &[(PLACE, 0.2)]).many(0, 7.0, 0.5, 0.85, 1.0).b("Two saws", &[(OCTAVE, -1.0), (LEVEL, 0.4)]).many(1, 3.0, 0.35, 0.8, 0.6).c("Saw and octave", &[(OCTAVE, 1.0), (LEVEL, 0.3)]).many(2, 5.0, 0.5, 0.9, 1.0)
        .f1(kind::LOW24, 7500.0, 0.1, 0.0, &[]).env(1, 0.004, 0.5, 0.9, 0.35).lfo(1, "Pump", Beat("1/4"), &[]).via(LFO1, P::LEVEL as usize, 0.35, M2).link(M1, f1(F::HZ), -0.5).link(src::WHEEL, a(DETUNE), 0.3).fx(1, fx::BANDS, 0.3, 0.4, 0.55, 0.6).echo("1/8 dot", 0.3, 0.16).hall(2.3, 0.22).level(4.0)));
    v.push(one(|| new("Leads", "Copper wire").a("Bent square", &[(PLACE, 0.3)]).b("Ringing saw", &[(PLACE, 0.2), (LEVEL, 0.5)]).f1(kind::LADDER, 2200.0, 0.3, 0.2, &[(F::DRIVE, 0.4)]).env(2, 0.0, 0.4, 0.25, 0.2).link(ENV2, b(PLACE), 0.4).lfo(1, "Sine", Hz(5.0), &[(L::FADE, 0.5)]).via(LFO1, a(PLACE), 0.3, src::WHEEL)
        .link(M1, f1(F::HZ), 0.3).link(M2, b(PLACE), 0.5).link(src::PRESS, f1(F::HZ), 0.2).mono(0.06).fx(1, fx::TUBE, 0.3, 0.55, 0.7, 0.6).echo("1/8", 0.3, 0.18).level(10.5)));
    v.push(one(|| new("Leads", "Laser fence").a("Laser", &[(PLACE, 0.1)]).many(0, 3.0, 0.3, 0.8, 0.8).b("Sync voice", &[(LEVEL, 0.45), (PLACE, 0.3)]).f1(kind::PEAKS, 900.0, 0.35, 0.3, &[(F::MIX, 0.6), (F::MORE, 0.5)]).env(2, 0.0, 0.3, 0.1, 0.2).link(ENV2, a(PLACE), 0.6).link(M1, f1(F::HZ), 0.3).link(M2, b(PLACE), 0.6)
        .link(src::WHEEL, a(PLACE), 0.5).echo("1/16", 0.4, 0.2).hall(1.4, 0.15).level(7.5)));
    v.push(one(|| new("Leads", "Paper kite").a("Clarinet", &[(PLACE, 0.4)]).b("Triangle to pulse", &[(OCTAVE, 1.0), (LEVEL, 0.25), (PLACE, 0.3)]).f1(kind::LOW24, 2600.0, 0.1, 0.12, &[(F::KEYS, 0.5)]).env(1, 0.02, 0.4, 0.8, 0.2).env(2, 0.0, 0.3, 0.2, 0.2).lfo(1, "Sine", Hz(5.5), &[(L::FADE, 0.45)]).link(LFO1, a(FINE), 0.05)
        .via(LFO1, a(FINE), 0.12, src::WHEEL).link(M1, f1(F::HZ), 0.35).link(M2, a(PLACE), 0.5).link(src::PRESS, a(PLACE), 0.3).mono(0.05).chorus(0.35).hall(2.0, 0.22).level(8.8)));
    v.push(one(|| new("Leads", "Screaming plate").a("Saw to square", &[(BEND1, warp::FM_B), (BY1, 0.2)]).b("Basic shapes", &[(OCTAVE, 1.0), (LEVEL, 0.0), (SEMI, 7.0), (CHANCE, 0.0)]).f1(kind::DIRTY, 1300.0, 0.7, 0.25, &[(F::DRIVE, 0.5)]).env(2, 0.0, 0.5, 0.3, 0.2).link(M1, f1(F::HZ), 0.3).link(M2, a(BY1), 0.6)
        .link(src::WHEEL, a(BY1), 0.5).link(src::PRESS, f1(F::HZ), 0.2).fx(1, fx::CLIP, 0.5, 0.2, 0.7, 0.8).mono(0.07).echo("1/8 dot", 0.4, 0.22).hall(1.8, 0.15).level(4.7)));
    v.push(one(|| new("Leads", "Slow comet").a("Phaser saw", &[(PLACE, 0.3)]).many(0, 4.0, 0.3, 0.8, 0.9).b("Sine to saw", &[(OCTAVE, -1.0), (PLACE, 0.5), (LEVEL, 0.45)]).f1(kind::LOW24, 2800.0, 0.2, 0.0, &[]).env(1, 0.03, 0.6, 0.9, 0.5).lfo(1, "Triangle", Hz(0.18), &[]).link(LFO1, a(PLACE), 0.5).link(M1, f1(F::HZ), 0.3).link(M2, a(DETUNE), 0.4)
        .link(src::WHEEL, f1(F::RES), 0.4).mono(0.16).echo("1/4", 0.45, 0.25).hall(3.0, 0.25).level(14.4)));
    v.push(one(|| new("Leads", "Little robot").a("Robot", &[(PLACE, 0.3)]).f1(kind::VOWELS, 1100.0, 0.5, 0.0, &[(F::MIX, 0.7)]).lfo(1, "Chance", Beat("1/8"), &[(L::SMOOTH, 0.12)]).link(LFO1, f1(F::MORE), 0.5).link(LFO1, a(PLACE), 0.3).values(&[(f1(F::MORE), 0.5)]).link(M1, f1(F::HZ), 0.3).link(M2, a(PLACE), 0.5).link(src::WHEEL, f1(F::RES), 0.3)
        .mono(0.03).fx(1, fx::CRUSH, 0.45, 0.15, 0.8, 0.4).echo("1/8", 0.25, 0.15).level(17.8)));

    // ---- Plucks ----
    v.push(one(|| new("Plucks", "Morning garden").a("Sine to saw", &[(PLACE, 0.35)]).many(0, 3.0, 0.25, 0.8, 0.8).b("Tines", &[(OCTAVE, 1.0), (LEVEL, 0.35)]).f1(kind::LOW24, 500.0, 0.25, 0.55, &[(F::KEYS, 0.5)]).env(1, 0.0, 0.9, 0.0, 0.7).env(2, 0.0, 0.25, 0.0, 0.3).link(M1, f1(F::HZ), 0.35).link(M2, a(DETUNE), 0.4).link(src::VEL, f1(F::BY_ENV), 0.15)
        .echo("1/8 dot", 0.4, 0.25).hall(2.0, 0.22).level(7.4)));
    v.push(one(|| new("Plucks", "Koto stream").a("Plucked", &[(PLACE, 0.8), (CHANCE, 0.0)]).b("Struck bar", &[(OCTAVE, 1.0), (LEVEL, 0.25)]).noise(3.0, 0.1, 0.7).f1(kind::LOW24, 1100.0, 0.1, 0.4, &[(F::KEYS, 0.7)]).env(1, 0.0, 1.6, 0.0, 0.6).env(2, 0.0, 0.18, 0.0, 0.2).env(3, 0.0, 0.06, 0.0, 0.1).link(ENV3, a(FINE), 0.25)
        .link(M1, f1(F::HZ), 0.3).link(M2, a(PLACE), -0.5).link(src::VEL, f1(F::HZ), 0.2).hall(1.8, 0.2).level(7.2)));
    v.push(one(|| new("Plucks", "Rubber bands").a("FM 1 to 2", &[(PLACE, 0.1), (CHANCE, 0.0)]).b("Bent pulse", &[(LEVEL, 0.4), (PLACE, 0.4)]).open().env(1, 0.0, 0.45, 0.0, 0.2).env(3, 0.0, 0.12, 0.0, 0.1).link(ENV3, a(PLACE), 0.7).link(ENV3, b(PLACE), 0.4).link(M1, a(PLACE), 0.4).link(M2, b(LEVEL), 0.4).link(src::VEL, a(PLACE), 0.2)
        .echo("1/16", 0.3, 0.18).hall(1.2, 0.15).level(10.2)));
    v.push(one(|| new("Plucks", "Festival gate").a("Three saws", &[(PLACE, 0.25)]).many(0, 5.0, 0.45, 0.8, 1.0).b("Saw and octave", &[(OCTAVE, 1.0), (LEVEL, 0.35)]).many(1, 3.0, 0.4, 0.8, 1.0).f1(kind::LOW24, 1200.0, 0.2, 0.55, &[]).env(1, 0.0, 0.35, 0.15, 0.25).env(2, 0.0, 0.22, 0.0, 0.2).link(M1, f1(F::HZ), 0.3).link(M2, a(DETUNE), 0.3)
        .link(src::WHEEL, f1(F::HZ), 0.25).fx(1, fx::BANDS, 0.3, 0.3, 0.6, 0.6).echo("1/8 dot", 0.35, 0.22).hall(2.2, 0.25).level(12.4)));
    v.push(one(|| new("Plucks", "Dew drops").a("Bowl", &[(OCTAVE, 1.0), (PLACE, 0.5)]).b("Sine to saw", &[(PLACE, 0.1), (LEVEL, 0.4)]).open().env(1, 0.0, 0.7, 0.0, 0.8).env(3, 0.0, 0.05, 0.0, 0.1).link(ENV3, b(PLACE), 0.7).link(src::CHANCE, P::APART as usize, 0.3).link(M1, b(PLACE), 0.4).link(M2, a(PLACE), 0.5).link(src::VEL, b(PLACE), 0.2)
        .fx(1, fx::ECHO, beat("1/8 dot"), 0.5, 0.7, 0.35).fx(2, fx::SHIMMER, 0.35, 0.3, 0.6, 0.35).level(10.8)));
    v.push(one(|| new("Plucks", "Tight wires").a("Struck string", &[(PLACE, 0.8)]).many(0, 3.0, 0.2, 1.0, 0.7).f1(kind::COMB_DARK, 262.0, 0.85, 0.0, &[(F::KEYS, 1.0), (F::MORE, 0.25), (F::MIX, 0.6)]).env(1, 0.0, 1.2, 0.0, 0.5).link(M1, f1(F::MORE), -0.3).link(M2, f1(F::MIX), 0.4).link(src::VEL, a(PLACE), 0.2).hall(1.5, 0.18).level(3.9)));
    v.push(one(|| new("Plucks", "Clockmaker").a("Click and tone", &[(PLACE, 0.6), (CHANCE, 0.0)]).b("Primes", &[(OCTAVE, 1.0), (LEVEL, 0.3), (PLACE, 0.2)]).f1(kind::LOW24, 3500.0, 0.2, 0.2, &[]).env(1, 0.0, 0.25, 0.0, 0.2).env(2, 0.0, 0.1, 0.0, 0.1).link(src::OTHER, a(PLACE), 0.2).link(M1, f1(F::HZ), -0.4).link(M2, a(PLACE), 0.3).link(src::VEL, a(PLACE), 0.15)
        .echo("1/16", 0.35, 0.22).hall(1.3, 0.2).level(15.0)));
    v.push(one(|| new("Plucks", "Marimba moon").a("Struck bar", &[(PLACE, 0.5), (CHANCE, 0.0)]).b("Basic shapes", &[(LEVEL, 0.5), (CHANCE, 0.0)]).noise(3.0, 0.14, 0.4).f1(kind::LOW24, 1400.0, 0.0, 0.3, &[(F::KEYS, 0.8)]).env(1, 0.0, 0.6, 0.0, 0.35).env(2, 0.0, 0.09, 0.0, 0.1).link(M1, f1(F::HZ), 0.35).link(M2, a(PLACE), -0.4).link(src::VEL, f1(F::HZ), 0.2).hall(2.4, 0.22).level(7.6)));
    v.push(one(|| new("Plucks", "Neon rain").a("Low-pass saw", &[(PLACE, 0.75)]).many(0, 4.0, 0.35, 0.8, 1.0).b("Low-pass square", &[(OCTAVE, 1.0), (PLACE, 0.6), (LEVEL, 0.4)]).open().env(1, 0.0, 0.7, 0.0, 0.5).env(3, 0.0, 0.3, 0.0, 0.3).link(ENV3, a(PLACE), 0.35).values(&[(a(PLACE), 0.3), (b(PLACE), 0.2)]).link(ENV3, b(PLACE), 0.4)
        .link(M1, a(PLACE), 0.3).link(M2, a(DETUNE), 0.4).link(src::VEL, a(PLACE), 0.12).echo("1/8", 0.5, 0.3).hall(2.8, 0.25).level(10.2)));

    // ---- Keys ----
    v.push(one(|| new("Keys", "Velvet tines").a("Tines", &[(PLACE, 0.55), (CHANCE, 0.0)]).b("FM 1 to 1", &[(PLACE, 0.1), (LEVEL, 0.5), (CHANCE, 0.0)]).f1(kind::LOW24, 2600.0, 0.0, 0.1, &[(F::KEYS, 0.5)]).env(1, 0.0, 3.2, 0.0, 0.4).env(2, 0.0, 0.6, 0.0, 0.3).link(src::VEL, b(PLACE), 0.3).link(src::VEL, a(LEVEL), 0.2)
        .lfo(1, "Sine", Hz(4.6), &[]).via(LFO1, a(PAN), 0.4, M2).via(LFO1, b(PAN), 0.4, M2).link(M1, f1(F::HZ), 0.3).link(src::WHEEL, b(PLACE), 0.3).chorus(0.4).hall(1.6, 0.16).level(2.9)));
    v.push(one(|| new("Keys", "Chapel organ").a("Church organ", &[(PLACE, 0.4)]).b("Drawbars", &[(OCTAVE, -1.0), (PLACE, 0.2), (LEVEL, 0.45)]).noise(6.0, 0.08, 0.6).open().env(1, 0.02, 0.1, 1.0, 0.12).lfo(1, "Sine", Hz(5.8), &[]).via(LFO1, a(LEVEL), 0.15, src::WHEEL).link(M1, a(PLACE), 0.5).link(M2, b(PLACE), 0.5).p(&[(P::TOUCH, 0.1)]).hall(4.2, 0.35).level(0.9)));
    v.push(one(|| new("Keys", "Dusty drawbars").a("Drawbars", &[(PLACE, 0.45), (CHANCE, 0.0)]).noise(3.0, 0.1, 0.6).open().env(1, 0.002, 0.1, 1.0, 0.05).env(3, 0.0, 0.15, 0.0, 0.1).link(ENV3, a(PLACE), 0.15).link(M1, a(PLACE), 0.4).link(src::WHEEL, a(PLACE), 0.3).p(&[(P::TOUCH, 0.1)]).fx(1, fx::TUBE, 0.28, 0.55, 0.55, 0.8).fx(2, fx::COPIES, 0.72, 0.25, 0.3, 0.7)
        .link(M2, fx_at(1, K::MIX), 0.3).hall(1.2, 0.12).level(-0.4)));
    v.push(one(|| new("Keys", "Frozen upright").a("Struck string", &[(PLACE, 0.75), (CHANCE, 0.2)]).many(0, 3.0, 0.1, 1.0, 0.5).b("Glass", &[(OCTAVE, 1.0), (LEVEL, 0.22)]).noise(3.0, 0.08, 0.5).f1(kind::LOW24, 1500.0, 0.0, 0.25, &[(F::KEYS, 0.6)]).env(1, 0.0, 4.0, 0.0, 0.3).env(2, 0.0, 1.0, 0.0, 0.3).link(src::VEL, f1(F::HZ), 0.25).link(M1, f1(F::HZ), 0.3).link(M2, b(LEVEL), 0.4)
        .link(src::WHEEL, b(PLACE), 0.4).hall(2.8, 0.25).level(1.9)));
    v.push(one(|| new("Keys", "House stab").a("Saw and octave", &[(PLACE, 0.6), (STACK, 9.0)]).many(0, 4.0, 0.15, 1.0, 0.6).b("Pulse width", &[(PLACE, 0.2), (LEVEL, 0.4)]).f1(kind::LADDER, 900.0, 0.3, 0.45, &[(F::DRIVE, 0.2)]).env(1, 0.0, 0.4, 0.0, 0.15).env(2, 0.0, 0.25, 0.0, 0.15).link(M1, f1(F::HZ), 0.35).link(M2, f1(F::RES), 0.35).link(src::VEL, f1(F::BY_ENV), 0.15)
        .echo("1/8 dot", 0.35, 0.18).hall(1.5, 0.18).level(18.0)));
    v.push(one(|| new("Keys", "Paper piano").a("FM 1 to 3", &[(PLACE, 0.12), (CHANCE, 0.0)]).b("Triangle to pulse", &[(LEVEL, 0.4)]).f1(kind::LOW24, 3200.0, 0.0, 0.0, &[(F::KEYS, 0.3)]).env(1, 0.0, 1.8, 0.0, 0.3).env(3, 0.0, 0.15, 0.0, 0.1).link(ENV3, a(PLACE), 0.4).link(src::VEL, a(PLACE), 0.2).link(M1, f1(F::HZ), -0.4).link(M2, b(PLACE), 0.5).link(src::WHEEL, a(PLACE), 0.3)
        .fx(1, fx::CRUSH, 0.35, 0.05, 0.6, 0.5).hall(1.0, 0.12).level(5.2)));
    v.push(one(|| new("Keys", "Clavi cat").a("Bent pulse", &[(PLACE, 0.55), (CHANCE, 0.0)]).b("Plucked", &[(PLACE, 0.9), (LEVEL, 0.5)]).f1(kind::BAND12, 1400.0, 0.3, 0.3, &[(F::MIX, 0.8)]).env(1, 0.0, 1.0, 0.0, 0.05).env(2, 0.0, 0.2, 0.0, 0.1).link(src::VEL, f1(F::BY_ENV), 0.3).link(M1, f1(F::HZ), 0.3).link(M2, f1(F::RES), 0.4).link(src::WHEEL, f1(F::HZ), 0.3)
        .fx(1, fx::TUBE, 0.25, 0.55, 0.75, 0.6).level(15.9)));
    v.push(one(|| new("Keys", "Polished brass").a("Brass", &[(PLACE, 0.25)]).many(0, 3.0, 0.22, 0.8, 0.7).b("Brass", &[(OCTAVE, -1.0), (PLACE, 0.2), (LEVEL, 0.5)]).f1(kind::LADDER, 2500.0, 0.1, 0.1, &[]).env(1, 0.02, 0.4, 0.85, 0.2).env(2, 0.05, 0.4, 0.5, 0.2).link(ENV2, a(PLACE), 0.45).link(ENV2, b(PLACE), 0.4).link(src::VEL, a(PLACE), 0.2).link(M1, a(PLACE), 0.3)
        .link(M2, a(DETUNE), 0.3).link(src::PRESS, a(PLACE), 0.3).chorus(0.25).hall(1.8, 0.18).level(6.0)));

    // ---- Pads ----
    v.push(one(|| new("Pads", "Wool blanket").a("Low-pass saw", &[(PLACE, 0.45)]).many(0, 6.0, 0.4, 0.8, 1.0).b("Triangle to pulse", &[(OCTAVE, -1.0), (LEVEL, 0.5), (PLACE, 0.3)]).many(1, 3.0, 0.3, 0.8, 0.8).f1(kind::LOW24, 1400.0, 0.1, 0.12, &[]).env(1, 0.6, 2.0, 0.85, 1.6).env(2, 1.2, 3.0, 0.5, 1.5).lfo(1, "Sine", Hz(0.13), &[]).link(LFO1, a(PLACE), 0.1)
        .link(M1, f1(F::HZ), 0.35).link(M2, a(DETUNE), 0.3).link(src::WHEEL, f1(F::HZ), 0.3).chorus(0.4).hall(3.2, 0.3).level(3.8)));
    v.push(one(|| new("Pads", "Cathedral of glass").a("Choir", &[(PLACE, 0.3)]).many(0, 4.0, 0.35, 0.9, 1.0).b("Chimes", &[(OCTAVE, 1.0), (LEVEL, 0.3), (PLACE, 0.4)]).many(1, 2.0, 0.3, 0.8, 1.0).f1(kind::LOW24, 3600.0, 0.0, 0.0, &[]).env(1, 1.1, 2.0, 0.9, 3.0).lfo(1, "Drift", Hz(0.25), &[]).lfo(2, "Triangle", Hz(0.09), &[]).link(LFO1, b(LEVEL), 0.3).link(LFO2, a(PLACE), 0.4)
        .link(M1, f1(F::HZ), -0.4).link(M2, b(LEVEL), 0.3).link(src::WHEEL, b(PLACE), 0.5).fx(1, fx::SHIMMER, 0.7, 0.5, 0.65, 0.55).level(13.7)));
    v.push(one(|| new("Pads", "Slow tide").a("Phaser saw", &[(PLACE, 0.5)]).many(0, 6.0, 0.45, 0.8, 1.0).b("Notch saw", &[(OCTAVE, -1.0), (LEVEL, 0.5), (PLACE, 0.5)]).many(1, 4.0, 0.35, 0.8, 0.8).f1(kind::LOW24, 2000.0, 0.15, 0.0, &[]).env(1, 1.2, 1.0, 0.95, 2.4).lfo(1, "Sine", Beat("4 bars"), &[]).lfo(2, "Triangle", Hz(0.07), &[]).link(LFO1, a(PLACE), 0.45).link(LFO2, b(PLACE), 0.5)
        .link(LFO1, f1(F::HZ), 0.12).link(M1, f1(F::HZ), 0.3).link(M2, f1(F::RES), 0.4).link(src::WHEEL, f1(F::HZ), 0.3).hall(4.0, 0.32).level(11.2)));
    v.push(one(|| new("Pads", "Breath of stone").a("Overtone singer", &[(OCTAVE, -1.0), (PLACE, 0.4)]).many(0, 3.0, 0.25, 0.9, 0.8).b("Throat", &[(OCTAVE, -1.0), (PLACE, 0.4), (LEVEL, 0.45)]).noise(6.0, 0.3, 0.5).f1(kind::LOW24, 1800.0, 0.0, 0.0, &[]).env(1, 1.4, 1.0, 0.9, 2.5).lfo(1, "Drift", Hz(0.35), &[]).link(LFO1, a(PLACE), 0.4).lfo(2, "Sine", Hz(0.11), &[]).link(LFO2, b(PLACE), 0.4)
        .link(M1, f1(F::HZ), 0.3).link(M2, a(PLACE), 0.4).link(src::WHEEL, P::NOISE_LEVEL as usize, 0.4).hall(5.5, 0.4).level(7.5)));
    v.push(one(|| new("Pads", "Analogue dusk").a("Two saws", &[(PLACE, 0.4)]).many(0, 5.0, 0.35, 0.8, 0.9).b("Pulse width", &[(PLACE, 0.4), (LEVEL, 0.5)]).many(1, 3.0, 0.3, 0.8, 0.9).f1(kind::LADDER, 900.0, 0.2, 0.2, &[(F::DRIVE, 0.15)]).env(1, 0.35, 1.5, 0.8, 1.2).env(2, 0.7, 2.0, 0.3, 1.2).lfo(1, "Sine", Hz(0.4), &[]).link(LFO1, b(PLACE), 0.25)
        .link(M1, f1(F::HZ), 0.35).link(M2, b(PLACE), 0.3).link(src::WHEEL, f1(F::HZ), 0.3).p(&[(P::DRIFT, 0.3)]).chorus(0.5).hall(2.6, 0.22).level(7.2)));
    v.push(one(|| new("Pads", "Polar night").a("Noise in a loop", &[(PLACE, 0.3), (OCTAVE, -1.0)]).many(0, 8.0, 0.5, 1.0, 1.0).b("Bowl", &[(LEVEL, 0.45), (PLACE, 0.5)]).many(1, 4.0, 0.3, 0.9, 1.0).f1(kind::LOW24, 900.0, 0.2, 0.0, &[]).env(1, 1.8, 1.0, 1.0, 3.5).lfo(1, "Drift", Hz(0.2), &[]).link(LFO1, f1(F::HZ), 0.2).lfo(2, "Sine", Hz(0.05), &[]).link(LFO2, a(PLACE), 0.4)
        .link(M1, f1(F::HZ), 0.35).link(M2, b(PLACE), 0.5).link(src::WHEEL, f1(F::RES), 0.4).fx(1, fx::ROOM, 0.9, 0.85, 0.5, 0.6).level(14.4)));
    v.push(one(|| new("Pads", "Strings of light").a("Strings", &[(PLACE, 0.4)]).many(0, 6.0, 0.38, 0.85, 1.0).b("Bowed", &[(OCTAVE, 1.0), (LEVEL, 0.35), (PLACE, 0.3)]).many(1, 4.0, 0.4, 0.85, 1.0).f1(kind::LOW24, 4200.0, 0.0, 0.0, &[]).env(1, 0.3, 1.0, 0.9, 0.9).lfo(1, "Sine", Hz(5.1), &[(L::FADE, 1.0)]).link(LFO1, a(FINE), 0.04).link(LFO1, b(FINE), 0.05).link(M1, f1(F::HZ), -0.4).link(M2, a(DETUNE), 0.3)
        .link(src::WHEEL, b(LEVEL), 0.4).link(src::PRESS, f1(F::HZ), 0.2).hall(2.8, 0.28).level(0.8)));
    v.push(one(|| new("Pads", "Tape memory").a("Harmonica", &[(PLACE, 0.4)]).many(0, 4.0, 0.3, 0.9, 0.9).b("Flute", &[(OCTAVE, 1.0), (LEVEL, 0.35)]).noise(3.0, 0.16, 0.6).f1(kind::LOW24, 1900.0, 0.1, 0.0, &[]).env(1, 0.25, 1.0, 0.85, 0.9).lfo(1, "Drift", Hz(1.1), &[]).link(LFO1, a(FINE), 0.1).link(LFO1, b(FINE), 0.1).link(M1, f1(F::HZ), 0.3).link(M2, P::NOISE_LEVEL as usize, 0.4)
        .link(src::WHEEL, a(FINE), -0.3).fx(1, fx::TUBE, 0.2, 0.55, 0.45, 0.7).fx(2, fx::CRUSH, 0.4, 0.1, 0.5, 0.25).hall(2.4, 0.25).level(3.9)));
    v.push(one(|| new("Pads", "Warm machine room").a("Low-pass square", &[(PLACE, 0.4), (OCTAVE, -1.0)]).many(0, 3.0, 0.35, 0.8, 0.8).b("Comb saw", &[(PLACE, 0.4), (LEVEL, 0.4)]).many(1, 2.0, 0.3, 0.8, 1.0).noise(7.0, 0.12, 0.4).f1(kind::LADDER, 1100.0, 0.25, 0.0, &[]).env(1, 0.8, 1.0, 0.9, 1.8).lfo(1, "Triangle", Hz(0.12), &[]).link(LFO1, b(PLACE), 0.5).lfo(2, "Sine", Hz(0.07), &[]).link(LFO2, f1(F::HZ), 0.12)
        .link(M1, f1(F::HZ), 0.35).link(M2, b(LEVEL), 0.4).link(src::WHEEL, f1(F::RES), 0.35).hall(3.0, 0.28).level(6.3)));
    v.push(one(|| new("Pads", "Paradise birds").a("Crystal", &[(PLACE, 0.4)]).many(0, 2.0, 0.3, 0.9, 1.0).b("Octaves", &[(PLACE, 0.4), (LEVEL, 0.45)]).many(1, 2.0, 0.25, 0.9, 0.9).f1(kind::PHASER8, 900.0, 0.6, 0.0, &[(F::MORE, 0.4), (F::MIX, 0.6)]).env(1, 0.7, 1.0, 0.9, 2.2).lfo(1, "Sine", Hz(0.15), &[]).link(LFO1, f1(F::HZ), 0.3).lfo(2, "Chance", Beat("1/4"), &[(L::SMOOTH, 0.3)]).link(LFO2, b(PLACE), 0.35)
        .link(M1, a(PLACE), 0.4).link(M2, b(LEVEL), 0.4).link(src::WHEEL, f1(F::RES), 0.3).echo("1/4 T", 0.45, 0.25).hall(3.8, 0.32).level(9.1)));

    // ---- Movement ----
    v.push(one(|| new("Movement", "Breathing city").a("Three saws", &[(PLACE, 0.3)]).many(0, 7.0, 0.45, 0.85, 1.0).b("Vowels", &[(LEVEL, 0.5), (OCTAVE, -1.0)]).many(1, 3.0, 0.3, 0.9, 0.8).f1(kind::LOW24, 1600.0, 0.25, 0.0, &[]).env(1, 0.05, 1.0, 1.0, 0.8).lfo(1, "Pump", Beat("1/4"), &[]).link(LFO1, P::LEVEL as usize, 0.22).link(LFO1, f1(F::HZ), 0.15).lfo(2, "Triangle", Beat("2 bars"), &[]).link(LFO2, b(PLACE), 0.5)
        .link(M1, f1(F::HZ), 0.3).link(M2, b(LEVEL), 0.3).link(src::WHEEL, f1(F::RES), 0.4).hall(2.6, 0.25).level(-6.2)));
    v.push(one(|| new("Movement", "Typewriter dreams").a("Random tones", &[(PLACE, 0.5)]).many(0, 3.0, 0.3, 0.9, 1.0).b("Basic shapes", &[(OCTAVE, -1.0), (LEVEL, 0.4)]).f1(kind::LOW24, 2400.0, 0.3, 0.0, &[]).env(1, 0.01, 1.0, 1.0, 0.6).lfo_steps(1, &[1.0, 0.0, 0.6, 1.0, 0.0, 0.8, 0.0, 0.5, 1.0, 0.0, 0.7, 0.0, 1.0, 0.9, 0.0, 0.4], "1 bar").link(LFO1, a(LEVEL), 0.45).lfo(2, "Chance", Beat("1/16"), &[]).link(LFO2, a(PLACE), 0.5)
        .values(&[(a(LEVEL), 0.4)]).link(M1, f1(F::HZ), 0.3).link(M2, f1(F::RES), 0.4).link(src::WHEEL, a(PLACE), 0.4).echo("1/8 dot", 0.45, 0.28).hall(2.2, 0.2).level(3.1)));
    v.push(one(|| new("Movement", "Under the ice").a("Walking peak", &[(OCTAVE, -1.0)]).many(0, 4.0, 0.3, 0.9, 1.0).b("Two peaks cross", &[(LEVEL, 0.45)]).many(1, 3.0, 0.25, 0.9, 1.0).f1(kind::LOW24, 3000.0, 0.1, 0.0, &[]).env(1, 0.5, 1.0, 1.0, 1.8).lfo(1, "Chaos", Hz(0.8), &[]).link(LFO1, a(PLACE), 0.4).lfo(2, "Sine", Beat("4 bars"), &[]).link(LFO2, b(PLACE), 0.5).values(&[(a(PLACE), 0.4), (b(PLACE), 0.5)])
        .link(M1, f1(F::HZ), -0.4).link(M2, a(PLACE), 0.4).link(src::WHEEL, b(LEVEL), 0.4).fx(1, fx::PHASER, 0.15, 0.7, 0.5, 0.5).hall(4.5, 0.35).level(4.5)));
    v.push(one(|| new("Movement", "Wobble board").a("Yawn", &[(OCTAVE, -1.0)]).b("Snarl", &[(OCTAVE, -1.0), (LEVEL, 0.45), (PLACE, 0.4)]).many(1, 3.0, 0.3, 0.9, 0.9).sub(0.0, -1.0, 0.7).f1(kind::LADDER, 300.0, 0.4, 0.0, &[(F::DRIVE, 0.4)]).lfo(1, "Sine", Beat("1/8 T"), &[(L::MODE, 1.0), (L::PHASE, 0.75)]).link(LFO1, f1(F::HZ), 0.3).link(LFO1, a(PLACE), 0.5).values(&[(a(PLACE), 0.5), (f1(F::HZ), 700.0)])
        .link(M1, f1(F::HZ), 0.3).link(M2, b(PLACE), 0.5).link(src::WHEEL, a(PLACE), 0.4).fx(1, fx::BANDS, 0.5, 0.3, 0.6, 0.7).mono(0.03).level(16.9)));
    v.push(one(|| new("Movement", "Stained glass").a("Every nth", &[(PLACE, 0.3)]).many(0, 5.0, 0.35, 0.9, 1.0).b("Fifths", &[(LEVEL, 0.45), (PLACE, 0.3)]).f1(kind::LOW24, 2600.0, 0.15, 0.0, &[]).env(1, 0.2, 1.0, 1.0, 1.3).lfo_steps(1, &[0.1, 0.4, 0.75, 0.55, 0.9, 0.3, 0.65, 0.2], "2 bars").link(LFO1, a(PLACE), 0.4).lfo(2, "Triangle", Beat("1 bar"), &[]).link(LFO2, b(PLACE), 0.5).link(LFO2, f1(F::HZ), 0.12)
        .link(M1, f1(F::HZ), 0.3).link(M2, b(LEVEL), 0.4).link(src::WHEEL, f1(F::RES), 0.4).echo("1/4", 0.4, 0.22).hall(3.0, 0.28).level(5.0)));
    v.push(one(|| new("Movement", "Helicopter tea").a("Fifths", &[(OCTAVE, -1.0), (PLACE, 0.5)]).many(0, 4.0, 0.3, 0.9, 0.9).b("Band of a saw", &[(PLACE, 0.6), (LEVEL, 0.4)]).f1(kind::LOW24, 1300.0, 0.2, 0.0, &[]).env(1, 0.05, 1.0, 1.0, 0.7).link(M1, f1(F::HZ), 0.35).fx(1, fx::CHOP, beat("1/8"), 0.9, 0.25, 1.0).fx(2, fx::ECHO, beat("1/8 dot"), 0.5, 0.6, 0.35).link(M2, fx_at(0, K::ONE), -0.3).link(src::WHEEL, f1(F::HZ), 0.3).hall(2.5, 0.25).level(6.3)));

    // ---- Sequences ----
    v.push(one(|| new("Sequences", "Night drive").a("Saw to square", &[(PLACE, 0.3), (CHANCE, 0.0)]).many(0, 2.0, 0.25, 1.0, 0.7).b("Basic shapes", &[(OCTAVE, -1.0), (PLACE, 0.75), (LEVEL, 0.45)]).f1(kind::LADDER, 600.0, 0.35, 0.42, &[(F::DRIVE, 0.2)]).env(1, 0.0, 0.3, 0.2, 0.12).env(2, 0.0, 0.16, 0.0, 0.1).arp(0.0, "1/16", 2.0, 0.5, &[1.0, 0.6, 0.8, 0.6, 0.9, 0.6, 0.8, 0.7], &[0.0])
        .lfo(1, "Triangle", Beat("4 bars"), &[]).link(LFO1, f1(F::HZ), 0.18).link(M1, f1(F::HZ), 0.35).link(M2, f1(F::RES), 0.35).link(src::WHEEL, f1(F::HZ), 0.3).echo("1/8 dot", 0.4, 0.25).hall(1.8, 0.16).level(16.5)));
    v.push(one(|| new("Sequences", "Marble run").a("Struck bar", &[(PLACE, 0.4)]).b("FM 1 to 5", &[(OCTAVE, 1.0), (LEVEL, 0.3), (PLACE, 0.2)]).open().env(1, 0.0, 0.35, 0.0, 0.3).arp(6.0, "1/16", 3.0, 0.5, &[1.0, 0.0, 0.7, 0.9, 0.0, 0.8, 0.6, 0.0, 1.0, 0.7, 0.0, 0.8], &[0.0, 0.0, 0.0, 7.0, 0.0, 0.0, 12.0, 0.0]).link(src::CHANCE, P::APART as usize, 0.5).link(src::VEL, b(PLACE), 0.3).link(M1, b(PLACE), 0.5).link(M2, b(LEVEL), 0.5)
        .link(src::WHEEL, a(PLACE), -0.4).echo("1/8", 0.4, 0.25).hall(2.3, 0.25).level(15.3)));
    v.push(one(|| new("Sequences", "Ticker tape").a("Old console", &[(PLACE, 0.2), (CHANCE, 0.0)]).f1(kind::LOW24, 5000.0, 0.0, 0.0, &[]).env(1, 0.0, 0.14, 0.0, 0.06).arp(2.0, "1/32", 2.0, 0.5, &[1.0, 0.7, 0.8, 0.7], &[0.0, 0.0, 12.0, 0.0]).lfo(1, "Triangle", Beat("2 bars"), &[]).link(LFO1, a(PLACE), 0.6).link(M1, f1(F::HZ), -0.4).link(M2, a(PLACE), 0.5).link(src::WHEEL, a(PLACE), 0.5)
        .fx(1, fx::CRUSH, 0.4, 0.2, 0.9, 0.6).echo("1/8 dot", 0.35, 0.22).level(14.6)));
    v.push(one(|| new("Sequences", "Iron gamelan").a("Gong", &[(PLACE, 0.4)]).b("Plate", &[(OCTAVE, 1.0), (LEVEL, 0.3), (PLACE, 0.5)]).f1(kind::LOW24, 4000.0, 0.0, 0.1, &[]).env(1, 0.0, 0.9, 0.0, 0.7).arp(4.0, "1/8", 2.0, 0.7, &[1.0, 0.6, 0.8, 0.0, 0.9, 0.7, 0.0, 0.8], &[0.0, 0.0, 12.0, 0.0, 7.0, 0.0, 0.0, -12.0]).link(src::VEL, a(PLACE), 0.3).link(M1, f1(F::HZ), -0.4).link(M2, b(PLACE), 0.4).link(src::WHEEL, a(PLACE), 0.4)
        .hall(3.2, 0.3).level(19.5)));
    v.push(one(|| new("Sequences", "Trance gate").a("Three saws", &[(PLACE, 0.3)]).many(0, 9.0, 0.48, 0.85, 1.0).b("Two saws", &[(OCTAVE, 1.0), (LEVEL, 0.35)]).many(1, 5.0, 0.4, 0.8, 1.0).f1(kind::LOW24, 3000.0, 0.2, 0.0, &[]).env(1, 0.0, 0.2, 1.0, 0.15).arp(7.0, "1/16", 1.0, 0.45, &[1.0, 0.0, 0.8, 1.0, 0.0, 0.9, 0.0, 0.8, 1.0, 0.0, 0.8, 0.0, 1.0, 0.7, 0.9, 0.0], &[0.0])
        .lfo(1, "Triangle", Beat("4 bars"), &[]).link(LFO1, f1(F::HZ), 0.2).link(M1, f1(F::HZ), 0.3).link(M2, a(DETUNE), 0.3).link(src::WHEEL, f1(F::RES), 0.4).echo("1/8 dot", 0.45, 0.28).hall(2.4, 0.25).level(4.9)));
    v.push(one(|| new("Sequences", "Clock tower").a("Bell", &[(PLACE, 0.4)]).b("Click and tone", &[(OCTAVE, -1.0), (LEVEL, 0.5), (PLACE, 0.4)]).open().env(1, 0.0, 0.8, 0.0, 0.6).arp(1.0, "1/8 T", 2.0, 0.6, &[1.0, 0.6, 0.7, 0.9, 0.6, 0.7], &[0.0, 0.0, 0.0, 12.0, 0.0, 0.0]).link(src::VEL, a(PLACE), -0.3).link(M1, a(PLACE), -0.4).link(M2, b(LEVEL), 0.4).link(src::WHEEL, b(PLACE), 0.5).echo("1/4 T", 0.4, 0.25).hall(3.0, 0.3).level(12.9)));
    v.push(one(|| new("Sequences", "Berlin morning").a("Two saws", &[(PLACE, 0.2), (OCTAVE, -1.0), (CHANCE, 0.0)]).b("Pulse width", &[(OCTAVE, -1.0), (FINE, 6.0), (LEVEL, 0.6)]).f1(kind::LADDER, 420.0, 0.45, 0.35, &[(F::DRIVE, 0.25)]).env(1, 0.0, 0.25, 0.3, 0.1).env(2, 0.0, 0.2, 0.0, 0.1).arp(8.0, "1/16", 1.0, 0.5, &[1.0, 0.7, 0.7, 0.9, 0.7, 0.7, 0.8, 0.7], &[0.0, 0.0, 12.0, 0.0, 7.0, 0.0, 10.0, 3.0])
        .lfo(1, "Sine", Hz(0.06), &[]).link(LFO1, f1(F::HZ), 0.25).link(M1, f1(F::HZ), 0.35).link(M2, f1(F::RES), 0.3).link(src::WHEEL, f1(F::HZ), 0.35).echo("1/8 dot", 0.5, 0.3).hall(1.6, 0.14).level(16.2)));

    // ---- Bells and metal ----
    v.push(one(|| new("Bells", "Snow bells").a("Chimes", &[(PLACE, 0.2)]).many(0, 2.0, 0.15, 1.0, 0.8).b("Bell", &[(OCTAVE, 1.0), (LEVEL, 0.25), (PLACE, 0.4)]).open().env(1, 0.0, 3.0, 0.0, 2.2).env(3, 0.0, 1.0, 0.0, 1.0).link(ENV3, a(PLACE), -0.2).link(src::VEL, b(LEVEL), 0.25).link(M1, a(PLACE), -0.3).link(M2, a(DETUNE), 0.4).link(src::WHEEL, b(LEVEL), 0.3).hall(3.6, 0.32).level(5.6)));
    v.push(one(|| new("Bells", "Temple bowl").a("Bowl", &[(OCTAVE, -1.0), (PLACE, 0.4)]).many(0, 3.0, 0.12, 1.0, 1.0).b("Gong", &[(LEVEL, 0.3), (PLACE, 0.3)]).open().env(1, 0.015, 7.0, 0.0, 4.5).lfo(1, "Sine", Hz(1.3), &[]).link(LFO1, a(PAN), 0.25).link(LFO1, a(PLACE), 0.1).link(src::VEL, b(LEVEL), 0.3).link(M1, b(LEVEL), 0.4).link(M2, a(PLACE), 0.5).link(src::WHEEL, b(PLACE), 0.5).hall(5.0, 0.35).level(3.5)));
    v.push(one(|| new("Bells", "Toy box").a("Tines", &[(OCTAVE, 1.0), (PLACE, 0.5), (CHANCE, 0.0)]).b("Glass", &[(OCTAVE, 1.0), (LEVEL, 0.3), (PLACE, 0.6)]).noise(3.0, 0.08, 0.8).open().env(1, 0.0, 1.1, 0.0, 0.8).link(src::CHANCE, a(FINE), 0.04).link(src::VEL, b(LEVEL), 0.2).link(M1, a(PLACE), -0.4).link(M2, b(LEVEL), 0.4).link(src::WHEEL, a(PLACE), 0.3).hall(1.9, 0.24).level(8.2)));
    v.push(one(|| new("Bells", "Broken carillon").a("Bell", &[(PLACE, 0.2), (BEND1, warp::RING_B), (BY1, 0.5)]).b("Basic shapes", &[(SEMI, 6.0), (LEVEL, 0.0), (CHANCE, 0.0)]).c("Rust", &[(OCTAVE, 1.0), (LEVEL, 0.2), (PLACE, 0.4)]).open().env(1, 0.0, 2.6, 0.0, 1.8).link(M1, a(PLACE), 0.4).link(M2, a(BY1), 0.4).link(src::WHEEL, c(LEVEL), 0.4).link(src::VEL, c(LEVEL), 0.15).hall(3.4, 0.3).level(8.3)));
    v.push(one(|| new("Bells", "Digital harp").a("FM 1 to 3", &[(PLACE, 0.2), (CHANCE, 0.0)]).b("FM 2 to 1", &[(OCTAVE, 1.0), (LEVEL, 0.35), (PLACE, 0.2)]).f1(kind::LOW24, 6000.0, 0.0, 0.0, &[]).env(1, 0.0, 1.8, 0.0, 1.0).env(3, 0.0, 0.4, 0.0, 0.4).link(ENV3, a(PLACE), 0.35).link(ENV3, b(PLACE), 0.3).link(src::VEL, a(PLACE), 0.15).link(M1, f1(F::HZ), -0.5).link(M2, b(PLACE), 0.4).link(src::WHEEL, b(LEVEL), 0.3)
        .echo("1/8", 0.35, 0.2).hall(2.6, 0.26).level(4.3)));
    v.push(one(|| new("Bells", "Cold anvil").a("Plate", &[(PLACE, 0.4)]).b("Rust", &[(LEVEL, 0.5), (PLACE, 0.6), (OCTAVE, -1.0)]).noise(0.0, 0.2, 0.7).f1(kind::COMB_MINUS, 500.0, 0.8, 0.0, &[(F::MIX, 0.5), (F::MORE, 0.3), (F::KEYS, 0.5)]).env(1, 0.0, 1.0, 0.0, 0.8).link(M1, f1(F::MORE), 0.4).link(M2, b(PLACE), 0.4).link(src::VEL, a(LEVEL), 0.2).link(src::WHEEL, f1(F::HZ), 0.3).hall(2.8, 0.28).level(12.0)));

    // ---- Voices ----
    v.push(one(|| new("Voices", "Hidden choir").a("Choir", &[(PLACE, 0.4)]).many(0, 5.0, 0.38, 0.9, 1.0).b("Child", &[(OCTAVE, 1.0), (LEVEL, 0.25), (PLACE, 0.4)]).many(1, 3.0, 0.35, 0.9, 1.0).noise(1.0, 0.07, 0.6).f1(kind::LOW24, 4000.0, 0.0, 0.0, &[]).env(1, 0.25, 1.0, 0.9, 0.8).lfo(1, "Drift", Hz(0.5), &[]).link(LFO1, a(PLACE), 0.3).lfo(2, "Sine", Hz(5.0), &[(L::FADE, 0.8)]).link(LFO2, a(FINE), 0.04)
        .link(M1, f1(F::HZ), -0.4).link(M2, a(PLACE), 0.4).link(src::WHEEL, b(LEVEL), 0.4).hall(3.4, 0.35).level(9.8)));
    v.push(one(|| new("Voices", "Vowel walker").a("Vowels", &[(PLACE, 0.0)]).many(0, 3.0, 0.25, 0.9, 0.7).b("Sine to saw", &[(OCTAVE, -1.0), (LEVEL, 0.4), (PLACE, 0.5)]).f1(kind::VOWELS, 1000.0, 0.4, 0.0, &[(F::MIX, 0.5)]).env(1, 0.02, 1.0, 0.9, 0.3).lfo(1, "Triangle", Beat("1 bar"), &[(L::MODE, 1.0), (L::PHASE, 0.75)]).link(LFO1, a(PLACE), 0.5).link(LFO1, f1(F::MORE), 0.5).values(&[(a(PLACE), 0.5), (f1(F::MORE), 0.5)])
        .link(M1, f1(F::HZ), 0.25).link(M2, f1(F::MIX), 0.4).link(src::WHEEL, a(PLACE), 0.4).echo("1/8", 0.3, 0.18).hall(1.8, 0.2).level(9.6)));
    v.push(one(|| new("Voices", "Monk machine").a("Throat", &[(OCTAVE, -1.0), (PLACE, 0.2)]).many(0, 4.0, 0.25, 0.95, 0.8).b("Overtone singer", &[(OCTAVE, -1.0), (LEVEL, 0.55), (PLACE, 0.3)]).f1(kind::LOW24, 3000.0, 0.0, 0.0, &[]).env(1, 0.12, 1.0, 0.95, 0.6).lfo(1, "Chance", Beat("1/2"), &[(L::SMOOTH, 0.4)]).link(LFO1, b(PLACE), 0.45).link(M1, f1(F::HZ), -0.4).link(M2, a(PLACE), 0.6).link(src::WHEEL, b(PLACE), 0.6).hall(4.0, 0.32).level(1.3)));
    v.push(one(|| new("Voices", "Alien radio").a("Alien", &[(PLACE, 0.2)]).b("Whisper", &[(LEVEL, 0.5), (PLACE, 0.4)]).many(1, 3.0, 0.3, 0.9, 1.0).f1(kind::BAND12, 1300.0, 0.3, 0.0, &[(F::MIX, 0.7)]).lfo(1, "Chaos", Hz(2.5), &[]).link(LFO1, a(PLACE), 0.5).link(LFO1, f1(F::HZ), 0.2).link(M1, f1(F::HZ), 0.3).link(M2, b(LEVEL), 0.3).link(src::WHEEL, a(PLACE), 0.5).fx(1, fx::SHIFT, 0.56, 0.3, 0.7, 0.4).fx(2, fx::ECHO, beat("1/8"), 0.5, 0.5, 0.35).hall(2.0, 0.2).level(10.1)));
    v.push(one(|| new("Voices", "Lullaby hum").a("Nasal", &[(PLACE, 0.2)]).many(0, 3.0, 0.2, 0.9, 0.6).b("Basic shapes", &[(LEVEL, 0.55)]).f1(kind::LOW24, 1100.0, 0.0, 0.0, &[(F::KEYS, 0.3)]).env(1, 0.09, 1.0, 0.85, 0.35).lfo(1, "Sine", Hz(5.2), &[(L::FADE, 0.6)]).link(LFO1, a(FINE), 0.06).link(LFO1, b(FINE), 0.06).link(M1, f1(F::HZ), 0.4).link(M2, a(PLACE), 0.6).link(src::WHEEL, a(PLACE), 0.4).p(&[(P::GLIDE, 0.05)]).hall(2.4, 0.26).level(3.4)));

    // ---- Atmospheres and effects ----
    v.push(one(|| new("Atmospheres", "Engine of the moon").a("Fractal", &[(OCTAVE, -2.0), (PLACE, 0.3)]).many(0, 4.0, 0.5, 1.0, 1.0).b("Storm", &[(OCTAVE, -1.0), (LEVEL, 0.4)]).many(1, 2.0, 0.4, 1.0, 1.0).noise(2.0, 0.35, 0.4).f1(kind::LOW24, 700.0, 0.25, 0.0, &[]).env(1, 1.5, 1.0, 1.0, 3.0).lfo(1, "Drift", Hz(0.3), &[]).link(LFO1, f1(F::HZ), 0.2).lfo(2, "Sine", Hz(0.06), &[]).link(LFO2, a(PLACE), 0.5).link(LFO2, b(PLACE), 0.5)
        .link(M1, f1(F::HZ), 0.4).link(M2, b(LEVEL), 0.4).link(src::WHEEL, f1(F::RES), 0.4).fx(1, fx::ROOM, 0.95, 0.9, 0.45, 0.6).level(5.9)));
    v.push(one(|| new("Atmospheres", "Rain on tin").a("Dust", &[(PLACE, 0.3)]).many(0, 4.0, 0.6, 1.0, 1.0).noise(4.0, 0.7, 0.55).f1(kind::COMB_DARK, 400.0, 0.75, 0.0, &[(F::KEYS, 1.0), (F::MORE, 0.35)]).env(1, 0.8, 1.0, 1.0, 1.8).values(&[(a(LEVEL), 0.25)]).lfo(1, "Drift", Hz(0.4), &[]).link(LFO1, P::NOISE_COLOUR as usize, 0.2).link(M1, f1(F::MORE), -0.3).link(M2, a(LEVEL), 0.4).link(src::WHEEL, P::NOISE_COLOUR as usize, 0.3).hall(3.0, 0.3).level(9.4)));
    v.push(one(|| new("Atmospheres", "Wind through wires").a("Harmonica", &[(PLACE, 0.6), (LEVEL, 0.4)]).many(0, 3.0, 0.4, 1.0, 1.0).noise(6.0, 0.8, 0.6).f1(kind::PEAKS, 600.0, 0.75, 0.0, &[(F::KEYS, 1.0), (F::MORE, 0.45)]).env(1, 1.2, 1.0, 1.0, 2.0).lfo(1, "Drift", Hz(0.6), &[]).link(LFO1, f1(F::HZ), 0.12).link(LFO1, f1(F::MORE), 0.3).link(M1, f1(F::HZ), 0.3).link(M2, a(LEVEL), 0.4).link(src::WHEEL, f1(F::RES), 0.2).fx(1, fx::ROOM, 0.8, 0.8, 0.6, 0.5).level(17.9)));
    v.push(one(|| new("Atmospheres", "Falling satellite").a("Modem", &[(PLACE, 0.4), (KEYS, 1.0)]).b("Data", &[(LEVEL, 0.35), (OCTAVE, -1.0)]).f1(kind::LOW24, 3000.0, 0.3, 0.0, &[]).env(1, 0.01, 1.0, 0.9, 1.2).env(3, 0.0, 6.0, 0.0, 2.0).link(ENV3, P::TUNE as usize, 0.35).lfo(1, "Chance", Beat("1/16"), &[]).link(LFO1, b(PLACE), 0.5).link(LFO1, a(PLACE), 0.3).link(M1, f1(F::HZ), -0.4).link(M2, b(LEVEL), 0.4).link(src::WHEEL, f1(F::RES), 0.4)
        .fx(1, fx::SHIFT, 0.42, 0.5, 0.8, 0.5).fx(2, fx::ECHO, beat("1/8 dot"), 0.6, 0.5, 0.4).hall(3.5, 0.3).level(4.7)));
    v.push(one(|| new("Atmospheres", "Rising fog").a("Noise in a loop", &[(PLACE, 0.5)]).many(0, 3.0, 0.6, 1.0, 1.0).b("Random walk", &[(LEVEL, 0.4)]).many(1, 2.0, 0.4, 1.0, 1.0).noise(0.0, 0.3, 0.5).f1(kind::LADDER_BAND24, 300.0, 0.35, 0.0, &[]).env(1, 2.0, 1.0, 1.0, 1.5).env(3, 6.0, 1.0, 1.0, 1.0).link(ENV3, f1(F::HZ), 0.45).link(ENV3, P::TUNE as usize, 0.1).link(M1, f1(F::HZ), 0.3).link(M2, f1(F::RES), 0.4).link(src::WHEEL, f1(F::HZ), 0.3)
        .fx(1, fx::FLANGER, 0.2, 0.6, 0.8, 0.4).fx(2, fx::ROOM, 0.7, 0.8, 0.7, 0.45).level(14.3)));
    v.push(one(|| new("Atmospheres", "Broken elevator").a("Engine", &[(OCTAVE, -2.0), (PLACE, 0.5)]).b("Rust", &[(OCTAVE, -1.0), (LEVEL, 0.4)]).many(1, 3.0, 0.4, 1.0, 1.0).noise(7.0, 0.35, 0.5).f1(kind::PEAKS, 380.0, 0.5, 0.0, &[(F::MORE, 0.5)]).env(1, 0.6, 1.0, 1.0, 1.5).lfo(1, "Chance", Hz(2.0), &[(L::SMOOTH, 0.25)]).link(LFO1, f1(F::HZ), 0.25).lfo(2, "Drift", Hz(0.3), &[]).link(LFO2, b(PLACE), 0.6).link(M1, f1(F::HZ), 0.3).link(M2, b(LEVEL), 0.5)
        .link(src::WHEEL, a(PLACE), 0.4).fx(1, fx::TUBE, 0.3, 0.7, 0.6, 0.6).fx(2, fx::ROOM, 0.6, 0.6, 0.5, 0.4).level(4.2)));
    v.push(one(|| new("Atmospheres", "Deep field").a("Octaves", &[(OCTAVE, -1.0), (PLACE, 0.3)]).many(0, 5.0, 0.3, 1.0, 1.0).b("Scattered", &[(LEVEL, 0.3), (PLACE, 0.5)]).many(1, 4.0, 0.3, 1.0, 1.0).f1(kind::LOW24, 1500.0, 0.1, 0.0, &[]).env(1, 2.0, 1.0, 1.0, 4.0).lfo(1, "Drift", Hz(0.25), &[]).link(LFO1, a(PLACE), 0.4).lfo(2, "Drift", Hz(0.4), &[]).link(LFO2, b(LEVEL), 0.35).link(M1, f1(F::HZ), 0.35).link(M2, b(PLACE), 0.5)
        .link(src::WHEEL, b(LEVEL), 0.4).fx(1, fx::SHIMMER, 0.85, 0.6, 0.6, 0.6).level(7.2)));

    // ---- a plain start ----
    v.push(one(|| new("Basics", "One saw").a("Basic shapes", &[(PLACE, 0.5)]).open().level(4.1)));
    v.push(one(|| new("Basics", "Empty desk").a("Basic shapes", &[]).open().level(0.6)));

    // ---- many more ----
    reeses(&mut v);
    pluck_basses(&mut v);
    others(&mut v);
    hard(&mut v);
    v
}
