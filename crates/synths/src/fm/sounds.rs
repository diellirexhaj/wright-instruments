//! The sounds of Opwright. The first macro makes everything brighter, the second one changes the
//! character, the wheel brings vibrato.

use super::bank::{feedback, wire};
use super::morph::{CORNERS, N};
use super::{ALL, CHAIN, ENV1, LAYOUT, LFO1, O, P, op_at};
use crate::kit::chain::{K, fx};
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

/// Knob of an effect; places count from 0.
const fn fx_at(place: usize, k: K) -> usize {
    CHAIN + place * K::N + k as usize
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

/// Ways of short basses: the body falls within a third of a second, the bite much sooner.
const BODY: Way = [99.0, 54.0, 46.0, 62.0, 99.0, 84.0, 0.0, 0.0];
const STUB: Way = [99.0, 60.0, 54.0, 66.0, 99.0, 78.0, 0.0, 0.0];
const TAIL: Way = [99.0, 50.0, 43.0, 60.0, 99.0, 86.0, 0.0, 0.0];
const SNAP: Way = [99.0, 66.0, 58.0, 66.0, 99.0, 66.0, 0.0, 0.0];

/// What many basses have in common. All of them sound an octave below the key.
trait Bass: Sized {
    /// An operator that nothing bends, for the bottom.
    fn floor(self, level: f32, way: Way) -> Self;
    /// One voice, an octave lower: mode 1 begins again with every key, 2 is tied.
    fn low(self, mode: f32, glide: f32) -> Self;
    /// The lows go into the middle.
    fn narrow(self, place: usize, width: f32) -> Self;
}

impl Bass for Sound {
    #[inline(never)]
    fn floor(self, level: f32, way: Way) -> Self {
        self.op(1, 1.0, level, way, 1.0, &[])
    }
    #[inline(never)]
    fn low(self, mode: f32, glide: f32) -> Self {
        self.p(&[(P::TUNE, -12.0)]).solo(mode, glide)
    }
    #[inline(never)]
    fn narrow(self, place: usize, width: f32) -> Self {
        self.fx(place, fx::WIDTH, width, 0.52, 0.5, 1.0)
    }
}

/// Operators that are a little apart and beat against each other above a sine that stands still.
#[rustfmt::skip]
fn reeses(v: &mut Vec<Preset>) {
    use O::DETUNE;
    const R: &str = "Reese basses";
    v.push(one(|| new(R, "Two pairs and a sine").alg(5, 3.0).floor(99.0, ORGAN).op(3, 1.0, 87.0, ORGAN, 1.0, &[(DETUNE, -11.0)]).op(4, 1.0, 82.0, ORGAN, 2.0, &[]).op(5, 1.0, 87.0, ORGAN, 1.0, &[(DETUNE, 12.0)]).op(6, 1.0, 80.0, ORGAN, 2.0, &[]).low(2.0, 0.05).usual().shake(5.0, 0.0).link(WHEEL, P::BRIGHT, 0.2).level(8.2)));
    v.push(one(|| new(R, "Three beside one").alg(22, 6.0).floor(99.0, ORGAN).op(3, 1.0, 88.0, ORGAN, 1.0, &[(DETUNE, -14.0)]).op(4, 1.0, 88.0, ORGAN, 1.0, &[(DETUNE, 9.0)]).op(5, 2.0, 82.0, ORGAN, 1.0, &[(DETUNE, 17.0)]).op(6, 1.0, 82.0, ORGAN, 2.0, &[]).f(kind::LOW24, 1500.0, 0.1, 0.0).low(2.0, 0.05).link(M1, P::HZ, 0.3).link(M2, P::BRIGHT, 0.3).link(WHEEL, P::HZ, 0.25).level(9.2)));
    v.push(one(|| new(R, "Soft saws side by side").alg(32, 0.0).floor(99.0, ORGAN).op(2, 1.0, 79.0, ORGAN, 1.0, &[(O::WAVE, 7.0), (DETUNE, -13.0)]).op(3, 1.0, 79.0, ORGAN, 1.0, &[(O::WAVE, 7.0), (DETUNE, 11.0)]).op(4, 2.0, 84.0, ORGAN, 1.0, &[(O::WAVE, 7.0), (DETUNE, -6.0)]).op(5, 3.0, 78.0, ORGAN, 1.0, &[(O::WAVE, 7.0), (DETUNE, 8.0)]).op(6, 1.0, 80.0, ORGAN, 1.0, &[(O::WAVE, 6.0), (DETUNE, 19.0)])
        .f(kind::LADDER, 2200.0, 0.15, 0.0).low(2.0, 0.05).link(M1, P::HZ, 0.35).link(M2, P::SPREAD, 0.8).link(WHEEL, P::HZ, 0.25).level(14.4)));
    v.push(one(|| new(R, "Folded in a row").alg(1, 5.0).floor(99.0, ORGAN).op(3, 1.0, 92.0, ORGAN, 1.0, &[(DETUNE, 7.0)]).op(4, 1.0, 80.0, ORGAN, 2.0, &[(DETUNE, -8.0)]).op(5, 1.0, 70.0, ORGAN, 2.0, &[(DETUNE, 13.0)]).op(6, 3.0, 58.0, ORGAN, 2.0, &[(DETUNE, 5.0)]).low(2.0, 0.04).usual().shake(5.0, 0.0).link(WHEEL, o(4, O::LEVEL), 0.12).level(5.7)));
    v.push(one(|| new(R, "Notches through steel").alg(5, 5.0).floor(99.0, ORGAN).op(3, 1.0, 83.0, ORGAN, 1.0, &[(DETUNE, -15.0)]).op(4, 2.0, 84.0, ORGAN, 2.0, &[]).op(5, 1.0, 83.0, ORGAN, 1.0, &[(DETUNE, 14.0)]).op(6, 1.0, 84.0, ORGAN, 2.0, &[]).f(kind::NOTCHES, 1200.0, 0.55, 0.0).p(&[(P::MORE, 0.35)]).lfo(2, "Sine", Beat("1/2"), &[]).lfo(3, "Triangle", Beat("2 bars"), &[]).link(LFO2, P::HZ, 0.16).link(LFO2 + 1, P::MORE, 0.1)
        .fx(1, fx::BANDS, 0.5, 0.35, 0.5, 0.8).narrow(2, 0.55).low(2.0, 0.04).link(M1, P::BRIGHT, 0.3).link(M2, P::RES, 0.4).link(WHEEL, P::HZ, 0.3).level(13.1)));
    v.push(one(|| new(R, "Two reeds quarrel").alg(32, 0.0).floor(99.0, ORGAN).op(2, 1.0, 81.0, ORGAN, 1.0, &[(O::WAVE, 22.0), (DETUNE, -10.0)]).op(3, 1.0, 81.0, ORGAN, 1.0, &[(O::WAVE, 22.0), (DETUNE, 9.0)]).op(4, 0.5, 60.0, ORGAN, 1.0, &[(O::WAVE, 26.0)]).f(kind::LADDER, 1200.0, 0.2, 0.0).low(2.0, 0.05).link(M1, P::HZ, 0.3).link(M2, P::SPREAD, 0.8).link(WHEEL, P::HZ, 0.25).level(15.2)));
    v.push(one(|| new(R, "Hoover by numbers").alg(35, 5.0).floor(99.0, ORGAN).op(3, 1.0, 88.0, ORGAN, 1.0, &[(O::WAVE, 7.0), (DETUNE, -17.0)]).op(4, 0.5, 72.0, ORGAN, 2.0, &[]).op(5, 2.0, 88.0, ORGAN, 1.0, &[(O::WAVE, 19.0), (DETUNE, 14.0)]).op(6, 1.0, 74.0, ORGAN, 2.0, &[]).op(7, 2.0, 84.0, ORGAN, 1.0, &[(DETUNE, -8.0)]).op(8, 2.0, 82.0, ORGAN, 2.0, &[]).p(&[(P::PITCH_R1, 62.0), (P::PITCH_L4, 42.0), (P::PITCH_R4, 99.0)])
        .fx(1, fx::COPIES, 0.6, 0.35, 0.3, 0.45).narrow(2, 0.5).low(2.0, 0.07).usual().shake(5.0, 0.0).level(10.7)));
    v.push(one(|| new(R, "Never sits still").alg(3, 5.0).floor(99.0, ORGAN).op(4, 1.0, 94.0, ORGAN, 1.0, &[(DETUNE, 5.0)]).op(5, 1.0, 82.0, ORGAN, 2.0, &[(DETUNE, -10.0)]).op(6, 2.0, 70.0, ORGAN, 2.0, &[(DETUNE, 9.0)]).group(o(1, O::ON), &[(O::OUT, 1.0)]).lfo(2, "Triangle", Hz(0.31), &[]).lfo(3, "Drift", Hz(1.1), &[]).link(LFO2, o(5, O::LEVEL), 0.12).link(LFO2 + 1, o(6, O::LEVEL), 0.18).low(2.0, 0.05).usual().shake(5.0, 0.0).link(WHEEL, P::BRIGHT, 0.2).level(2.3)));
    v.push(one(|| new(R, "Few bits, much dirt").alg(5, 6.0).floor(99.0, ORGAN).op(3, 1.0, 83.0, ORGAN, 1.0, &[(DETUNE, -16.0)]).op(4, 1.0, 84.0, ORGAN, 2.0, &[]).op(5, 1.0, 83.0, ORGAN, 1.0, &[(DETUNE, 15.0)]).op(6, 1.0, 84.0, ORGAN, 2.0, &[]).p(&[(P::GRIT, 0.75)]).f(kind::LOW24, 1900.0, 0.1, 0.0).fx(1, fx::CLIP, 0.35, 0.7, 0.6, 0.7).low(2.0, 0.04).link(M1, P::HZ, 0.3).link(M2, P::BRIGHT, 0.3).link(WHEEL, P::HZ, 0.25).level(2.2)));
    v.push(one(|| new(R, "Tide of operators").alg(22, 5.0).floor(99.0, ORGAN).op(3, 1.0, 83.0, HORN, 1.0, &[(DETUNE, -7.0)]).op(4, 1.0, 82.0, HORN, 1.0, &[(DETUNE, 6.0)]).op(5, 2.0, 80.0, SWELL, 1.0, &[(DETUNE, 4.0)]).op(6, 1.0, 86.0, [46.0, 26.0, 26.0, 40.0, 99.0, 92.0, 90.0, 40.0], 2.0, &[]).lfo(2, "Sine", Beat("4 bars"), &[]).link(LFO2, o(6, O::LEVEL), 0.08).low(2.0, 0.1).usual().shake(5.0, 0.0).hall(2.4, 0.12).narrow(1, 0.55).link(WHEEL, P::BRIGHT, 0.2).level(10.5)));
    v.push(one(|| new(R, "Laboratory, short").alg(5, 6.0).floor(99.0, STUB).op(3, 1.0, 94.0, STUB, 1.0, &[(DETUNE, -23.0)]).op(4, 1.0, 86.0, STUB, 3.0, &[]).op(5, 1.0, 94.0, STUB, 1.0, &[(DETUNE, 24.0)]).op(6, 1.0, 86.0, STUB, 3.0, &[]).group(o(1, O::ON), &[(O::R3, 46.0)]).group(o(3, O::ON), &[(O::R3, 46.0)]).group(o(5, O::ON), &[(O::R3, 46.0)]).low(1.0, 0.0).usual().shake(5.0, 0.0).link(WHEEL, P::BRIGHT, 0.2).hall(0.9, 0.08).level(12.6)));
    v.push(one(|| new(R, "Just beside two").alg(29, 5.0).floor(99.0, ORGAN).op(2, 1.0, 78.0, ORGAN, 1.0, &[(O::WAVE, 7.0)]).op(3, 1.0, 92.0, ORGAN, 1.0, &[]).op(4, 2.0, 82.0, ORGAN, 2.0, &[(DETUNE, 13.0)]).op(5, 1.0, 88.0, ORGAN, 1.0, &[]).op(6, 3.0, 78.0, ORGAN, 2.0, &[(DETUNE, -11.0)]).low(2.0, 0.05).usual().shake(5.0, 0.0).link(WHEEL, P::BRIGHT, 0.2).level(5.4)));
    v.push(one(|| new(R, "Growl on the clock").alg(1, 7.0).floor(99.0, ORGAN).op(3, 1.0, 93.0, ORGAN, 1.0, &[(DETUNE, 10.0)]).op(4, 1.0, 80.0, ORGAN, 2.0, &[(DETUNE, -7.0)]).op(5, 0.5, 72.0, ORGAN, 2.0, &[]).op(6, 1.0, 74.0, ORGAN, 2.0, &[]).lfo(2, "Sine", Beat("1/4 T"), &[(L::MODE, 1.0)]).link(LFO2, o(4, O::LEVEL), 0.17).link(LFO2, o(6, O::LEVEL), 0.1).fx(1, fx::BANDS, 0.6, 0.3, 0.55, 0.85).narrow(2, 0.5).low(2.0, 0.04).usual().shake(5.0, 0.0).link(WHEEL, o(5, O::LEVEL), 0.2).level(9.3)));
    v.push(one(|| new(R, "Pressed to the wall").alg(23, 5.0).floor(98.0, ORGAN).op(2, 1.0, 90.0, ORGAN, 1.0, &[(DETUNE, -12.0)]).op(3, 1.0, 84.0, ORGAN, 2.0, &[(O::WAVE, 7.0)]).op(4, 1.0, 88.0, ORGAN, 1.0, &[(DETUNE, 13.0)]).op(5, 1.498, 82.0, ORGAN, 1.0, &[(DETUNE, 4.0)]).op(6, 1.0, 80.0, ORGAN, 2.0, &[]).f(kind::DIRTY, 1000.0, 0.45, 0.0).p(&[(P::DRIVE, 0.4)]).lfo(2, "Drift", Hz(0.7), &[]).link(LFO2, P::HZ, 0.12)
        .fx(1, fx::CLIP, 0.4, 0.8, 0.6, 0.7).low(2.0, 0.05).link(M1, P::HZ, 0.3).link(M2, P::RES, 0.3).link(WHEEL, P::HZ, 0.25).level(-2.5)));
}

/// Short ones for quick lines. The first macro makes them brighter, the second one bends more.
#[rustfmt::skip]
fn pluck_basses(v: &mut Vec<Preset>) {
    use O::DETUNE;
    const B: &str = "Pluck basses";
    v.push(one(|| new(B, "Slap for a big room").alg(5, 6.0).op(1, 1.0, 99.0, BODY, 2.0, &[]).op(2, 1.0, 92.0, SNAP, 5.0, &[]).op(3, 2.0, 91.0, STUB, 3.0, &[]).op(4, 3.0, 86.0, TICK, 5.0, &[]).low(1.0, 0.0).link(M1, P::BRIGHT, 0.35).link(M2, o(4, O::LEVEL), 0.2).shake(5.0, 0.0).fx(1, fx::CLIP, 0.3, 0.4, 0.7, 0.6).link(WHEEL, P::BRIGHT, 0.2).level(11.0)));
    v.push(one(|| new(B, "Bouncing rubber").alg(5, 0.0).op(1, 1.0, 99.0, BODY, 2.0, &[]).op(2, 1.0, 73.0, STUB, 5.0, &[]).p(&[(P::PITCH_L1, 56.0), (P::PITCH_R2, 82.0), (P::PITCH_L4, 56.0)]).low(1.0, 0.0).link(M1, P::BRIGHT, 0.35).link(M2, o(2, O::COARSE), 0.07).shake(5.0, 0.0).link(WHEEL, P::BRIGHT, 0.2).level(14.7)));
    v.push(one(|| new(B, "Organ from the deep").alg(32, 0.0).op(1, 1.0, 98.0, BODY, 1.0, &[]).op(2, 2.0, 88.0, BODY, 1.0, &[]).op(3, 3.0, 84.0, BODY, 1.0, &[]).op(4, 4.0, 76.0, STUB, 1.0, &[]).op(5, 7.0, 70.0, TICK, 3.0, &[]).low(1.0, 0.0).link(M1, o(3, O::LEVEL), 0.12).link(M2, o(5, O::LEVEL), 0.2).shake(5.0, 0.0).link(WHEEL, o(4, O::LEVEL), 0.15).fx(1, fx::TUBE, 0.25, 0.55, 0.5, 0.7).level(15.1)));
    v.push(one(|| new(B, "Tin whistle bass").alg(1, 3.0).op(1, 1.0, 98.0, BODY, 1.0, &[]).op(3, 1.0, 88.0, STUB, 3.0, &[]).op(4, 3.5, 80.0, SNAP, 5.0, &[]).op(5, 1.4, 66.0, TICK, 4.0, &[]).low(1.0, 0.0).link(M1, P::BRIGHT, 0.35).link(M2, o(5, O::LEVEL), 0.2).shake(5.0, 0.0).link(WHEEL, P::BRIGHT, 0.2).level(10.3)));
    v.push(one(|| new(B, "Knuckle on oak").alg(5, 2.0).op(1, 1.0, 98.0, STUB, 2.0, &[(O::R3, 52.0)]).op(2, 2.0, 70.0, TICK, 5.0, &[]).op(3, 3.9, 84.0, TICK, 4.0, &[(O::WAVE, 27.0)]).op(5, 1.0, 80.0, [99.0, 86.0, 80.0, 80.0, 99.0, 40.0, 0.0, 0.0], 4.0, &[(O::WAVE, 23.0)]).low(1.0, 0.0).link(M1, o(3, O::LEVEL), 0.12).link(M2, o(5, O::LEVEL), 0.3).shake(5.0, 0.0).link(WHEEL, P::BRIGHT, 0.2).level(16.5)));
    v.push(one(|| new(B, "Palm over the bridge").alg(5, 4.0).op(1, 1.0, 99.0, [99.0, 66.0, 60.0, 72.0, 99.0, 80.0, 0.0, 0.0], 2.0, &[]).op(2, 1.0, 78.0, TICK, 6.0, &[]).op(3, 1.0, 86.0, [99.0, 70.0, 64.0, 72.0, 99.0, 70.0, 0.0, 0.0], 2.0, &[(DETUNE, 6.0), (O::WAVE, 32.0)]).f(kind::LOW12, 900.0, 0.1, 0.0).low(1.0, 0.0).link(M1, P::HZ, 0.35).link(M2, P::BRIGHT, 0.4).link(WHEEL, P::HZ, 0.25).level(18.5)));
    v.push(one(|| new(B, "Acid by arithmetic").alg(5, 7.0).op(1, 1.0, 97.0, BODY, 2.0, &[(O::WAVE, 7.0)]).f(kind::DIODE, 230.0, 0.78, 0.48).env(1, 0.0, 0.17, 0.0, 0.05).low(1.0, 0.0).link(VEL, P::BY_ENV, 0.15).link(M1, P::HZ, 0.35).link(M2, P::RES, 0.15).link(WHEEL, P::HZ, 0.35).level(13.5)));
    v.push(one(|| new(B, "Thumb for trap").alg(5, 0.0).op(1, 1.0, 99.0, TAIL, 1.0, &[]).op(3, 2.0, 82.0, SNAP, 4.0, &[]).op(4, 5.0, 74.0, TICK, 5.0, &[]).p(&[(P::PITCH_L1, 60.0), (P::PITCH_R2, 92.0), (P::PITCH_L4, 60.0)]).low(1.0, 0.0).link(M1, P::BRIGHT, 0.35).link(M2, o(4, O::LEVEL), 0.2).shake(5.0, 0.0).fx(1, fx::TUBE, 0.35, 0.6, 0.55, 0.7).link(WHEEL, P::BRIGHT, 0.2).level(9.3)));
    v.push(one(|| new(B, "Highlife line").alg(5, 1.0).op(1, 1.0, 98.0, TAIL, 2.0, &[]).op(2, 3.0, 66.0, SNAP, 5.0, &[]).op(3, 2.0, 84.0, BODY, 3.0, &[(O::WAVE, 32.0)]).op(4, 1.0, 60.0, SNAP, 4.0, &[]).low(0.0, 0.0).link(M1, P::BRIGHT, 0.35).link(M2, o(3, O::LEVEL), 0.12).shake(5.0, 0.0).link(WHEEL, P::BRIGHT, 0.2).hall(0.6, 0.06).level(12.4)));
    v.push(one(|| new(B, "Two step tile").alg(5, 0.0).op(1, 1.0, 97.0, [99.0, 58.0, 47.0, 70.0, 99.0, 86.0, 0.0, 0.0], 2.0, &[(O::WAVE, 6.0)]).op(2, 2.0, 74.0, SNAP, 5.0, &[]).f(kind::LADDER, 420.0, 0.3, 0.3).env(1, 0.0, 0.1, 0.0, 0.05).low(1.0, 0.0).link(M1, P::HZ, 0.35).link(M2, P::RES, 0.35).link(WHEEL, P::HZ, 0.25).level(17.7)));
    v.push(one(|| new(B, "Clicks with a long floor").alg(5, 0.0).op(1, 1.0, 99.0, [99.0, 50.0, 43.0, 60.0, 99.0, 86.0, 0.0, 0.0], 1.0, &[]).op(3, 1.0, 84.0, [99.0, 88.0, 84.0, 84.0, 99.0, 30.0, 0.0, 0.0], 4.0, &[(O::WAVE, 23.0)]).op(5, 13.0, 74.0, [99.0, 88.0, 84.0, 84.0, 99.0, 30.0, 0.0, 0.0], 4.0, &[]).low(1.0, 0.0).link(M1, o(3, O::LEVEL), 0.35).link(M2, o(5, O::LEVEL), 0.14).link(WHEEL, o(3, O::LEVEL), 0.3).level(11.7)));
    v.push(one(|| new(B, "Hop over the fence").alg(5, 3.0).op(1, 1.0, 98.0, BODY, 2.0, &[]).op(2, 1.0, 78.0, SNAP, 5.0, &[]).op(3, 2.0, 95.0, [74.0, 62.0, 56.0, 66.0, 99.0, 78.0, 0.0, 0.0], 2.0, &[]).op(4, 2.0, 80.0, [74.0, 66.0, 60.0, 66.0, 99.0, 70.0, 0.0, 0.0], 4.0, &[]).low(1.0, 0.0).link(M1, P::BRIGHT, 0.35).link(M2, o(3, O::LEVEL), 0.15).shake(5.0, 0.0).link(WHEEL, P::BRIGHT, 0.2).level(13.8)));
    v.push(one(|| new(B, "Pebble in a pond").alg(5, 0.0).op(1, 1.0, 99.0, BODY, 2.0, &[]).op(2, 1.0, 58.0, SNAP, 6.0, &[]).p(&[(P::PITCH_L1, 54.0), (P::PITCH_R2, 90.0), (P::PITCH_L4, 54.0)]).low(1.0, 0.0).link(M1, P::BRIGHT, 0.45).link(M2, o(2, O::LEVEL), 0.25).shake(5.0, 0.0).link(WHEEL, P::BRIGHT, 0.3).level(13.8)));
    v.push(one(|| new(B, "Hot wire").alg(17, 7.0).op(1, 1.0, 98.0, STUB, 2.0, &[]).op(2, 1.0, 82.0, SNAP, 4.0, &[]).op(3, 2.0, 82.0, STUB, 5.0, &[]).op(4, 1.0, 78.0, SNAP, 4.0, &[]).op(5, 3.0, 76.0, SNAP, 4.0, &[]).low(1.0, 0.0).link(M1, P::BRIGHT, 0.35).link(M2, o(3, O::LEVEL), 0.2).shake(5.0, 0.0).fx(1, fx::CLIP, 0.55, 0.85, 0.6, 0.8).link(WHEEL, P::BRIGHT, 0.2).level(9.1)));
    v.push(one(|| new(B, "Answer from the stairwell").alg(5, 3.0).op(1, 1.0, 98.0, STUB, 2.0, &[]).op(2, 1.0, 80.0, SNAP, 5.0, &[]).op(3, 3.0, 78.0, SNAP, 3.0, &[(O::WAVE, 28.0)]).low(1.0, 0.0).link(M1, P::BRIGHT, 0.35).link(M2, o(2, O::LEVEL), 0.2).shake(5.0, 0.0).link(WHEEL, P::BRIGHT, 0.2).echo("1/8 dot", 0.35, 0.12).level(17.3)));
    v.push(one(|| new(B, "Bathroom floor").alg(5, 2.0).op(1, 1.0, 98.0, [99.0, 64.0, 56.0, 68.0, 99.0, 80.0, 0.0, 0.0], 2.0, &[(O::WAVE, 8.0)]).op(2, 3.0, 72.0, TICK, 5.0, &[]).op(3, 1.0, 82.0, SNAP, 3.0, &[(O::WAVE, 6.0), (DETUNE, 5.0)]).low(1.0, 0.0).link(M1, P::BRIGHT, 0.35).link(M2, o(2, O::LEVEL), 0.2).shake(5.0, 0.0).link(WHEEL, P::BRIGHT, 0.2).fx(1, fx::ROOM, 0.28, 0.12, 0.6, 0.24).narrow(2, 0.6).level(18.1)));
    v.push(one(|| new(B, "Anvil under water").alg(18, 4.0).op(1, 1.0, 98.0, BODY, 2.0, &[]).op(2, 2.76, 78.0, SNAP, 4.0, &[]).op(3, 5.4, 70.0, TICK, 5.0, &[]).op(4, 1.41, 70.0, STUB, 4.0, &[]).f(kind::LOW24, 1500.0, 0.2, 0.0).low(1.0, 0.0).link(M1, P::HZ, 0.3).link(M2, P::BRIGHT, 0.35).link(WHEEL, P::HZ, 0.25).level(8.7)));
    v.push(one(|| new(B, "Crushed knuckle").alg(5, 6.0).op(1, 1.0, 97.0, STUB, 2.0, &[(O::WAVE, 20.0)]).op(2, 2.0, 80.0, SNAP, 5.0, &[]).op(3, 1.0, 90.0, BODY, 1.0, &[]).p(&[(P::GRIT, 0.9)]).fx(1, fx::CRUSH, 0.45, 0.25, 0.7, 0.6).low(1.0, 0.0).link(M1, P::BRIGHT, 0.35).link(M2, o(2, O::LEVEL), 0.2).shake(5.0, 0.0).link(WHEEL, P::BRIGHT, 0.2).level(15.4)));
    v.push(one(|| new(B, "Says ow").alg(5, 0.0).op(1, 1.0, 97.0, BODY, 2.0, &[(O::WAVE, 30.0)]).op(3, 1.0, 92.0, BODY, 1.0, &[]).op(5, 1.0, 84.0, SNAP, 3.0, &[(O::WAVE, 31.0)]).f(kind::LADDER12, 380.0, 0.35, 0.3).env(1, 0.015, 0.14, 0.0, 0.05).low(1.0, 0.0).link(M1, P::HZ, 0.3).link(M2, o(5, O::LEVEL), 0.15).link(WHEEL, P::HZ, 0.25).level(15.1)));
    v.push(one(|| new(B, "Koto two floors down").alg(5, 3.0).op(1, 1.0, 97.0, TAIL, 2.0, &[(O::WAVE, 32.0)]).op(2, 1.0, 62.0, SNAP, 5.0, &[]).op(3, 5.0, 74.0, SNAP, 5.0, &[(DETUNE, 9.0)]).op(4, 1.0, 74.0, TICK, 5.0, &[]).low(0.0, 0.0).link(M1, P::BRIGHT, 0.35).link(M2, o(3, O::LEVEL), 0.2).shake(5.0, 0.0).link(WHEEL, P::BRIGHT, 0.2).hall(0.8, 0.08).level(16.6)));
    v.push(one(|| new(B, "Ratios of a bounce").alg(18, 5.0).op(1, 1.0, 98.0, BODY, 2.0, &[]).op(2, 1.0, 84.0, STUB, 4.0, &[]).op(3, 4.0, 74.0, TICK, 5.0, &[]).op(4, 7.0, 68.0, TICK, 5.0, &[]).stack(2.0, 0.35, 0.5).narrow(1, 0.6).low(1.0, 0.0).link(M1, P::BRIGHT, 0.35).link(M2, o(3, O::LEVEL), 0.2).shake(5.0, 0.0).link(WHEEL, P::BRIGHT, 0.2).level(9.3)));
    v.push(one(|| new(B, "Power of three operators").alg(29, 5.0).op(1, 1.0, 97.0, BODY, 2.0, &[]).op(2, 1.498, 88.0, BODY, 2.0, &[(O::WAVE, 7.0)]).op(3, 1.0, 90.0, BODY, 2.0, &[(DETUNE, 6.0)]).op(4, 1.0, 82.0, STUB, 5.0, &[]).op(5, 2.0, 86.0, STUB, 2.0, &[(DETUNE, -7.0)]).op(6, 2.0, 80.0, SNAP, 4.0, &[]).low(1.0, 0.0).link(M1, P::BRIGHT, 0.35).link(M2, o(2, O::LEVEL), 0.12).shake(5.0, 0.0).link(WHEEL, P::BRIGHT, 0.2).fx(1, fx::TUBE, 0.4, 0.5, 0.6, 0.7).level(12.6)));
    v.push(one(|| new(B, "Bright future").alg(22, 6.0).op(1, 1.0, 98.0, BODY, 2.0, &[]).op(3, 2.0, 86.0, STUB, 3.0, &[(DETUNE, -12.0), (O::PAN, -0.6)]).op(4, 2.0, 86.0, STUB, 3.0, &[(DETUNE, 12.0), (O::PAN, 0.6)]).op(5, 4.0, 76.0, SNAP, 3.0, &[]).op(6, 2.0, 86.0, SNAP, 4.0, &[]).low(1.0, 0.0).link(M1, P::BRIGHT, 0.35).link(M2, o(6, O::LEVEL), 0.2).shake(5.0, 0.0).link(WHEEL, P::BRIGHT, 0.2).narrow(1, 0.6).level(15.6)));
    v.push(one(|| new(B, "Glass bead line").alg(5, 0.0).op(1, 1.0, 98.0, BODY, 2.0, &[]).op(2, 7.0, 64.0, TICK, 6.0, &[]).op(3, 4.0, 76.0, STUB, 4.0, &[]).op(4, 11.0, 58.0, TICK, 5.0, &[]).low(1.0, 0.0).link(M1, P::BRIGHT, 0.35).link(M2, o(2, O::LEVEL), 0.2).shake(5.0, 0.0).link(WHEEL, P::BRIGHT, 0.2).echo("1/8", 0.2, 0.06).level(14.5)));
}

/// All other new ones, bank by bank.
#[rustfmt::skip]
fn others(v: &mut Vec<Preset>) {
    use O::DETUNE;
    const RT3: f32 = 1.189;
    const RT5: f32 = 1.498;
    const RT7: f32 = 1.782;

    // ---- Bass ----
    v.push(one(|| new("Bass", "Eight hundred and one").alg(5, 0.0).op(1, 1.0, 99.0, [99.0, 26.0, 22.0, 52.0, 99.0, 94.0, 0.0, 0.0], 1.0, &[]).op(2, 1.0, 40.0, BITE, 3.0, &[]).p(&[(P::PITCH_L1, 68.0), (P::PITCH_R2, 90.0), (P::PITCH_L4, 68.0)]).low(1.0, 0.0).link(M1, o(2, O::LEVEL), 0.4).link(M2, P::FADING, 0.4).shake(5.0, 0.0).link(WHEEL, o(2, O::LEVEL), 0.3).level(6.6)));
    v.push(one(|| new("Bass", "Eight through a torn cone").alg(5, 5.0).op(1, 1.0, 99.0, [99.0, 30.0, 26.0, 60.0, 99.0, 94.0, 0.0, 0.0], 1.0, &[(O::WAVE, 20.0)]).op(2, 1.0, 74.0, TAIL, 3.0, &[]).p(&[(P::PITCH_L1, 64.0), (P::PITCH_R2, 92.0), (P::PITCH_L4, 64.0)]).fx(1, fx::CLIP, 0.55, 0.7, 0.45, 0.85).low(2.0, 0.1).usual().shake(5.0, 0.0).link(WHEEL, P::BRIGHT, 0.2).level(9.6)));
    v.push(one(|| new("Bass", "Only one operator, low").alg(5, 0.0).op(1, 1.0, 99.0, ORGAN, 1.0, &[]).op(2, 1.0, 30.0, ORGAN, 1.0, &[]).low(2.0, 0.05).link(M1, o(2, O::LEVEL), 0.5).link(M2, o(2, O::COARSE), 0.07).shake(5.0, 0.0).link(WHEEL, o(2, O::LEVEL), 0.4).level(9.3)));
    v.push(one(|| new("Bass", "Fingers on nickel").alg(5, 3.0).op(1, 1.0, 98.0, [98.0, 36.0, 26.0, 64.0, 99.0, 90.0, 0.0, 0.0], 2.0, &[]).op(2, 1.0, 76.0, PLUCK, 6.0, &[]).op(3, 2.0, 82.0, PLUCK, 3.0, &[(O::WAVE, 32.0)]).op(4, 5.0, 62.0, TICK, 6.0, &[]).op(5, 1.0, 72.0, TICK, 5.0, &[(O::WAVE, 23.0)]).low(2.0, 0.03).usual().shake(5.0, 0.0).link(WHEEL, P::BRIGHT, 0.2).level(18.0)));

    // ---- Leads ----
    v.push(one(|| new("Leads", "Saxophone by numbers").alg(5, 4.0).op(1, 1.0, 97.0, HORN, 2.0, &[(O::WAVE, 22.0)]).op(2, 1.0, 68.0, LIP, 5.0, &[]).op(3, 1.0, 88.0, HORN, 2.0, &[(DETUNE, 5.0)]).op(4, 2.0, 76.0, LIP, 5.0, &[]).op(5, 1.0, 70.0, HORN, 3.0, &[(O::WAVE, 23.0)]).f(kind::LOW24, 1900.0, 0.2, 0.1).env(1, 0.05, 0.4, 0.4, 0.2).p(&[(P::PITCH_L1, 48.0), (P::PITCH_L4, 48.0), (P::PITCH_R2, 78.0)]).shake(5.1, 0.07).solo(2.0, 0.05).link(PRESS, P::HZ, 0.15)
        .link(M1, P::HZ, 0.3).link(M2, o(5, O::LEVEL), 0.15).fx(1, fx::TUBE, 0.3, 0.65, 0.6, 0.6).hall(1.8, 0.2).level(17.5)));
    v.push(one(|| new("Leads", "Tenor after midnight").alg(18, 4.0).op(1, 1.0, 98.0, [62.0, 44.0, 38.0, 54.0, 99.0, 94.0, 92.0, 0.0], 2.0, &[(O::WAVE, 28.0)]).op(2, 1.0, 74.0, LIP, 5.0, &[]).op(3, 2.0, 68.0, LIP, 4.0, &[]).op(4, 1.0, 62.0, HOLD, 3.0, &[(O::WAVE, 23.0)]).p(&[(P::TUNE, -12.0)]).shake(4.7, 0.09).solo(2.0, 0.08).link(PRESS, P::BRIGHT, 0.2).link(M1, P::BRIGHT, 0.35).link(M2, o(4, O::LEVEL), 0.2).echo("1/4", 0.25, 0.12).hall(2.4, 0.26).level(14.1)));
    v.push(one(|| new("Leads", "Reed on the roof").alg(5, 2.0).op(1, 1.0, 96.0, HORN, 2.0, &[(O::WAVE, 22.0)]).op(2, 2.0, 60.0, LIP, 4.0, &[]).op(3, 3.0, 78.0, HORN, 2.0, &[]).op(4, 1.0, 66.0, LIP, 4.0, &[]).shake(5.9, 0.12).solo(2.0, 0.11).usual().link(PRESS, P::BRIGHT, 0.2).hall(3.4, 0.3).level(20.9)));
    v.push(one(|| new("Leads", "Sine from the coast").alg(5, 0.0).op(1, 2.0, 98.0, LEAD, 1.0, &[]).op(2, 1.0, 62.0, LEAD, 3.0, &[]).op(3, 4.0, 68.0, LEAD, 1.0, &[]).shake(5.7, 0.13).solo(2.0, 0.13).usual().echo("1/8", 0.25, 0.12).hall(1.2, 0.1).level(14.5)));
    v.push(one(|| new("Leads", "Wall of operators").alg(35, 6.0).op(1, 1.0, 92.0, LEAD, 1.0, &[(DETUNE, -16.0), (O::PAN, -0.6)]).op(2, 1.0, 82.0, HOLD, 2.0, &[]).op(3, 1.0, 92.0, LEAD, 1.0, &[(DETUNE, 15.0), (O::PAN, 0.6)]).op(4, 1.0, 82.0, HOLD, 2.0, &[]).op(5, 2.0, 86.0, LEAD, 1.0, &[(DETUNE, 9.0), (O::PAN, -0.4)]).op(6, 2.0, 80.0, HOLD, 2.0, &[]).op(7, 2.0, 86.0, LEAD, 1.0, &[(DETUNE, -10.0), (O::PAN, 0.4)]).op(8, 2.0, 82.0, HOLD, 2.0, &[])
        .stack(3.0, 0.5, 1.0).usual().shake(5.0, 0.0).echo("1/8 dot", 0.35, 0.18).hall(2.6, 0.22).level(8.6)));

    // ---- Keys ----
    v.push(one(|| new("Keys", "Slow jam at two").alg(5, 3.0).op(1, 1.0, 97.0, PIANO, 2.0, &[(DETUNE, 5.0)]).op(2, 1.0, 66.0, PIANO, 6.0, &[]).op(3, 1.0, 94.0, PIANO, 2.0, &[(DETUNE, -5.0)]).op(4, 13.0, 50.0, TINE, 6.0, &[]).op(5, 2.0, 74.0, PIANO, 3.0, &[(O::WAVE, 9.0)]).usual().shake(4.4, 0.0).fx(1, fx::PHASER, 0.28, 0.5, 0.2, 0.4).chorus(0.35).hall(2.0, 0.18).level(4.4)));
    v.push(one(|| new("Keys", "Rain on cassette").alg(5, 4.0).op(1, 1.0, 96.0, PIANO, 2.0, &[]).op(2, 3.0, 62.0, TINE, 5.0, &[]).op(3, 1.0, 90.0, PIANO, 2.0, &[(DETUNE, 14.0)]).op(4, 1.0, 72.0, PIANO, 5.0, &[]).p(&[(P::GRIT, 0.7)]).f(kind::LOW12, 1500.0, 0.0, 0.0).lfo(2, "Drift", Hz(1.5), &[]).lfo(3, "Sine", Hz(0.7), &[]).link(LFO2, P::TUNE, 0.007).link(LFO2 + 1, P::TUNE, 0.004).link(M1, P::HZ, 0.3).link(M2, P::BRIGHT, 0.3).link(WHEEL, P::HZ, 0.25).fx(1, fx::TUBE, 0.3, 0.7, 0.4, 0.7).hall(1.2, 0.12).level(5.1)));
    v.push(one(|| new("Keys", "Grand from a cartridge").alg(35, 3.0).op(1, 1.0, 97.0, PIANO, 2.0, &[(O::WAVE, 9.0)]).op(2, 1.0, 70.0, PIANO, 6.0, &[]).op(3, 1.0, 92.0, PIANO, 2.0, &[(DETUNE, 4.0)]).op(4, 3.0, 66.0, PLUCK, 6.0, &[]).op(5, 1.0, 86.0, PIANO, 2.0, &[(DETUNE, -4.0)]).op(6, 7.0, 58.0, SHORT, 6.0, &[]).op(7, 1.0, 76.0, TICK, 4.0, &[(O::WAVE, 23.0)]).usual().shake(5.0, 0.0).hall(1.8, 0.18).level(6.3)));
    v.push(one(|| new("Keys", "Club organ, percussion on").alg(32, 0.0).op(1, 0.5, 90.0, ORGAN, 0.0, &[]).op(2, 1.0, 96.0, ORGAN, 0.0, &[]).op(3, 1.5, 88.0, ORGAN, 0.0, &[]).op(4, 3.0, 90.0, SHORT, 2.0, &[]).op(5, 6.0, 72.0, TICK, 2.0, &[]).link(M1, o(4, O::LEVEL), 0.12).link(M2, o(1, O::LEVEL), 0.15).shake(6.6, 0.02).fx(1, fx::CLIP, 0.25, 0.3, 0.6, 0.6).hall(1.1, 0.12).level(3.4)));

    // ---- Bells ----
    v.push(one(|| new("Bells", "Van with ice cream").alg(5, 1.0).op(1, 2.0, 96.0, CHIME, 2.0, &[]).op(2, 7.0, 58.0, SHORT, 4.0, &[]).op(3, 4.0, 82.0, CHIME, 2.0, &[(DETUNE, 8.0)]).op(4, 2.0, 56.0, SHORT, 4.0, &[]).lfo(2, "Drift", Hz(3.0), &[]).link(LFO2, P::TUNE, 0.006).p(&[(P::GRIT, 0.45)]).usual().shake(5.0, 0.0).hall(1.2, 0.14).level(8.2)));
    v.push(one(|| new("Bells", "Hard bell for a dark beat").alg(5, 5.0).op(1, 1.0, 97.0, CHIME, 2.0, &[]).op(2, 5.19, 76.0, CHIME, 3.0, &[]).op(3, 1.0, 86.0, SHORT, 2.0, &[(DETUNE, 9.0)]).op(4, 11.3, 70.0, SHORT, 3.0, &[]).usual().shake(5.0, 0.0).fx(1, fx::TUBE, 0.35, 0.6, 0.6, 0.6).echo("1/8 dot", 0.3, 0.12).hall(2.0, 0.2).level(6.5)));
    v.push(one(|| new("Bells", "Gong without a mountain").alg(16, 5.0).op(1, 1.0, 97.0, [70.0, 26.0, 16.0, 30.0, 99.0, 92.0, 0.0, 0.0], 1.0, &[]).op(2, 1.41, 78.0, [46.0, 26.0, 18.0, 30.0, 99.0, 86.0, 0.0, 0.0], 3.0, &[]).op(3, 2.73, 72.0, [54.0, 30.0, 18.0, 30.0, 99.0, 84.0, 0.0, 0.0], 3.0, &[]).op(4, 0.5, 70.0, BELL, 2.0, &[]).op(5, 3.6, 66.0, BELL, 3.0, &[]).p(&[(P::TUNE, -12.0)]).usual().shake(5.0, 0.0).hall(5.4, 0.34).level(-1.5)));
    v.push(one(|| new("Bells", "Bamboo and glass").alg(29, 2.0).op(1, 2.0, 95.0, SHORT, 3.0, &[(O::WAVE, 27.0)]).op(2, 5.0, 74.0, CHIME, 3.0, &[]).op(3, 2.0, 88.0, CHIME, 2.0, &[(DETUNE, 6.0)]).op(4, 3.01, 66.0, SHORT, 4.0, &[]).op(5, 8.0, 68.0, TICK, 4.0, &[]).op(6, 5.0, 60.0, TICK, 4.0, &[]).usual().shake(5.0, 0.0).echo("1/8", 0.35, 0.18).hall(2.6, 0.26).level(14.4)));

    // ---- Plucks ----
    v.push(one(|| new("Plucks", "Steel drum on the beach").alg(5, 2.0).op(1, 1.0, 96.0, PLUCK, 2.0, &[]).op(2, 2.0, 74.0, SHORT, 4.0, &[(DETUNE, 11.0)]).op(3, 2.0, 88.0, PLUCK, 2.0, &[(DETUNE, 7.0)]).op(4, 1.0, 70.0, SHORT, 4.0, &[]).op(5, 4.02, 72.0, SHORT, 3.0, &[]).usual().shake(6.2, 0.02).hall(1.5, 0.16).level(11.3)));
    v.push(one(|| new("Plucks", "Numbers in trance").alg(22, 6.0).op(1, 1.0, 88.0, PLUCK, 2.0, &[]).op(3, 1.0, 92.0, PLUCK, 2.0, &[(DETUNE, -11.0), (O::PAN, -0.6)]).op(4, 1.0, 92.0, PLUCK, 2.0, &[(DETUNE, 11.0), (O::PAN, 0.6)]).op(5, 2.0, 82.0, SHORT, 2.0, &[]).op(6, 1.0, 86.0, SHORT, 4.0, &[]).usual().shake(5.0, 0.0).link(WHEEL, P::BRIGHT, 0.2).echo("1/8 dot", 0.5, 0.3).hall(2.4, 0.2).level(13.1)));
    v.push(one(|| new("Plucks", "Harp made of numbers").alg(5, 1.0).op(1, 1.0, 97.0, CHIME, 3.0, &[(O::WAVE, 32.0)]).op(2, 1.0, 54.0, SHORT, 5.0, &[]).op(3, 2.0, 80.0, PLUCK, 3.0, &[(DETUNE, 4.0)]).op(4, 5.0, 50.0, TICK, 6.0, &[]).link(KEY, P::FASTER, 0.12).usual().shake(5.0, 0.0).hall(3.2, 0.3).level(10.1)));
    v.push(one(|| new("Plucks", "Hook in the dark").alg(5, 0.0).op(1, 1.0, 97.0, PLUCK, 2.0, &[]).op(2, 3.0, 70.0, SHORT, 5.0, &[]).op(3, 0.5, 80.0, PLUCK, 2.0, &[]).op(4, 1.41, 62.0, SHORT, 4.0, &[]).f(kind::LOW24, 1500.0, 0.15, 0.0).link(M1, P::HZ, 0.3).link(M2, P::BRIGHT, 0.35).link(WHEEL, P::HZ, 0.25).echo("1/4", 0.3, 0.14).hall(2.2, 0.22).level(11.3)));

    // ---- Pads ----
    v.push(one(|| new("Pads", "Six slow sines").alg(32, 0.0).op(1, 1.0, 90.0, SWELL, 1.0, &[(DETUNE, 4.0)]).op(2, 2.0, 84.0, SLOW, 1.0, &[(DETUNE, -6.0), (O::PAN, -0.6)]).op(3, 3.0, 78.0, SWELL, 1.0, &[(DETUNE, 5.0), (O::PAN, 0.6)]).op(4, 4.0, 72.0, SLOW, 1.0, &[(DETUNE, 9.0), (O::PAN, -0.8)]).op(5, 6.0, 66.0, SWELL, 1.0, &[(O::PAN, 0.8)]).op(6, 0.5, 84.0, SLOW, 1.0, &[]).lfo(2, "Sine", Hz(0.17), &[]).lfo(3, "Sine", Hz(0.11), &[]).link(LFO2, o(4, O::LEVEL), 0.15).link(LFO2 + 1, o(3, O::LEVEL), 0.15)
        .link(M1, o(5, O::LEVEL), 0.2).link(M2, P::SPREAD, 0.8).shake(4.6, 0.02).chorus(0.4).hall(4.2, 0.36).level(14.3)));
    v.push(one(|| new("Pads", "Metal weather").alg(5, 5.0).op(1, 1.0, 92.0, SLOW, 1.0, &[]).op(2, 1.41, 72.0, SWELL, 2.0, &[]).op(3, 1.0, 90.0, SLOW, 1.0, &[(DETUNE, 12.0)]).op(4, 3.52, 68.0, SWELL, 2.0, &[]).op(5, 2.0, 80.0, SWELL, 1.0, &[]).op(6, 0.5, 70.0, SLOW, 2.0, &[]).stack(2.0, 0.4, 1.0).lfo(2, "Drift", Hz(0.3), &[]).link(LFO2, o(2, O::LEVEL), 0.14).link(LFO2, o(4, O::LEVEL), -0.12).usual().shake(4.6, 0.0).hall(4.6, 0.38).level(8.7)));
    v.push(one(|| new("Pads", "Morning in parallel").alg(24, 5.0).op(1, 1.0, 88.0, SLOW, 1.0, &[(O::WAVE, 8.0)]).op(2, 1.5, 80.0, SWELL, 1.0, &[(DETUNE, 5.0)]).op(3, 1.0, 88.0, SLOW, 1.0, &[(DETUNE, -9.0), (O::PAN, -0.5)]).op(4, 1.0, 88.0, SLOW, 1.0, &[(DETUNE, 9.0), (O::PAN, 0.5)]).op(5, 2.0, 80.0, SLOW, 1.0, &[]).op(6, 1.0, 72.0, SWELL, 2.0, &[]).f(kind::LADDER, 700.0, 0.15, 0.2).env(1, 1.6, 2.5, 0.5, 2.0).link(M1, P::HZ, 0.35).link(M2, P::BRIGHT, 0.3).link(WHEEL, P::HZ, 0.3).chorus(0.35).hall(3.0, 0.28).level(15.1)));

    // ---- Brass and strings ----
    v.push(one(|| new("Brass and strings", "Strings by addition").alg(24, 5.0).op(1, 1.0, 88.0, SLOW, 2.0, &[(O::WAVE, 7.0), (DETUNE, -8.0), (O::PAN, -0.5)]).op(2, 1.0, 88.0, SLOW, 2.0, &[(O::WAVE, 7.0), (DETUNE, 7.0), (O::PAN, 0.5)]).op(3, 1.0, 84.0, SLOW, 2.0, &[(DETUNE, 13.0)]).op(4, 2.0, 80.0, SLOW, 2.0, &[(DETUNE, -5.0)]).op(5, 2.0, 74.0, SLOW, 2.0, &[(DETUNE, 9.0)]).op(6, 1.0, 82.0, SLOW, 3.0, &[]).stack(2.0, 0.36, 0.9).f(kind::LOW12, 4500.0, 0.0, 0.0).usual().shake(5.4, 0.03).link(WHEEL, P::HZ, 0.2).hall(2.6, 0.28).level(12.6)));
    v.push(one(|| new("Brass and strings", "Short brass, bright").alg(22, 6.0).op(1, 1.0, 96.0, [84.0, 56.0, 40.0, 60.0, 99.0, 84.0, 0.0, 0.0], 2.0, &[]).op(2, 1.0, 80.0, [70.0, 56.0, 40.0, 60.0, 99.0, 76.0, 0.0, 0.0], 4.0, &[]).op(3, 1.0, 92.0, [84.0, 56.0, 40.0, 60.0, 99.0, 84.0, 0.0, 0.0], 2.0, &[(DETUNE, 9.0)]).op(4, 0.5, 90.0, [84.0, 56.0, 40.0, 60.0, 99.0, 84.0, 0.0, 0.0], 2.0, &[(DETUNE, -6.0)]).op(6, 1.0, 84.0, [70.0, 56.0, 40.0, 60.0, 99.0, 76.0, 0.0, 0.0], 4.0, &[]).p(&[(P::PITCH_L1, 48.0), (P::PITCH_L4, 48.0), (P::PITCH_R2, 85.0)]).usual().shake(5.0, 0.0).hall(1.4, 0.18).level(14.4)));

    // ---- Voices ----
    v.push(one(|| new("Voices", "Choir of operators").alg(32, 0.0).op(1, 1.0, 90.0, SLOW, 1.0, &[(O::WAVE, 30.0), (DETUNE, -9.0), (O::PAN, -0.6)]).op(2, 1.0, 90.0, SLOW, 1.0, &[(O::WAVE, 30.0), (DETUNE, 8.0), (O::PAN, 0.6)]).op(3, 2.0, 80.0, SWELL, 1.0, &[(O::WAVE, 30.0), (DETUNE, 4.0)]).op(4, 0.5, 86.0, SLOW, 1.0, &[(O::WAVE, 30.0), (DETUNE, -3.0)]).op(5, 1.0, 64.0, SLOW, 1.0, &[(O::WAVE, 23.0)]).stack(3.0, 0.42, 1.0).f(kind::LOW12, 2800.0, 0.0, 0.0).link(M1, P::HZ, 0.3).link(M2, o(5, O::LEVEL), 0.2).shake(4.9, 0.03).hall(3.6, 0.36).level(17.6)));
    v.push(one(|| new("Voices", "Girls in the stairwell").alg(32, 0.0).op(1, 1.0, 88.0, HORN, 1.0, &[(O::WAVE, 31.0), (DETUNE, -6.0), (O::PAN, -0.5)]).op(2, 2.0, 88.0, HORN, 1.0, &[(O::WAVE, 30.0), (DETUNE, 6.0), (O::PAN, 0.5)]).op(3, 2.0, 80.0, SLOW, 1.0, &[(O::WAVE, 31.0), (DETUNE, 10.0)]).stack(2.0, 0.36, 1.0).link(M1, o(1, O::LEVEL), 0.12).link(M2, P::SPREAD, 0.8).shake(5.6, 0.05).hall(4.6, 0.42).level(19.3)));
    v.push(one(|| new("Voices", "One singer, no words").alg(5, 0.0).op(1, 1.0, 94.0, HORN, 2.0, &[(O::WAVE, 30.0)]).op(3, 1.0, 82.0, SLOW, 2.0, &[(O::WAVE, 31.0)]).op(5, 1.0, 62.0, HORN, 2.0, &[(O::WAVE, 23.0)]).f(kind::VOWELS, 1050.0, 0.3, 0.0).p(&[(P::MORE, 0.65)]).lfo(2, "Triangle", Beat("1 bar"), &[(L::MODE, 1.0)]).link(LFO2, P::MORE, 0.25).shake(5.3, 0.1).solo(2.0, 0.1).link(M1, P::MORE, -0.5).link(M2, P::RES, 0.35).link(PRESS, P::MORE, -0.3).echo("1/4", 0.25, 0.12).hall(2.8, 0.3).level(24.0)));
    v.push(one(|| new("Voices", "Cut from a radio").alg(5, 3.0).op(1, 1.0, 95.0, [96.0, 58.0, 46.0, 66.0, 99.0, 84.0, 60.0, 0.0], 2.0, &[(O::WAVE, 31.0)]).op(2, 1.0, 60.0, SHORT, 3.0, &[]).op(3, 1.0, 88.0, BITE, 2.0, &[(O::WAVE, 30.0), (DETUNE, 12.0)]).p(&[(P::GRIT, 0.6), (P::PITCH_L1, 46.0), (P::PITCH_L4, 46.0), (P::PITCH_R2, 74.0)]).f(kind::BAND12, 1300.0, 0.2, 0.0).link(M1, P::HZ, 0.2).link(M2, P::GRIT, 0.3).link(WHEEL, P::HZ, 0.25).echo("1/8 dot", 0.3, 0.16).hall(1.4, 0.16).level(19.9)));

    // ---- Chords and stabs ----
    v.push(one(|| new("Chords and stabs", "Minor ninth, electric").alg(35, 3.0).op(1, 1.0, 92.0, PIANO, 2.0, &[]).op(2, 1.0, 66.0, PIANO, 5.0, &[]).op(3, RT3, 90.0, PIANO, 2.0, &[(O::PAN, -0.4)]).op(4, RT3, 66.0, PIANO, 5.0, &[]).op(5, RT7, 88.0, PIANO, 2.0, &[(O::PAN, 0.4)]).op(6, RT7, 64.0, PIANO, 5.0, &[]).op(7, 2.245, 86.0, PIANO, 2.0, &[]).op(8, 2.245, 62.0, TINE, 5.0, &[]).usual().shake(5.0, 0.0).chorus(0.35).hall(1.8, 0.18).level(7.7)));
    v.push(one(|| new("Chords and stabs", "Stab for the basement").alg(5, 6.0).op(1, 1.0, 95.0, SHORT, 2.0, &[(O::R3, 44.0)]).op(2, 1.0, 84.0, SHORT, 5.0, &[]).op(3, RT3, 94.0, SHORT, 2.0, &[(O::R3, 44.0)]).op(4, RT3, 82.0, SHORT, 5.0, &[]).op(5, RT5, 94.0, SHORT, 2.0, &[(O::R3, 44.0)]).op(6, RT5, 80.0, SHORT, 5.0, &[]).usual().shake(5.0, 0.0).link(WHEEL, P::BRIGHT, 0.2).echo("1/8 dot", 0.42, 0.22).hall(1.6, 0.16).level(13.8)));
    v.push(one(|| new("Chords and stabs", "Garage organ chord").alg(32, 0.0).op(1, 1.0, 92.0, PLUCK, 1.0, &[(O::WAVE, 29.0)]).op(2, RT3, 90.0, PLUCK, 1.0, &[(O::WAVE, 29.0)]).op(3, RT5, 90.0, PLUCK, 1.0, &[(O::WAVE, 29.0)]).op(4, RT7, 88.0, PLUCK, 1.0, &[(O::WAVE, 29.0)]).op(5, 6.0, 70.0, TICK, 3.0, &[]).f(kind::LOW24, 2400.0, 0.1, 0.0).link(M1, P::HZ, 0.3).link(M2, o(5, O::LEVEL), 0.2).link(WHEEL, P::HZ, 0.25).chorus(0.25).hall(1.0, 0.14).level(16.8)));
    v.push(one(|| new("Chords and stabs", "Suspended in fog").alg(35, 4.0).op(1, 1.0, 88.0, SLOW, 1.0, &[]).op(2, 1.0, 72.0, SWELL, 2.0, &[]).op(3, 1.335, 86.0, SLOW, 1.0, &[(O::PAN, -0.5)]).op(4, 1.335, 70.0, SWELL, 2.0, &[]).op(5, RT5, 86.0, SWELL, 1.0, &[(O::PAN, 0.5)]).op(6, RT5, 70.0, SLOW, 2.0, &[]).op(7, 2.0, 80.0, SWELL, 1.0, &[]).op(8, 2.0, 74.0, SLOW, 2.0, &[]).stack(2.0, 0.36, 1.0).usual().shake(4.6, 0.02).hall(4.0, 0.36).level(13.7)));

    // ---- Sequences ----
    v.push(one(|| new("Sequences", "Machine counts to eight").alg(5, 5.0).op(1, 1.0, 98.0, STUB, 2.0, &[]).op(2, 1.0, 82.0, SNAP, 5.0, &[]).op(3, 2.0, 80.0, SNAP, 4.0, &[]).lfo(2, "Triangle", Beat("4 bars"), &[]).link(LFO2, P::BRIGHT, 0.2).low(1.0, 0.0).arp(8.0, "1/16", 1.0, 0.6, &[1.0, 0.5, 0.7, 0.5, 0.9, 0.5, 0.8, 0.6], &[0.0, 0.0, 12.0, 0.0, 0.0, 3.0, 0.0, -2.0]).usual().link(WHEEL, P::BRIGHT, 0.25).echo("1/8 dot", 0.3, 0.1).level(15.8)));
    v.push(one(|| new("Sequences", "Marbles down the stairs").alg(5, 1.0).op(1, 1.0, 96.0, SHORT, 3.0, &[(O::WAVE, 27.0)]).op(2, 4.0, 60.0, TICK, 5.0, &[]).op(3, 3.0, 78.0, SHORT, 3.0, &[]).arp(1.0, "1/16 T", 3.0, 0.7, &[1.0, 0.6, 0.8, 0.0, 0.7], &[0.0]).usual().shake(5.0, 0.0).echo("1/8", 0.4, 0.24).hall(2.2, 0.24).level(19.0)));
    v.push(one(|| new("Sequences", "Glass clock at dawn").alg(5, 0.0).op(1, 2.0, 95.0, CHIME, 2.0, &[]).op(2, 3.5, 64.0, SHORT, 5.0, &[]).op(3, 1.0, 80.0, CHIME, 2.0, &[(DETUNE, 6.0)]).arp(2.0, "1/8 T", 2.0, 0.9, &[1.0, 0.7, 0.8, 0.6], &[0.0, 7.0, 0.0, 12.0]).usual().shake(5.0, 0.0).echo("1/4", 0.45, 0.24).hall(3.6, 0.32).level(9.7)));

    // ---- Drums and effects ----
    v.push(one(|| new("Drums and effects", "Kick from one sine").alg(5, 0.0).op(1, 1.0, 99.0, [99.0, 62.0, 52.0, 66.0, 99.0, 82.0, 0.0, 0.0], 2.0, &[]).op(3, 1.0, 74.0, [99.0, 90.0, 88.0, 88.0, 99.0, 20.0, 0.0, 0.0], 3.0, &[(O::WAVE, 23.0)]).p(&[(P::PITCH_L1, 84.0), (P::PITCH_R2, 88.0), (P::PITCH_L4, 84.0)]).low(1.0, 0.0).link(M1, o(3, O::LEVEL), 0.4).link(M2, o(1, O::R3), -0.15).link(WHEEL, P::TUNE, 0.1).fx(1, fx::CLIP, 0.35, 0.5, 0.6, 0.8).level(13.9)));
    v.push(one(|| new("Drums and effects", "Snare in a kitchen").alg(5, 6.0).op(1, 1.0, 94.0, SHORT, 3.0, &[(O::R3, 62.0)]).op(2, 1.6, 78.0, TICK, 5.0, &[]).op(3, 1.0, 95.0, [99.0, 64.0, 58.0, 66.0, 99.0, 78.0, 0.0, 0.0], 3.0, &[(O::WAVE, 23.0)]).op(5, 3.3, 80.0, TICK, 3.0, &[]).op(6, 7.1, 82.0, TICK, 3.0, &[]).link(M1, o(3, O::LEVEL), 0.06).link(M2, o(5, O::LEVEL), 0.12).link(WHEEL, P::TUNE, 0.12).fx(1, fx::CLIP, 0.35, 0.5, 0.75, 0.7).fx(2, fx::ROOM, 0.3, 0.15, 0.6, 0.2).level(19.2)));
    v.push(one(|| new("Drums and effects", "Cowbell with a grudge").alg(5, 4.0).op(1, 2.0, 95.0, SHORT, 2.0, &[(O::WAVE, 6.0), (O::R3, 44.0)]).op(3, 2.98, 93.0, SHORT, 2.0, &[(O::WAVE, 6.0), (O::R3, 46.0)]).op(5, 8.1, 74.0, TICK, 3.0, &[]).f(kind::BAND12, 1700.0, 0.3, 0.0).link(M1, P::HZ, 0.2).link(M2, o(5, O::LEVEL), 0.2).link(WHEEL, P::HZ, 0.2).fx(1, fx::CLIP, 0.4, 0.5, 0.7, 0.7).level(19.3)));
    v.push(one(|| new("Drums and effects", "Climbing numbers").alg(35, 6.0).op(1, 1.0, 90.0, HORN, 1.0, &[(DETUNE, -12.0), (O::PAN, -0.6)]).op(2, 1.0, 84.0, [12.0, 30.0, 30.0, 50.0, 99.0, 99.0, 99.0, 30.0], 1.0, &[]).op(3, 1.0, 90.0, HORN, 1.0, &[(DETUNE, 12.0), (O::PAN, 0.6)]).op(4, 2.0, 82.0, [12.0, 30.0, 30.0, 50.0, 99.0, 99.0, 99.0, 30.0], 1.0, &[]).env(2, 8.0, 0.1, 1.0, 0.5).link(ENV2, P::TUNE, 0.25).link(M1, P::TUNE, 0.12).link(M2, P::SPREAD, 0.8).shake(5.0, 0.0).hall(3.0, 0.25).level(10.9)));
}

/// The bell of an old drum machine, two squares almost a fifth apart, as an instrument.
#[rustfmt::skip]
fn cowbells(v: &mut Vec<Preset>) {
    const C: &str = "Cowbells";
    /// 800 to 540 Hz.
    const FIFTH: f32 = 1.481;
    const CLANG: Way = [99.0, 60.0, 42.0, 62.0, 99.0, 82.0, 0.0, 0.0];
    v.push(one(|| new(C, "Cowbell, one line").alg(5, 0.0).op(1, 1.0, 97.0, CLANG, 1.0, &[(O::WAVE, 6.0)]).op(3, FIFTH, 95.0, CLANG, 1.0, &[(O::WAVE, 6.0)]).f(kind::BAND12, 1900.0, 0.25, 0.0).p(&[(P::BY_KEY, 0.5)]).solo(1.0, 0.0).link(M1, P::HZ, 0.2).link(M2, o(3, O::FINE), 0.12).link(WHEEL, P::HZ, 0.2).fx(1, fx::CLIP, 0.45, 0.6, 0.7, 0.8).hall(0.9, 0.1).level(19.7)));
    v.push(one(|| new(C, "Cowbell, torn").alg(5, 4.0).op(1, 1.0, 97.0, CLANG, 1.0, &[(O::WAVE, 19.0)]).op(2, 1.0, 66.0, SNAP, 2.0, &[]).op(3, FIFTH, 95.0, CLANG, 1.0, &[(O::WAVE, 19.0)]).op(5, 0.5, 86.0, CLANG, 1.0, &[]).f(kind::DIRTY, 3200.0, 0.4, 0.0).p(&[(P::DRIVE, 0.5), (P::GRIT, 0.4)]).solo(1.0, 0.0).link(M1, P::HZ, -0.3).link(M2, fx_at(0, K::ONE), 0.2).link(WHEEL, P::BRIGHT, 0.3).fx(1, fx::CLIP, 0.8, 1.0, 0.6, 1.0).fx(2, fx::CRUSH, 0.35, 0.2, 0.7, 0.5).level(10.9)));
    v.push(one(|| new(C, "Cowbell chords").alg(35, 0.0).op(1, 1.0, 92.0, CLANG, 1.0, &[(O::WAVE, 6.0), (O::PAN, -0.4)]).op(3, FIFTH, 90.0, CLANG, 1.0, &[(O::WAVE, 6.0), (O::PAN, 0.4)]).op(5, 1.189, 88.0, CLANG, 1.0, &[(O::WAVE, 6.0), (O::PAN, 0.2)]).op(7, 1.761, 86.0, CLANG, 1.0, &[(O::WAVE, 6.0), (O::PAN, -0.2)]).f(kind::BAND12, 1600.0, 0.15, 0.0).p(&[(P::BY_KEY, 0.4)]).link(M1, P::HZ, 0.2).link(M2, o(5, O::LEVEL), -0.5).link(WHEEL, P::HZ, 0.2)
        .fx(1, fx::TUBE, 0.35, 0.5, 0.65, 0.7).echo("1/8 dot", 0.3, 0.16).hall(1.6, 0.18).level(22.0)));
    v.push(one(|| new(C, "Cowbell with a glide").alg(5, 0.0).op(1, 1.0, 97.0, [99.0, 52.0, 34.0, 60.0, 99.0, 90.0, 50.0, 0.0], 1.0, &[(O::WAVE, 6.0)]).op(3, FIFTH, 95.0, [99.0, 52.0, 34.0, 60.0, 99.0, 88.0, 40.0, 0.0], 1.0, &[(O::WAVE, 6.0)]).f(kind::LADDER, 2200.0, 0.35, 0.18).env(1, 0.0, 0.14, 0.1, 0.1).solo(2.0, 0.12).shake(5.5, 0.0).link(M1, P::HZ, 0.3).link(M2, P::RES, 0.35).fx(1, fx::CLIP, 0.55, 0.7, 0.65, 0.85).echo("1/8", 0.25, 0.12).hall(1.0, 0.1).level(12.6)));
    v.push(one(|| new(C, "Cowbell from a cassette").alg(5, 0.0).op(1, 1.0, 96.0, CLANG, 2.0, &[(O::WAVE, 6.0)]).op(3, FIFTH, 93.0, CLANG, 2.0, &[(O::WAVE, 6.0), (O::DETUNE, 9.0)]).op(5, 1.0, 58.0, CLANG, 1.0, &[(O::WAVE, 23.0)]).f(kind::LOW24, 1700.0, 0.1, 0.0).p(&[(P::GRIT, 0.6), (P::TUNE, -12.0)]).lfo(2, "Drift", Hz(1.8), &[]).lfo(3, "Sine", Hz(0.6), &[]).link(LFO2, P::TUNE, 0.008).link(LFO2 + 1, P::TUNE, 0.004).solo(1.0, 0.0).link(M1, P::HZ, 0.3).link(M2, o(5, O::LEVEL), 0.25).link(WHEEL, P::HZ, 0.25)
        .fx(1, fx::TUBE, 0.5, 0.7, 0.4, 0.9).hall(1.3, 0.14).level(14.6)));
    v.push(one(|| new(C, "Cowbell and its octave").alg(35, 0.0).op(1, 1.0, 94.0, CLANG, 1.0, &[(O::WAVE, 6.0)]).op(3, FIFTH, 92.0, CLANG, 1.0, &[(O::WAVE, 6.0)]).op(5, 2.0, 88.0, STUB, 1.0, &[(O::WAVE, 6.0), (O::PAN, -0.6)]).op(7, 2.962, 86.0, STUB, 1.0, &[(O::WAVE, 6.0), (O::PAN, 0.6)]).f(kind::HIGH12, 420.0, 0.1, 0.0).p(&[(P::BY_KEY, 0.8)]).solo(1.0, 0.0).link(M1, o(5, O::LEVEL), 0.12).link(M2, o(7, O::LEVEL), -0.5).link(WHEEL, P::HZ, 0.25)
        .fx(1, fx::CLIP, 0.5, 0.5, 0.75, 0.8).fx(2, fx::ROOM, 0.35, 0.18, 0.7, 0.2).level(19.3)));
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

    // ---- many more ----
    reeses(&mut v);
    pluck_basses(&mut v);
    others(&mut v);
    cowbells(&mut v);
    v
}
