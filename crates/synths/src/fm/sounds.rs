//! The sounds of Opwright. The first macro makes everything brighter, the second one changes the
//! character, the wheel brings vibrato.

use super::bank::{feedback, wire};
use super::morph::{CORNERS, N};
use super::{ALL, ENV1, LAYOUT, LFO1, O, P, op_at};
use crate::kit::chain::fx;
use crate::kit::filter::kind;
use crate::kit::lfo::L;
use crate::kit::sound::Speed::{Beat, Hz};
use crate::kit::sound::{Sound, one};
use crate::kit::synth::src::{CHANCE, KEY, MACRO, PRESS, VEL, WHEEL};
use wright_core::Preset;

const M1: usize = MACRO;
const M2: usize = MACRO + 1;
const LFO2: usize = LFO1 + 1;
const ENV2: usize = ENV1 + 1;

/// Four rates and four levels.
type Way = [f32; 8];
const PIANO: Way = [96.0, 32.0, 22.0, 55.0, 99.0, 88.0, 0.0, 0.0];
const TINE: Way = [97.0, 48.0, 30.0, 55.0, 99.0, 60.0, 0.0, 0.0];
const BELL: Way = [97.0, 30.0, 18.0, 36.0, 99.0, 88.0, 0.0, 0.0];
const CHIME: Way = [97.0, 36.0, 24.0, 40.0, 99.0, 80.0, 0.0, 0.0];
const PLUCK: Way = [98.0, 46.0, 38.0, 52.0, 99.0, 82.0, 0.0, 0.0];
const SHORT: Way = [98.0, 60.0, 50.0, 60.0, 99.0, 70.0, 0.0, 0.0];
const TICK: Way = [99.0, 72.0, 66.0, 70.0, 99.0, 50.0, 0.0, 0.0];
const HOLD: Way = [85.0, 50.0, 40.0, 58.0, 99.0, 96.0, 95.0, 0.0];
const ORGAN: Way = [92.0, 99.0, 99.0, 72.0, 99.0, 99.0, 99.0, 0.0];
const SLOW: Way = [42.0, 40.0, 35.0, 42.0, 97.0, 94.0, 94.0, 0.0];
const SWELL: Way = [31.0, 30.0, 30.0, 38.0, 99.0, 92.0, 92.0, 0.0];
const HORN: Way = [68.0, 45.0, 40.0, 58.0, 99.0, 95.0, 93.0, 0.0];
const LIP: Way = [57.0, 48.0, 40.0, 55.0, 99.0, 86.0, 80.0, 0.0];
const BASS: Way = [98.0, 42.0, 30.0, 63.0, 99.0, 92.0, 84.0, 0.0];
const BITE: Way = [98.0, 54.0, 36.0, 60.0, 99.0, 76.0, 64.0, 0.0];
const LEAD: Way = [90.0, 50.0, 40.0, 60.0, 99.0, 94.0, 92.0, 0.0];

trait Parts: Sized {
    /// Algorithm from 1 to 40 and feedback from 0 to 7.
    fn alg(self, k: usize, back: f32) -> Self;
    /// Ratio, level, way and touch of an operator.
    fn op(self, k: usize, ratio: f32, level: f32, way: Way, touch: f32, more: &[(O, f32)]) -> Self;
    /// An operator that does not follow the keys.
    fn fixed(self, k: usize, hz: f32, level: f32, way: Way, more: &[(O, f32)]) -> Self;
    fn shake(self, hz: f32, own: f32) -> Self;
    fn usual(self) -> Self;
    fn stack(self, copies: f32, detune: f32, width: f32) -> Self;
    fn f(self, kind: usize, hz: f32, res: f32, env: f32) -> Self;
}

const fn o(k: usize, o: O) -> usize {
    op_at(k - 1) + o as usize
}

impl Parts for Sound {
    #[inline(never)]
    fn alg(self, k: usize, back: f32) -> Self {
        let v: Vec<(usize, f32)> = wire(k - 1, feedback(back)).into_iter().filter(|(p, v)| (ALL[*p].default() - v).abs() > 1e-6).collect();
        self.set(&v)
    }
    #[inline(never)]
    fn op(self, k: usize, ratio: f32, level: f32, way: Way, touch: f32, more: &[(O, f32)]) -> Self {
        let at = op_at(k - 1);
        let coarse = if ratio < 1.0 { 0.0 } else { ratio.floor() };
        let fine = (ratio / if ratio < 1.0 { 0.5 } else { coarse } - 1.0) * 100.0;
        self.group(
            at,
            &[
                (O::ON, 1.0),
                (O::COARSE, coarse),
                (O::FINE, (fine * 10.0).round() / 10.0),
                (O::LEVEL, level),
                (O::TOUCH, touch),
                (O::R1, way[0]),
                (O::R2, way[1]),
                (O::R3, way[2]),
                (O::R4, way[3]),
                (O::L1, way[4]),
                (O::L2, way[5]),
                (O::L3, way[6]),
                (O::L4, way[7]),
            ],
        )
        .group(at, more)
    }
    #[inline(never)]
    fn fixed(self, k: usize, hz: f32, level: f32, way: Way, more: &[(O, f32)]) -> Self {
        let tens = hz.log10().floor().clamp(0.0, 3.0);
        let fine = ((hz.log10() - tens) * 1000.0).round() / 10.0;
        self.op(k, 1.0, level, way, 2.0, &[(O::FIXED, 1.0), (O::COARSE, tens), (O::FINE, fine)]).group(op_at(k - 1), more)
    }
    /// Vibrato, always and by the wheel.
    #[inline(never)]
    fn shake(self, hz: f32, own: f32) -> Self {
        self.lfo(1, "Sine", Hz(hz), &[(L::FADE, 0.35)]).p(&[(P::VIBRATO, own)]).link(WHEEL, P::VIBRATO, 0.12)
    }
    /// The two macros as they are in most sounds.
    #[inline(never)]
    fn usual(self) -> Self {
        self.link(M1, P::BRIGHT, 0.35).link(M2, P::SPREAD, 0.8)
    }
    #[inline(never)]
    fn stack(self, copies: f32, detune: f32, width: f32) -> Self {
        self.p(&[(P::COPY, copies), (P::DETUNE, detune), (P::WIDTH, width)])
    }
    #[inline(never)]
    fn f(self, kind: usize, hz: f32, res: f32, env: f32) -> Self {
        self.p(&[(P::FILTER, 1.0), (P::KIND, kind as f32), (P::HZ, hz), (P::RES, res), (P::BY_ENV, env)])
    }
}

fn new(bank: &str, name: &str) -> Sound {
    Sound::new(&LAYOUT, bank, name)
}

/// Puts four sounds into the corners. Macros one and two walk across and down.
fn between(s: Sound, v: &[Preset], four: [&str; 4]) -> Sound {
    let find = |name: &str| v.iter().find(|p| p.name == name).unwrap_or_else(|| panic!("there is no sound {name:?}"));
    let own: Vec<(usize, f32)> = find(four[0]).values.iter().copied().filter(|(i, _)| *i < N).collect();
    let mut s = s.set(&own).p(&[(P::MORPH, 1.0)]).link(M1, P::MX, 1.0).link(M2, P::MY, 1.0).link(WHEEL, P::VIBRATO, 0.12);
    for (name, corner) in four.into_iter().zip(CORNERS) {
        let mut x: Vec<f32> = ALL[..N].iter().map(|d| d.default()).collect();
        find(name).values.iter().filter(|(i, _)| *i < N).for_each(|(i, y)| x[*i] = *y);
        s = s.array(corner, x);
    }
    s
}

#[rustfmt::skip]
pub fn all() -> Vec<Preset> {
    let mut v = Vec::new();
    // ---- first impressions ----
    v.push(one(|| new("Keys", "Sunday tines").alg(5, 4.0).op(1, 1.0, 97.0, PIANO, 2.0, &[(O::DETUNE, 3.0)]).op(2, 14.0, 60.0, TINE, 5.0, &[]).op(3, 1.0, 98.0, PIANO, 2.0, &[(O::DETUNE, -3.0)]).op(4, 1.0, 72.0, PIANO, 6.0, &[]).op(5, 1.0, 90.0, PIANO, 3.0, &[]).op(6, 1.0, 66.0, TINE, 6.0, &[])
        .usual().shake(4.6, 0.0).chorus(0.35).hall(1.7, 0.16).level(1.1)));
    v.push(one(|| new("Bells", "Temple in the rain").alg(5, 3.0).op(1, 1.0, 96.0, BELL, 1.0, &[]).op(2, 3.5, 78.0, BELL, 3.0, &[]).op(3, 1.0, 90.0, BELL, 1.0, &[(O::DETUNE, 6.0)]).op(4, 3.5, 74.0, BELL, 3.0, &[(O::DETUNE, -5.0)]).op(5, 0.5, 86.0, BELL, 1.0, &[]).op(6, 1.4, 68.0, CHIME, 3.0, &[]).usual().shake(4.0, 0.0).echo("1/4", 0.35, 0.16).hall(4.2, 0.34).level(4.2)));
    v.push(one(|| new("Bass", "Rubber stamp").alg(1, 5.0).op(1, 1.0, 99.0, BASS, 2.0, &[]).op(2, 1.0, 82.0, BITE, 5.0, &[]).op(3, 1.0, 94.0, BASS, 2.0, &[(O::DETUNE, 5.0)]).op(4, 2.0, 74.0, BITE, 5.0, &[]).op(5, 1.0, 68.0, SHORT, 4.0, &[]).op(6, 5.0, 60.0, TICK, 4.0, &[]).p(&[(P::TUNE, -12.0)]).solo(1.0, 0.0).usual().shake(5.0, 0.0).level(5.9)));
    v.push(one(|| new("Brass and strings", "Eighties skyline").alg(22, 6.0).op(1, 1.0, 97.0, HORN, 2.0, &[]).op(2, 1.0, 78.0, LIP, 4.0, &[]).op(3, 1.0, 96.0, HORN, 2.0, &[(O::DETUNE, 6.0)]).op(4, 1.0, 95.0, HORN, 2.0, &[(O::DETUNE, -6.0)]).op(5, 0.5, 90.0, HORN, 2.0, &[]).op(6, 1.0, 80.0, LIP, 4.0, &[]).usual().shake(5.2, 0.0).chorus(0.3).hall(2.0, 0.2).level(6.6)));

    // ---- Keys ----
    v.push(one(|| new("Keys", "Rubbed glass piano").alg(5, 2.0).op(1, 1.0, 97.0, PIANO, 2.0, &[]).op(2, 1.0, 74.0, PIANO, 5.0, &[]).op(3, 1.0, 94.0, PIANO, 2.0, &[(O::DETUNE, 4.0)]).op(4, 9.0, 52.0, TINE, 5.0, &[]).op(5, 2.0, 76.0, PIANO, 3.0, &[]).op(6, 1.0, 64.0, TINE, 5.0, &[]).usual().shake(4.2, 0.0).chorus(0.4).hall(2.2, 0.22).level(4.2)));
    v.push(one(|| new("Keys", "Concert upright").alg(3, 4.0).op(1, 1.0, 98.0, PIANO, 3.0, &[]).op(2, 1.0, 76.0, PIANO, 5.0, &[(O::RIGHT, 28.0)]).op(3, 3.0, 62.0, TINE, 5.0, &[(O::RIGHT, 40.0)]).op(4, 1.0, 93.0, PIANO, 3.0, &[(O::DETUNE, 3.0)]).op(5, 2.0, 68.0, PIANO, 5.0, &[(O::RIGHT, 36.0)]).op(6, 7.0, 54.0, TICK, 5.0, &[(O::RIGHT, 50.0)]).usual().shake(5.0, 0.0).hall(1.8, 0.18).level(1.3)));
    v.push(one(|| new("Keys", "Basement clav").alg(4, 5.0).op(1, 1.0, 96.0, PLUCK, 2.0, &[(O::R4, 68.0)]).op(2, 3.0, 79.0, PLUCK, 4.0, &[]).op(3, 1.0, 74.0, SHORT, 5.0, &[]).op(4, 0.5, 92.0, PLUCK, 2.0, &[(O::R4, 68.0)]).op(5, 4.0, 74.0, PLUCK, 4.0, &[]).op(6, 1.0, 66.0, TICK, 5.0, &[]).usual().shake(5.0, 0.0).link(WHEEL, P::BRIGHT, 0.2).level(8.6)));
    v.push(one(|| new("Keys", "Crystal lounge").alg(7, 3.0).op(1, 1.0, 97.0, PIANO, 2.0, &[]).op(2, 2.0, 66.0, PIANO, 5.0, &[]).op(3, 1.0, 90.0, PIANO, 2.0, &[(O::DETUNE, 5.0)]).op(4, 11.0, 58.0, TINE, 5.0, &[]).op(5, 1.0, 70.0, PIANO, 5.0, &[]).op(6, 14.0, 50.0, TICK, 5.0, &[]).usual().shake(4.4, 0.05).chorus(0.45).echo("1/8", 0.25, 0.12).hall(2.0, 0.2).level(1.9)));
    v.push(one(|| new("Keys", "Old reed box").alg(5, 6.0).op(1, 1.0, 97.0, PIANO, 2.0, &[(O::WAVE, 22.0)]).op(2, 1.0, 70.0, PIANO, 6.0, &[]).op(3, 1.0, 88.0, PIANO, 2.0, &[]).op(4, 2.0, 68.0, PLUCK, 6.0, &[]).op(5, 1.0, 74.0, SHORT, 4.0, &[]).op(6, 6.0, 62.0, TICK, 5.0, &[]).usual().shake(5.4, 0.0).p(&[(P::TREMOLO, 0.12)]).group(op_at(0), &[(O::TREMOLO, 0.4)]).hall(1.4, 0.14).level(6.1)));
    v.push(one(|| new("Keys", "Music box thief").alg(32, 0.0).op(1, 2.0, 96.0, CHIME, 2.0, &[]).op(2, 7.9, 74.0, PLUCK, 4.0, &[]).op(3, 13.2, 62.0, SHORT, 4.0, &[]).op(4, 1.0, 66.0, CHIME, 2.0, &[]).op(5, 2.0, 82.0, CHIME, 2.0, &[(O::DETUNE, 9.0)]).op(6, 21.0, 52.0, TICK, 4.0, &[]).link(CHANCE, P::TUNE, 0.002).usual().shake(4.0, 0.0).hall(2.4, 0.28).level(11.6)));
    v.push(one(|| new("Keys", "Midnight talk show").alg(5, 5.0).op(1, 1.0, 97.0, PIANO, 2.0, &[(O::DETUNE, 5.0)]).op(2, 1.0, 76.0, TINE, 6.0, &[]).op(3, 1.0, 96.0, PIANO, 2.0, &[(O::DETUNE, -5.0)]).op(4, 14.0, 50.0, TINE, 6.0, &[]).op(5, 4.0, 62.0, CHIME, 3.0, &[]).op(6, 4.0, 54.0, TINE, 5.0, &[]).usual().shake(4.8, 0.04).chorus(0.55).hall(2.6, 0.24).level(3.4)));
    v.push(one(|| new("Keys", "Paper harpsichord").alg(16, 5.0).op(1, 1.0, 98.0, PLUCK, 1.0, &[(O::R3, 30.0)]).op(2, 3.0, 78.0, PLUCK, 2.0, &[]).op(3, 5.0, 74.0, PLUCK, 2.0, &[]).op(4, 7.0, 64.0, SHORT, 2.0, &[]).op(5, 2.0, 76.0, PLUCK, 2.0, &[]).op(6, 9.0, 62.0, SHORT, 2.0, &[]).usual().shake(5.0, 0.0).hall(1.7, 0.18).level(3.7)));

    // ---- Bells ----
    v.push(one(|| new("Bells", "Tower at noon").alg(21, 2.0).op(1, 1.0, 95.0, BELL, 1.0, &[]).op(2, 1.19, 86.0, BELL, 1.0, &[]).op(3, 2.74, 74.0, BELL, 3.0, &[]).op(4, 0.5, 90.0, BELL, 1.0, &[]).op(5, 2.0, 82.0, CHIME, 1.0, &[]).op(6, 3.76, 72.0, CHIME, 3.0, &[]).usual().shake(3.0, 0.0).hall(5.0, 0.36).level(5.3)));
    v.push(one(|| new("Bells", "Icicles").alg(5, 0.0).op(1, 4.0, 94.0, CHIME, 2.0, &[]).op(2, 11.0, 66.0, CHIME, 4.0, &[]).op(3, 4.0, 88.0, CHIME, 2.0, &[(O::DETUNE, 8.0)]).op(4, 5.41, 70.0, CHIME, 4.0, &[]).op(5, 2.0, 80.0, CHIME, 2.0, &[]).op(6, 7.13, 62.0, PLUCK, 4.0, &[]).usual().shake(5.0, 0.0).echo("1/8 dot", 0.45, 0.25).hall(3.6, 0.34).level(8.7)));
    v.push(one(|| new("Bells", "Teaspoons").alg(29, 2.0).op(1, 1.0, 90.0, CHIME, 2.0, &[]).op(2, 6.27, 78.0, PLUCK, 3.0, &[]).op(3, 3.0, 88.0, CHIME, 2.0, &[]).op(4, 8.21, 74.0, PLUCK, 4.0, &[]).op(5, 1.0, 92.0, CHIME, 2.0, &[]).op(6, 13.7, 66.0, SHORT, 4.0, &[]).usual().shake(5.0, 0.0).hall(2.4, 0.26).level(7.0)));
    v.push(one(|| new("Bells", "Steel island").alg(5, 4.0).op(1, 1.0, 97.0, CHIME, 2.0, &[]).op(2, 2.0, 76.0, PLUCK, 4.0, &[]).op(3, 2.0, 88.0, CHIME, 2.0, &[(O::DETUNE, 6.0)]).op(4, 1.0, 74.0, PLUCK, 4.0, &[]).op(5, 1.0, 90.0, CHIME, 2.0, &[(O::DETUNE, -6.0)]).op(6, 4.06, 72.0, SHORT, 4.0, &[]).usual().shake(5.6, 0.0).chorus(0.25).hall(1.8, 0.2).level(4.9)));
    v.push(one(|| new("Bells", "Wooden rain").alg(5, 2.0).op(1, 1.0, 98.0, SHORT, 2.0, &[(O::R3, 44.0)]).op(2, 4.0, 74.0, TICK, 5.0, &[]).op(3, 4.0, 82.0, SHORT, 3.0, &[]).op(4, 9.9, 64.0, TICK, 5.0, &[]).op(5, 1.0, 80.0, SHORT, 2.0, &[(O::DETUNE, 5.0)]).op(6, 0.5, 76.0, TICK, 3.0, &[]).usual().shake(5.0, 0.0).hall(1.6, 0.2).level(16.4)));
    v.push(one(|| new("Bells", "Vibrating plates").alg(5, 0.0).op(1, 1.0, 97.0, BELL, 2.0, &[(O::TREMOLO, 0.35)]).op(2, 4.0, 58.0, PLUCK, 5.0, &[]).op(3, 4.0, 74.0, CHIME, 3.0, &[(O::TREMOLO, 0.35)]).op(4, 1.0, 58.0, CHIME, 4.0, &[]).op(5, 10.0, 60.0, SHORT, 3.0, &[]).op(6, 1.0, 50.0, SHORT, 3.0, &[]).lfo(1, "Sine", Hz(5.0), &[]).p(&[(P::TREMOLO, 0.25)]).link(WHEEL, P::TREMOLO, 0.5).usual().hall(2.4, 0.24).level(7.2)));
    v.push(one(|| new("Bells", "Little gods").alg(36, 2.0).op(1, 1.0, 92.0, BELL, 1.0, &[(O::PAN, -0.4)]).op(2, 2.41, 80.0, BELL, 1.0, &[(O::PAN, 0.5)]).op(3, 3.93, 72.0, CHIME, 2.0, &[(O::PAN, -0.7)]).op(4, 5.2, 66.0, CHIME, 2.0, &[(O::PAN, 0.7)]).op(5, 0.5, 86.0, BELL, 1.0, &[]).op(6, 6.7, 60.0, PLUCK, 2.0, &[]).op(7, 1.0, 88.0, BELL, 1.0, &[(O::DETUNE, 7.0), (O::PAN, 0.4)]).op(8, 1.41, 62.0, CHIME, 4.0, &[]).usual().shake(3.6, 0.0).hall(4.6, 0.36).level(10.6)));

    // ---- Bass ----
    v.push(one(|| new("Bass", "Slap the table").alg(17, 5.0).op(1, 1.0, 99.0, BASS, 2.0, &[]).op(2, 1.0, 78.0, BITE, 5.0, &[]).op(3, 3.0, 76.0, SHORT, 6.0, &[]).op(4, 7.0, 66.0, TICK, 6.0, &[]).op(5, 1.0, 74.0, BITE, 4.0, &[]).op(6, 11.0, 62.0, TICK, 6.0, &[]).p(&[(P::TUNE, -12.0)]).solo(1.0, 0.0).usual().shake(5.0, 0.0).level(4.3)));
    v.push(one(|| new("Bass", "Glue pot").alg(5, 6.0).op(1, 1.0, 98.0, BASS, 2.0, &[]).op(2, 1.0, 85.0, BITE, 5.0, &[]).op(3, 0.5, 94.0, BASS, 1.0, &[]).op(4, 0.5, 70.0, BITE, 4.0, &[]).op(5, 2.0, 74.0, SHORT, 3.0, &[]).op(6, 1.0, 78.0, SHORT, 4.0, &[]).p(&[(P::TUNE, -12.0)]).solo(2.0, 0.05).usual().shake(5.0, 0.0).level(15.7)));
    v.push(one(|| new("Bass", "Chrome python").alg(16, 6.0).op(1, 1.0, 99.0, BASS, 1.0, &[]).op(2, 1.0, 84.0, HOLD, 4.0, &[]).op(3, 2.0, 76.0, BITE, 4.0, &[]).op(4, 3.0, 66.0, BITE, 3.0, &[]).op(5, 1.0, 80.0, LIP, 4.0, &[]).op(6, 2.0, 70.0, BITE, 3.0, &[]).p(&[(P::TUNE, -12.0)]).solo(2.0, 0.07).stack(2.0, 0.4, 0.4).usual().shake(5.0, 0.0).link(WHEEL, P::BRIGHT, 0.2).level(11.3)));
    v.push(one(|| new("Bass", "Round and deep").alg(5, 0.0).op(1, 1.0, 99.0, BASS, 1.0, &[]).op(2, 1.0, 62.0, BITE, 5.0, &[]).op(3, 1.0, 88.0, BASS, 1.0, &[(O::DETUNE, 4.0)]).op(4, 2.0, 58.0, SHORT, 5.0, &[]).p(&[(P::TUNE, -12.0)]).solo(2.0, 0.05).usual().shake(5.0, 0.0).level(12.5)));
    v.push(one(|| new("Bass", "Growling engine").alg(33, 6.0).op(1, 1.0, 98.0, BASS, 1.0, &[]).op(2, 1.0, 84.0, HOLD, 3.0, &[]).op(3, 1.0, 74.0, BITE, 4.0, &[]).op(4, 2.0, 66.0, HOLD, 3.0, &[]).op(5, 1.0, 58.0, HOLD, 2.0, &[]).p(&[(P::TUNE, -12.0)]).solo(2.0, 0.06).lfo(2, "Sine", Beat("1/4"), &[]).link(LFO2, o(2, O::LEVEL), 0.14).link(M1, P::BRIGHT, 0.3).link(M2, o(4, O::COARSE), 0.2).shake(5.0, 0.0).link(WHEEL, o(3, O::LEVEL), 0.2).level(12.3)));
    v.push(one(|| new("Bass", "Fretless evening").alg(5, 3.0).op(1, 1.0, 98.0, [80.0, 40.0, 28.0, 60.0, 99.0, 92.0, 80.0, 0.0], 2.0, &[]).op(2, 1.0, 72.0, [62.0, 46.0, 34.0, 60.0, 99.0, 86.0, 70.0, 0.0], 5.0, &[]).op(3, 1.0, 90.0, BASS, 2.0, &[(O::DETUNE, 5.0)]).op(4, 3.0, 56.0, BITE, 5.0, &[]).p(&[(P::TUNE, -12.0)]).solo(2.0, 0.1).usual().shake(5.0, 0.05).chorus(0.35).hall(1.4, 0.1).level(15.8)));
    v.push(one(|| new("Bass", "Warehouse stab").alg(2, 6.0).op(1, 1.0, 98.0, SHORT, 2.0, &[(O::R3, 40.0)]).op(2, 1.0, 87.0, SHORT, 5.0, &[]).op(3, 1.0, 92.0, SHORT, 2.0, &[(O::DETUNE, 7.0)]).op(4, 3.0, 78.0, SHORT, 5.0, &[]).op(5, 1.0, 70.0, TICK, 5.0, &[]).op(6, 5.0, 66.0, TICK, 5.0, &[]).p(&[(P::TUNE, -12.0)]).usual().shake(5.0, 0.0).echo("1/8 dot", 0.3, 0.14).level(13.1)));

    // ---- Brass and strings ----
    v.push(one(|| new("Brass and strings", "Royal fanfare").alg(18, 6.0).op(1, 1.0, 98.0, HORN, 2.0, &[]).op(2, 1.0, 77.0, LIP, 4.0, &[]).op(3, 1.0, 80.0, LIP, 4.0, &[]).op(4, 2.0, 66.0, LIP, 4.0, &[]).op(5, 1.0, 66.0, LIP, 3.0, &[]).op(6, 1.0, 60.0, HOLD, 3.0, &[]).stack(2.0, 0.35, 0.7).usual().shake(5.3, 0.04).hall(2.2, 0.22).level(2.9)));
    v.push(one(|| new("Brass and strings", "Lone trumpet").alg(18, 5.0).op(1, 1.0, 98.0, LEAD, 2.0, &[]).op(2, 1.0, 74.0, LIP, 4.0, &[]).op(3, 1.0, 79.0, LIP, 4.0, &[]).op(4, 1.0, 70.0, LIP, 4.0, &[]).op(5, 6.0, 46.0, TICK, 3.0, &[]).p(&[(P::PITCH_L1, 50.0), (P::PITCH_L4, 48.0), (P::PITCH_R1, 80.0)]).solo(2.0, 0.04).usual().shake(5.5, 0.09).link(PRESS, P::BRIGHT, 0.15).echo("1/8 dot", 0.25, 0.12).hall(2.4, 0.24).level(12.0)));
    v.push(one(|| new("Brass and strings", "Bowed wire").alg(2, 5.0).op(1, 1.0, 97.0, SLOW, 2.0, &[]).op(2, 1.0, 79.0, SLOW, 4.0, &[]).op(3, 1.0, 96.0, SLOW, 2.0, &[(O::DETUNE, 7.0)]).op(4, 2.0, 66.0, SLOW, 3.0, &[]).op(5, 1.0, 60.0, SLOW, 3.0, &[]).op(6, 5.0, 46.0, HOLD, 3.0, &[]).stack(2.0, 0.4, 0.9).usual().shake(5.6, 0.07).chorus(0.3).hall(2.8, 0.28).level(6.4)));
    v.push(one(|| new("Brass and strings", "Forty violins").alg(2, 6.0).op(1, 1.0, 96.0, SLOW, 1.0, &[(O::DETUNE, 5.0)]).op(2, 1.0, 82.0, SLOW, 3.0, &[]).op(3, 2.0, 86.0, SLOW, 1.0, &[(O::DETUNE, -8.0)]).op(4, 1.0, 74.0, SLOW, 3.0, &[]).op(5, 1.0, 64.0, SLOW, 2.0, &[]).stack(3.0, 0.6, 1.0).usual().shake(5.8, 0.06).fx(1, fx::COPIES, 0.4, 0.5, 0.6, 0.5).hall(2.8, 0.28).level(-0.5)));
    v.push(one(|| new("Brass and strings", "Harmonica tram").alg(18, 4.0).op(1, 1.0, 98.0, LEAD, 2.0, &[(O::TREMOLO, 0.1)]).op(2, 2.0, 76.0, LEAD, 3.0, &[]).op(3, 1.0, 72.0, LIP, 3.0, &[]).op(4, 5.0, 62.0, LEAD, 3.0, &[]).op(5, 2.0, 52.0, HOLD, 3.0, &[]).p(&[(P::TREMOLO, 0.2)]).usual().shake(5.7, 0.05).hall(1.8, 0.2).level(0.9)));

    // ---- Organs ----
    v.push(one(|| new("Organs", "Drawbar corner").alg(32, 4.0).op(1, 0.5, 88.0, ORGAN, 0.0, &[]).op(2, 1.0, 94.0, ORGAN, 0.0, &[]).op(3, 1.5, 84.0, ORGAN, 0.0, &[]).op(4, 2.0, 82.0, ORGAN, 0.0, &[]).op(5, 3.0, 74.0, [99.0, 62.0, 60.0, 80.0, 99.0, 0.0, 0.0, 0.0], 1.0, &[]).op(6, 4.0, 72.0, ORGAN, 0.0, &[]).shake(6.6, 0.05).link(M1, o(6, O::LEVEL), 0.25).link(M2, o(5, O::L3), 0.9).fx(1, fx::COPIES, 0.7, 0.3, 0.3, 0.4).hall(1.6, 0.16).level(7.2)));
    v.push(one(|| new("Organs", "Chapel of zinc").alg(37, 0.0).op(1, 1.0, 88.0, HOLD, 0.0, &[]).op(2, 2.0, 88.0, HOLD, 0.0, &[]).op(3, 4.0, 82.0, HOLD, 0.0, &[]).op(4, 6.0, 74.0, HOLD, 0.0, &[]).op(5, 8.0, 74.0, HOLD, 0.0, &[]).op(6, 1.0, 84.0, HOLD, 0.0, &[(O::DETUNE, 6.0)]).op(7, 12.0, 62.0, HOLD, 0.0, &[]).op(8, 0.5, 84.0, HOLD, 0.0, &[]).link(M1, o(5, O::LEVEL), 0.2).link(M2, P::SPREAD, 0.7).shake(5.0, 0.0).hall(5.0, 0.38).level(10.8)));
    v.push(one(|| new("Organs", "Combo at the pool").alg(5, 3.0).op(1, 1.0, 94.0, ORGAN, 0.0, &[]).op(2, 2.0, 74.0, ORGAN, 0.0, &[]).op(3, 2.0, 88.0, ORGAN, 0.0, &[]).op(4, 4.0, 70.0, ORGAN, 0.0, &[]).op(5, 4.0, 76.0, ORGAN, 0.0, &[]).op(6, 4.0, 66.0, ORGAN, 0.0, &[]).usual().shake(6.2, 0.12).hall(1.5, 0.14).level(0.5)));
    v.push(one(|| new("Organs", "Breathing pipes").alg(16, 4.0).op(1, 1.0, 97.0, [60.0, 60.0, 50.0, 60.0, 99.0, 97.0, 97.0, 0.0], 0.0, &[]).op(2, 1.0, 70.0, HORN, 1.0, &[]).op(3, 4.0, 56.0, HOLD, 1.0, &[]).op(5, 1.0, 60.0, [99.0, 56.0, 40.0, 60.0, 99.0, 60.0, 50.0, 0.0], 1.0, &[(O::WAVE, 23.0)]).usual().shake(4.6, 0.0).hall(4.0, 0.34).level(-2.7)));

    // ---- Pads ----
    v.push(one(|| new("Pads", "Glass horizon").alg(5, 2.0).op(1, 1.0, 95.0, SWELL, 1.0, &[]).op(2, 3.0, 62.0, SWELL, 2.0, &[]).op(3, 1.0, 94.0, SWELL, 1.0, &[(O::DETUNE, 8.0)]).op(4, 7.0, 54.0, SLOW, 2.0, &[]).op(5, 2.0, 82.0, SWELL, 1.0, &[(O::DETUNE, -8.0)]).op(6, 2.0, 64.0, SWELL, 2.0, &[]).lfo(2, "Sine", Hz(0.13), &[]).link(LFO2, o(2, O::LEVEL), 0.12).usual().shake(4.6, 0.03).fx(1, fx::SHIMMER, 0.6, 0.35, 0.6, 0.35).chorus(0.3).hall(3.4, 0.26).level(16.0)));
    v.push(one(|| new("Pads", "Voices under ice").alg(19, 3.0).op(1, 1.0, 95.0, SLOW, 1.0, &[]).op(2, 1.0, 72.0, SLOW, 2.0, &[(O::WAVE, 16.0)]).op(3, 1.0, 58.0, SWELL, 2.0, &[]).op(4, 1.0, 92.0, SLOW, 1.0, &[(O::DETUNE, 9.0)]).op(5, 2.0, 84.0, SLOW, 1.0, &[(O::DETUNE, -9.0)]).op(6, 1.0, 66.0, SWELL, 2.0, &[]).stack(2.0, 0.5, 1.0).usual().shake(5.0, 0.06).hall(4.0, 0.34).level(6.7)));
    v.push(one(|| new("Pads", "Slow satellites").alg(35, 3.0).op(1, 1.0, 94.0, SWELL, 1.0, &[(O::PAN, -0.5)]).op(2, 1.0, 74.0, SWELL, 2.0, &[]).op(3, 1.0, 93.0, SWELL, 1.0, &[(O::DETUNE, 7.0), (O::PAN, 0.5)]).op(4, 2.0, 70.0, SWELL, 2.0, &[]).op(5, 0.5, 88.0, SWELL, 1.0, &[]).op(6, 1.5, 62.0, SWELL, 2.0, &[]).op(7, 3.0, 76.0, SWELL, 1.0, &[]).op(8, 1.0, 66.0, SWELL, 2.0, &[]).lfo(2, "Drift", Hz(0.3), &[]).link(LFO2, o(4, O::LEVEL), 0.15).link(LFO2, o(2, O::LEVEL), -0.12).usual().shake(4.4, 0.0).hall(4.4, 0.34).level(16.1)));
    v.push(one(|| new("Pads", "Copper sunrise").alg(22, 5.0).op(1, 1.0, 94.0, SLOW, 1.0, &[]).op(2, 1.0, 76.0, SWELL, 3.0, &[]).op(3, 1.0, 94.0, SLOW, 1.0, &[(O::DETUNE, 8.0)]).op(4, 0.5, 90.0, SLOW, 1.0, &[(O::DETUNE, -5.0)]).op(5, 2.0, 80.0, SLOW, 1.0, &[]).op(6, 1.0, 76.0, SWELL, 3.0, &[]).f(kind::LOW24, 2600.0, 0.1, 0.2).env(1, 1.5, 2.0, 0.5, 2.0).usual().shake(5.0, 0.03).chorus(0.4).hall(3.0, 0.28).level(7.0)));
    v.push(one(|| new("Pads", "Rust garden").alg(39, 4.0).op(1, 1.0, 94.0, SWELL, 1.0, &[]).op(2, 1.41, 66.0, SWELL, 2.0, &[]).op(3, 3.0, 56.0, SLOW, 2.0, &[]).op(4, 0.5, 60.0, SWELL, 2.0, &[]).op(5, 1.0, 92.0, SWELL, 1.0, &[(O::DETUNE, 9.0)]).op(6, 2.76, 62.0, SWELL, 2.0, &[]).op(7, 1.0, 54.0, SLOW, 2.0, &[]).op(8, 5.4, 48.0, SLOW, 2.0, &[]).usual().shake(4.0, 0.0).hall(4.2, 0.34).level(13.3)));

    // ---- Leads ----
    v.push(one(|| new("Leads", "Solder flute").alg(5, 2.0).op(1, 1.0, 98.0, LEAD, 2.0, &[]).op(2, 1.0, 66.0, LIP, 4.0, &[]).op(3, 2.0, 78.0, LEAD, 2.0, &[]).op(4, 1.0, 58.0, LIP, 4.0, &[]).op(5, 1.0, 56.0, [99.0, 60.0, 45.0, 60.0, 99.0, 66.0, 60.0, 0.0], 3.0, &[(O::WAVE, 23.0)]).solo(2.0, 0.06).usual().shake(5.2, 0.09).link(PRESS, P::BRIGHT, 0.15).echo("1/4", 0.3, 0.2).hall(2.6, 0.24).level(17.2)));
    v.push(one(|| new("Leads", "Neon saw").alg(1, 7.0).op(1, 1.0, 97.0, LEAD, 1.0, &[]).op(2, 1.0, 84.0, HOLD, 2.0, &[]).op(3, 1.0, 96.0, LEAD, 1.0, &[(O::DETUNE, 8.0)]).op(4, 1.0, 80.0, HOLD, 2.0, &[]).op(5, 1.0, 66.0, HOLD, 2.0, &[]).op(6, 1.0, 72.0, HOLD, 2.0, &[]).solo(2.0, 0.05).stack(2.0, 0.4, 0.7).usual().shake(5.7, 0.05).link(PRESS, P::BRIGHT, 0.12).echo("1/8 dot", 0.35, 0.2).hall(1.8, 0.16).level(11.1)));
    v.push(one(|| new("Leads", "Square root").alg(5, 0.0).op(1, 1.0, 98.0, LEAD, 1.0, &[]).op(2, 2.0, 80.0, HOLD, 3.0, &[]).op(3, 1.0, 90.0, LEAD, 1.0, &[(O::DETUNE, 6.0)]).op(4, 2.0, 74.0, LIP, 3.0, &[]).solo(2.0, 0.05).usual().shake(5.5, 0.06).link(PRESS, P::BRIGHT, 0.15).echo("1/8", 0.3, 0.16).hall(1.6, 0.14).level(11.1)));
    v.push(one(|| new("Leads", "Radio opera").alg(7, 3.0).op(1, 1.0, 97.0, LEAD, 2.0, &[(O::WAVE, 16.0)]).op(2, 1.0, 60.0, LIP, 4.0, &[]).op(3, 1.0, 90.0, LEAD, 2.0, &[(O::WAVE, 18.0)]).op(4, 1.0, 56.0, LIP, 4.0, &[]).op(5, 0.5, 48.0, HOLD, 3.0, &[]).solo(2.0, 0.08).usual().shake(5.9, 0.12).link(PRESS, P::BRIGHT, 0.15).echo("1/4", 0.3, 0.16).hall(2.8, 0.26).level(21.5)));
    v.push(one(|| new("Leads", "Wasp in a jar").alg(33, 7.0).op(1, 1.0, 97.0, LEAD, 1.0, &[]).op(2, 1.0, 80.0, LEAD, 3.0, &[]).op(3, 3.0, 70.0, HOLD, 3.0, &[]).op(4, 1.0, 68.0, LIP, 3.0, &[]).op(5, 7.0, 54.0, HOLD, 2.0, &[]).solo(2.0, 0.04).link(M1, P::BRIGHT, 0.3).link(M2, o(3, O::COARSE), 0.2).shake(6.0, 0.05).link(PRESS, o(3, O::LEVEL), 0.12).echo("1/8", 0.3, 0.18).level(9.4)));

    // ---- Plucks ----
    v.push(one(|| new("Plucks", "Kalimba clock").alg(5, 2.0).op(1, 1.0, 98.0, PLUCK, 2.0, &[]).op(2, 5.4, 70.0, SHORT, 5.0, &[]).op(3, 1.0, 84.0, PLUCK, 2.0, &[(O::DETUNE, 5.0)]).op(4, 3.0, 62.0, TICK, 5.0, &[]).op(5, 6.2, 60.0, SHORT, 4.0, &[]).usual().shake(5.0, 0.0).echo("1/8 dot", 0.35, 0.2).hall(2.0, 0.22).level(9.0)));
    v.push(one(|| new("Plucks", "Nylon number five").alg(16, 4.0).op(1, 1.0, 98.0, PLUCK, 2.0, &[]).op(2, 1.0, 74.0, PLUCK, 5.0, &[]).op(3, 3.0, 68.0, SHORT, 5.0, &[]).op(4, 1.0, 58.0, SHORT, 4.0, &[]).op(5, 2.0, 66.0, SHORT, 5.0, &[]).op(6, 9.0, 58.0, TICK, 5.0, &[]).usual().shake(5.0, 0.0).hall(1.8, 0.2).level(6.1)));
    v.push(one(|| new("Plucks", "Silk harp").alg(5, 0.0).op(1, 1.0, 97.0, CHIME, 2.0, &[]).op(2, 2.0, 68.0, PLUCK, 5.0, &[]).op(3, 1.0, 88.0, CHIME, 2.0, &[(O::DETUNE, 6.0)]).op(4, 5.0, 56.0, SHORT, 5.0, &[]).op(5, 2.0, 74.0, PLUCK, 3.0, &[]).op(6, 2.0, 54.0, SHORT, 4.0, &[]).usual().shake(5.0, 0.0).echo("1/4", 0.3, 0.16).hall(3.0, 0.3).level(4.9)));
    v.push(one(|| new("Plucks", "Digital koto").alg(4, 6.0).op(1, 1.0, 97.0, PLUCK, 2.0, &[]).op(2, 1.0, 80.0, PLUCK, 5.0, &[]).op(3, 4.0, 70.0, SHORT, 5.0, &[]).op(4, 1.0, 88.0, PLUCK, 2.0, &[(O::DETUNE, 8.0)]).op(5, 3.0, 76.0, SHORT, 5.0, &[]).op(6, 1.0, 58.0, SHORT, 4.0, &[]).p(&[(P::PITCH_L4, 52.0), (P::PITCH_R1, 70.0)]).usual().shake(5.6, 0.0).hall(2.0, 0.22).level(8.8)));
    v.push(one(|| new("Plucks", "Bouncing pixels").alg(5, 5.0).op(1, 1.0, 97.0, SHORT, 2.0, &[(O::PAN, -0.4)]).op(2, 1.0, 82.0, SHORT, 5.0, &[]).op(3, 2.0, 88.0, SHORT, 2.0, &[(O::PAN, 0.4)]).op(4, 1.0, 78.0, TICK, 5.0, &[]).arp(2.0, "1/16", 2.0, 0.5, &[1.0, 0.6, 0.8, 0.0, 0.9, 0.6], &[0.0]).usual().shake(5.0, 0.0).link(CHANCE, P::BRIGHT, 0.08).echo("1/8 dot", 0.45, 0.28).hall(1.8, 0.16).level(16.1)));
    v.push(one(|| new("Plucks", "Gamelan machine").alg(29, 3.0).op(1, 1.0, 90.0, CHIME, 2.0, &[]).op(2, 2.71, 82.0, CHIME, 2.0, &[]).op(3, 1.0, 92.0, CHIME, 2.0, &[(O::DETUNE, 12.0)]).op(4, 3.46, 74.0, PLUCK, 4.0, &[]).op(5, 5.18, 74.0, PLUCK, 2.0, &[]).op(6, 1.41, 72.0, SHORT, 4.0, &[]).arp(5.0, "1/8", 2.0, 0.9, &[1.0, 0.7, 0.8, 0.7], &[0.0, 0.0, 7.0, 0.0]).usual().shake(5.0, 0.0).hall(3.0, 0.28).level(13.0)));

    // ---- Drums and effects ----
    v.push(one(|| new("Drums and effects", "Log drum").alg(5, 3.0).op(1, 1.0, 99.0, SHORT, 3.0, &[(O::R3, 46.0)]).op(2, 2.3, 76.0, TICK, 5.0, &[]).op(3, 0.5, 90.0, SHORT, 3.0, &[]).op(4, 1.6, 74.0, TICK, 5.0, &[]).op(5, 1.0, 60.0, TICK, 5.0, &[(O::WAVE, 23.0)]).p(&[(P::PITCH_L4, 62.0), (P::PITCH_R1, 72.0)]).usual().shake(5.0, 0.0).hall(1.2, 0.14).level(14.5)));
    v.push(one(|| new("Drums and effects", "Tin factory").alg(18, 7.0).op(1, 1.0, 97.0, SHORT, 3.0, &[]).op(2, 7.13, 86.0, SHORT, 4.0, &[]).op(3, 3.47, 84.0, SHORT, 4.0, &[]).op(4, 11.3, 80.0, TICK, 4.0, &[]).op(5, 5.21, 74.0, SHORT, 4.0, &[]).op(6, 1.0, 70.0, TICK, 4.0, &[]).link(CHANCE, o(2, O::FINE), 0.4).usual().shake(5.0, 0.0).hall(1.6, 0.18).level(12.6)));
    v.push(one(|| new("Drums and effects", "Descending saucers").alg(5, 4.0).op(1, 1.0, 95.0, HOLD, 1.0, &[]).op(2, 1.0, 82.0, HOLD, 2.0, &[]).op(3, 2.0, 86.0, HOLD, 1.0, &[]).op(4, 0.5, 80.0, HOLD, 2.0, &[]).p(&[(P::PITCH_L1, 99.0), (P::PITCH_L2, 40.0), (P::PITCH_L3, 20.0), (P::PITCH_L4, 80.0), (P::PITCH_R1, 60.0), (P::PITCH_R2, 38.0), (P::PITCH_R3, 26.0), (P::PITCH_R4, 40.0)]).lfo(1, "Sine", Hz(7.0), &[]).p(&[(P::VIBRATO, 0.35)]).usual().link(WHEEL, P::VIBRATO, 0.3).echo("1/8", 0.45, 0.28).hall(3.0, 0.28).level(6.6)));
    v.push(one(|| new("Drums and effects", "Broken lighthouse").alg(16, 6.0).op(1, 1.0, 95.0, SWELL, 1.0, &[]).op(2, 1.02, 84.0, SWELL, 2.0, &[]).op(3, 3.33, 74.0, SLOW, 2.0, &[]).op(4, 0.5, 78.0, SWELL, 2.0, &[]).fixed(5, 3.3, 78.0, SLOW, &[]).op(6, 7.7, 60.0, SLOW, 2.0, &[]).lfo(2, "Chance", Beat("1/4"), &[(L::SMOOTH, 0.4)]).link(LFO2, o(3, O::LEVEL), 0.25).link(LFO2, o(2, O::FINE), 0.1).usual().shake(3.0, 0.0).hall(4.6, 0.36).level(12.9)));
    v.push(one(|| new("Drums and effects", "Data stream").alg(38, 5.0).op(1, 1.0, 96.0, HOLD, 1.0, &[]).op(2, 2.0, 74.0, HOLD, 2.0, &[]).op(3, 5.0, 70.0, HOLD, 2.0, &[]).op(4, 9.0, 66.0, HOLD, 2.0, &[]).lfo_steps(2, &[0.1, 0.9, 0.4, 0.7, 0.2, 1.0, 0.5, 0.0], "1/4").lfo(3, "Chance", Beat("1/16"), &[]).link(LFO2, o(2, O::COARSE), 0.25).link(LFO1 + 2, o(3, O::LEVEL), 0.25).link(LFO1 + 2, P::BRIGHT, 0.2).link(M1, P::BRIGHT, 0.3).link(M2, o(4, O::COARSE), 0.3).shake(5.0, 0.0).echo("1/8 dot", 0.4, 0.25).hall(1.8, 0.16).level(1.0)));
    v.push(one(|| new("Drums and effects", "Wind on a mast").alg(5, 0.0).op(1, 1.0, 99.0, SWELL, 1.0, &[(O::WAVE, 23.0)]).op(3, 2.0, 90.0, SWELL, 1.0, &[]).op(4, 2.0, 84.0, SWELL, 1.0, &[(O::WAVE, 23.0)]).f(kind::BAND12, 900.0, 0.45, 0.0).lfo(2, "Drift", Hz(0.6), &[]).link(LFO2, P::HZ, 0.22).link(LFO2, P::LEVEL, 0.08).link(M1, P::HZ, 0.3).link(M2, P::RES, 0.35).shake(4.0, 0.0).hall(3.6, 0.32).level(21.3)));

    // ---- newer ideas with eight operators, filters and movement ----
    v.push(one(|| new("Keys", "Twelve bits left").alg(5, 4.0).op(1, 1.0, 97.0, PIANO, 2.0, &[]).op(2, 7.0, 64.0, TINE, 5.0, &[]).op(3, 1.0, 92.0, PIANO, 2.0, &[(O::DETUNE, 6.0)]).op(4, 1.0, 76.0, PIANO, 5.0, &[]).p(&[(P::GRIT, 0.55)]).f(kind::LOW24, 5200.0, 0.1, 0.0).link(M1, P::BRIGHT, 0.3).link(M2, P::GRIT, 0.4).shake(4.0, 0.05).hall(1.6, 0.16).level(4.7)));
    v.push(one(|| new("Bass", "Reese laboratory").alg(34, 5.0).op(1, 1.0, 96.0, BASS, 1.0, &[(O::DETUNE, -14.0)]).op(2, 1.0, 82.0, HOLD, 2.0, &[]).op(3, 1.0, 66.0, HOLD, 2.0, &[]).op(5, 1.0, 96.0, BASS, 1.0, &[(O::DETUNE, 14.0)]).op(6, 1.0, 82.0, HOLD, 2.0, &[]).op(7, 2.0, 66.0, HOLD, 2.0, &[]).f(kind::NOTCHES, 700.0, 0.4, 0.0).lfo(2, "Triangle", Beat("2 bars"), &[]).link(LFO2, P::HZ, 0.25).p(&[(P::TUNE, -12.0)]).solo(2.0, 0.06).usual().shake(5.0, 0.0).link(WHEEL, P::HZ, 0.3).level(15.1)));
    v.push(one(|| new("Pads", "Filtered weather").alg(35, 6.0).op(1, 1.0, 94.0, SLOW, 1.0, &[]).op(2, 1.0, 82.0, SLOW, 2.0, &[]).op(3, 1.0, 94.0, SLOW, 1.0, &[(O::DETUNE, 10.0)]).op(4, 1.0, 80.0, SLOW, 2.0, &[]).op(5, 0.5, 88.0, SLOW, 1.0, &[]).op(6, 1.0, 76.0, SLOW, 2.0, &[]).f(kind::LADDER, 900.0, 0.35, 0.25).env(1, 1.2, 2.0, 0.4, 2.0).lfo(2, "Sine", Hz(0.1), &[]).link(LFO2, P::HZ, 0.2).link(M1, P::HZ, 0.35).link(M2, P::RES, 0.35).shake(4.8, 0.03).chorus(0.35).hall(3.2, 0.28).level(10.3)));
    v.push(one(|| new("Plucks", "Prism").alg(40, 4.0).op(1, 1.0, 95.0, CHIME, 2.0, &[(O::PAN, -0.5)]).op(2, 2.0, 74.0, PLUCK, 5.0, &[]).op(3, 5.0, 64.0, SHORT, 5.0, &[]).op(4, 1.0, 60.0, SHORT, 4.0, &[]).op(5, 1.0, 95.0, CHIME, 2.0, &[(O::DETUNE, 8.0), (O::PAN, 0.5)]).op(6, 3.0, 72.0, PLUCK, 5.0, &[]).op(7, 7.0, 60.0, SHORT, 5.0, &[]).op(8, 1.0, 58.0, SHORT, 4.0, &[]).env(2, 0.0, 0.3, 0.0, 0.2).link(ENV2, P::BRIGHT, 0.2).link(KEY, P::BRIGHT, -0.12).usual().shake(5.0, 0.0).echo("1/8 dot", 0.45, 0.25).hall(2.6, 0.26).level(3.7)));
    v.push(one(|| new("Leads", "Talking wire").alg(33, 5.0).op(1, 1.0, 97.0, LEAD, 1.0, &[]).op(2, 1.0, 80.0, HOLD, 3.0, &[]).op(3, 2.0, 62.0, HOLD, 3.0, &[]).f(kind::VOWELS, 1000.0, 0.5, 0.0).p(&[(P::MORE, 0.1)]).lfo(2, "Triangle", Beat("1 bar"), &[(L::MODE, 1.0)]).link(LFO2, P::MORE, 0.45).solo(2.0, 0.07).link(M1, P::BRIGHT, 0.3).link(M2, P::HZ, 0.15).shake(5.4, 0.06).link(PRESS, P::MORE, 0.4).echo("1/8", 0.3, 0.18).hall(1.6, 0.14).level(12.2)));
    v.push(one(|| new("Basics", "One sine").op(1, 1.0, 99.0, ORGAN, 2.0, &[]).link(VEL, P::BRIGHT, 0.0).level(-3.5)));
    v.push(one(|| new("Basics", "Two operators").alg(5, 0.0).op(1, 1.0, 99.0, HOLD, 2.0, &[]).op(2, 1.0, 75.0, HOLD, 3.0, &[]).group(op_at(2), &[(O::OUT, 0.0)]).group(op_at(4), &[(O::OUT, 0.0)]).group(op_at(0), &[(O::OUT, 1.0)]).level(0.6)));

    // ---- a square between four of the sounds above ----
    let more = vec![
        one(|| between(new("Between four", "Four rooms, one piano"), &v, ["Sunday tines", "Rubbed glass piano", "Concert upright", "Midnight talk show"]).link(VEL, P::MX, 0.3).link(KEY, P::MY, 0.4).p(&[(P::MX, 0.2), (P::MY, 0.4)]).chorus(0.25).hall(1.8, 0.16).level(0.0)),
        one(|| between(new("Between four", "Weather map"), &v, ["Glass horizon", "Voices under ice", "Slow satellites", "Copper sunrise"]).p(&[(P::MX, 0.5), (P::MY, 0.5)]).lfo(2, "Sine", Hz(0.07), &[]).lfo(3, "Sine", Hz(0.045), &[(L::PHASE, 0.25)]).link(LFO2, P::MX, 0.45).link(LFO2 + 1, P::MY, 0.45).hall(3.4, 0.3).level(0.0)),
        one(|| between(new("Between four", "Shape of a bass"), &v, ["Rubber stamp", "Glue pot", "Chrome python", "Round and deep"]).link(VEL, P::MX, 0.35).level(0.0)),
        one(|| between(new("Between four", "Turning square"), &v, ["Neon saw", "Wasp in a jar", "Square root", "Radio opera"]).p(&[(P::MX, 0.5), (P::MY, 0.5)]).lfo(2, "Sine", Beat("1/2"), &[]).lfo(3, "Sine", Beat("1/2"), &[(L::PHASE, 0.25)]).link(LFO2, P::MX, 0.5).link(LFO2 + 1, P::MY, 0.5).echo("1/8 dot", 0.3, 0.18).hall(1.8, 0.14).level(0.0)),
        one(|| between(new("Between four", "Wood, wire, ice and steel"), &v, ["Wooden rain", "Digital koto", "Icicles", "Steel island"]).link(CHANCE, P::MX, 0.5).link(KEY, P::MY, 0.6).p(&[(P::MX, 0.5), (P::MY, 0.4)]).echo("1/8", 0.25, 0.15).hall(2.2, 0.2).level(0.0)),
        one(|| between(new("Between four", "Bells turn into brass"), &v, ["Temple in the rain", "Royal fanfare", "Tower at noon", "Lone trumpet"]).link(PRESS, P::MX, 0.6).lfo(2, "Triangle", Hz(0.12), &[]).link(LFO2, P::MX, 0.35).p(&[(P::MX, 0.35)]).hall(2.6, 0.22).level(0.0)),
    ];
    v.extend(more);
    v
}
