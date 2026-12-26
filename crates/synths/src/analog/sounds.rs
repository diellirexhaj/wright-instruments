//! The sounds of Analogwright. The first macro opens the filter, the second one adds dirt or
//! movement, the wheel brings vibrato or opens a little.

use super::{ENV, LAYOUT, LFO, LFO1, O, OSC, P};
use crate::kit::chain::fx;
use crate::kit::env::E;
use crate::kit::lfo::L;
use crate::kit::sound::Speed::{Beat, Hz};
use crate::kit::sound::{Sound, one};
use crate::kit::synth::src::{CHANCE, MACRO, OTHER, PRESS, VEL, WHEEL};
use wright_core::Preset;
use wright_core::common::C;

const TRI: f32 = 0.0;
const SHARK: f32 = 1.0;
const SAW: f32 = 2.0;
const PULSE: f32 = 3.0;
const BOTH: f32 = 4.0;
const SUB: f32 = 5.0;
const SINE: f32 = 6.0;

const LADDER: f32 = 0.0;
const LADDER18: f32 = 1.0;
const LADDER12: f32 = 2.0;
const LADDER_BAND: f32 = 3.0;
const CASCADE: f32 = 4.0;
const CASCADE12: f32 = 5.0;
const CASCADE_BAND: f32 = 6.0;
const CASCADE_HIGH: f32 = 7.0;
const DIODE: f32 = 8.0;
const SILVER: f32 = 9.0;
const SCREAM: f32 = 10.0;
const SCREAM_HIGH: f32 = 11.0;
const SCREAM_BOTH: f32 = 12.0;
const RING: f32 = 13.0;
const RING_BAND: f32 = 14.0;
const RING_NOTCH: f32 = 16.0;
const SWEEP: f32 = 17.0;

const TRANSISTORS: f32 = 0.0;
const CHIPS: f32 = 1.0;
const CLOCK: f32 = 2.0;
const LOOSE: f32 = 3.0;

const M1: usize = MACRO;
const M2: usize = MACRO + 1;
const ENV2: usize = super::ENV1 + 1;
const ENV3: usize = super::ENV1 + 2;
const LFO2: usize = LFO1 + 1;
const LFO3: usize = LFO1 + 2;

const fn at(k: usize, o: O) -> usize {
    OSC + (k - 1) * O::N + o as usize
}

trait Parts: Sized {
    fn o(self, k: usize, wave: f32, octave: f32, level: f32, more: &[(O, f32)]) -> Self;
    fn f(self, kind: f32, hz: f32, res: f32, drive: f32, env: f32) -> Self;
    fn stack(self, copies: f32, detune: f32, width: f32) -> Self;
    fn shake(self, hz: f32, own: f32, wheel: f32) -> Self;
}

impl Parts for Sound {
    #[inline(never)]
    fn o(self, k: usize, wave: f32, octave: f32, level: f32, more: &[(O, f32)]) -> Self {
        let first = OSC + (k - 1) * O::N;
        self.group(first, &[(O::WAVE, wave), (O::OCTAVE, octave), (O::LEVEL, level)]).group(first, more)
    }
    #[inline(never)]
    fn f(self, kind: f32, hz: f32, res: f32, drive: f32, env: f32) -> Self {
        self.p(&[(P::KIND, kind), (P::HZ, hz), (P::RES, res), (P::DRIVE, drive), (P::BY_ENV, env)])
    }
    #[inline(never)]
    fn stack(self, copies: f32, detune: f32, width: f32) -> Self {
        self.p(&[(P::COPIES, copies), (P::DETUNE, detune), (P::WIDTH, width)])
    }
    /// Vibrato, always and by the wheel, with the first slow wave.
    #[inline(never)]
    fn shake(self, hz: f32, own: f32, wheel: f32) -> Self {
        let s = self.lfo(1, "Sine", Hz(hz), &[(L::FADE, 0.4)]);
        let s = if own > 0.0 { s.link(LFO1, P::TUNE, own / 48.0) } else { s };
        if wheel > 0.0 { s.via(LFO1, P::TUNE, wheel / 48.0, WHEEL) } else { s }
    }
}

fn new(bank: &str, name: &str) -> Sound {
    Sound::new(&LAYOUT, bank, name)
}

/// What many basses have in common. All of them sound an octave below the key.
trait Bass: Sized {
    /// The first two oscillators alike, one too low and one too high by so many cents.
    fn twins(self, wave: f32, octave: f32, cents: f32, level: f32) -> Self;
    /// The third one as a sine for the bottom.
    fn bottom(self, level: f32) -> Self;
    /// Where the two macros and the wheel go.
    fn hands(self, one: (P, f32), two: (P, f32), wheel: (P, f32)) -> Self;
    /// The lows go into the middle.
    fn narrow(self, place: usize, width: f32) -> Self;
}

impl Bass for Sound {
    #[inline(never)]
    fn twins(self, wave: f32, octave: f32, cents: f32, level: f32) -> Self {
        self.o(1, wave, octave, level, &[(O::FINE, -cents)]).o(2, wave, octave, level, &[(O::FINE, cents)])
    }
    #[inline(never)]
    fn bottom(self, level: f32) -> Self {
        self.o(3, SINE, -1.0, level, &[])
    }
    #[inline(never)]
    fn hands(self, one: (P, f32), two: (P, f32), wheel: (P, f32)) -> Self {
        self.link(M1, one.0, one.1).link(M2, two.0, two.1).link(WHEEL, wheel.0, wheel.1)
    }
    #[inline(never)]
    fn narrow(self, place: usize, width: f32) -> Self {
        self.fx(place, fx::WIDTH, width, 0.52, 0.5, 1.0)
    }
}

/// Oscillators that beat against each other above a bottom that stands still.
#[rustfmt::skip]
fn reeses(v: &mut Vec<Preset>) {
    const R: &str = "Reese basses";
    v.push(one(|| new(R, "Two saws and a sine").twins(SAW, -1.0, 8.0, 0.52).bottom(0.95).f(LADDER, 480.0, 0.1, 0.25, 0.0).solo(2.0, 0.05).hands((P::HZ, 0.35), (P::DRIVE, 0.45), (P::HZ, 0.25)).level(8.0)));
    v.push(one(|| new(R, "Basement in ninety five").twins(SAW, -1.0, 15.0, 0.55).bottom(0.95).f(LADDER18, 260.0, 0.25, 0.6, 0.0).p(&[(P::PUSH, 0.6), (P::COLOUR, 0.6)]).lfo(2, "Drift", Hz(0.5), &[]).link(LFO2, P::HZ, 0.07).solo(2.0, 0.07).hands((P::HZ, 0.35), (P::PUSH, 0.4), (P::HZ, 0.3)).fx(1, fx::TUBE, 0.35, 0.6, 0.4, 0.7).level(5.1)));
    v.push(one(|| new(R, "Pulse swamp").twins(PULSE, -1.0, 4.0, 0.62).bottom(0.8).f(LADDER, 640.0, 0.2, 0.3, 0.0).lfo(2, "Triangle", Hz(0.47), &[]).lfo(3, "Triangle", Hz(0.31), &[(L::PHASE, 0.3)]).link(LFO2, at(1, O::WIDTH), 0.34).link(LFO3, at(2, O::WIDTH), 0.34).solo(2.0, 0.05).hands((P::HZ, 0.35), (P::RES, 0.35), (P::HZ, 0.25)).level(10.4)));
    v.push(one(|| new(R, "Torn between two").o(1, SAW, -1.0, 0.3, &[]).o(2, SAW, -1.0, 0.7, &[(O::SYNC, 1.0), (O::SEMI, 5.0)]).bottom(0.95).f(LADDER, 1500.0, 0.1, 0.3, 0.0).lfo(2, "Sine", Hz(0.33), &[]).lfo(3, "Triangle", Beat("1/2"), &[]).link(LFO2, at(2, O::SEMI), 0.25).link(LFO3, at(2, O::SEMI), 0.09).solo(2.0, 0.04)
        .link(M2, at(2, O::SEMI), 0.35).link(M1, P::HZ, 0.3).link(WHEEL, at(2, O::SEMI), 0.3).level(8.2)));
    v.push(one(|| new(R, "Wasps in the pipe").o(1, SAW, -1.0, 0.6, &[(O::FINE, -11.0)]).o(2, SHARK, -1.0, 0.4, &[(O::FINE, 13.0)]).bottom(1.0).p(&[(P::BEND1, 0.3), (P::MODEL, LOOSE)]).f(CASCADE, 1300.0, 0.2, 0.3, 0.0).lfo(2, "Sine", Hz(0.4), &[]).link(LFO2, P::BEND1, 0.12).solo(2.0, 0.04).hands((P::HZ, 0.3), (P::BEND1, 0.35), (P::BEND1, 0.3)).level(8.5)));
    v.push(one(|| new(R, "Hole in the middle").twins(SAW, -1.0, 11.0, 0.55).bottom(0.9).f(RING_NOTCH, 420.0, 0.35, 0.2, 0.0).p(&[(P::BY_KEY, 0.1)]).lfo(2, "Triangle", Beat("2 bars"), &[]).link(LFO2, P::HZ, 0.2).fx(1, fx::LOW, 0.6, 0.1, 0.1, 1.0).solo(2.0, 0.05).hands((P::HZ, 0.3), (P::RES, 0.4), (P::HZ, 0.3)).level(5.3)));
    v.push(one(|| new(R, "Phaser at the dock").twins(BOTH, -1.0, 7.0, 0.37).bottom(1.0).f(LADDER, 1300.0, 0.05, 0.3, 0.0).p(&[(P::MODEL, CLOCK)]).fx(1, fx::PHASER, 0.22, 0.6, 0.72, 0.6).narrow(2, 0.5).solo(2.0, 0.05).hands((P::HZ, 0.3), (P::DRIVE, 0.4), (P::HZ, 0.25)).level(9.3)));
    v.push(one(|| new(R, "Hoover for the cellar").o(1, SAW, -1.0, 0.38, &[(O::FINE, -14.0)]).o(2, PULSE, 0.0, 0.5, &[(O::FINE, 12.0), (O::WIDTH, 0.3)]).o(3, SUB, 0.0, 0.95, &[]).f(CASCADE, 2300.0, 0.15, 0.3, 0.0).p(&[(P::MODEL, CHIPS)]).env(3, 0.0, 0.13, 0.0, 0.1).link(ENV3, P::TUNE, -0.11).lfo(2, "Sine", Hz(4.4), &[]).link(LFO2, at(2, O::WIDTH), 0.3)
        .fx(1, fx::COPIES, 0.6, 0.35, 0.3, 0.45).narrow(2, 0.5).solo(2.0, 0.07).hands((P::HZ, 0.25), (P::DRIVE, 0.4), (P::HZ, 0.2)).level(10.6)));
    v.push(one(|| new(R, "Broad shoulders").twins(SAW, 0.0, 13.0, 0.5).bottom(1.0).f(LADDER12, 3000.0, 0.05, 0.3, 0.0).fx(1, fx::COPIES, 0.4, 0.6, 0.6, 0.7).narrow(2, 0.65).solo(2.0, 0.05).hands((P::HZ, 0.35), (P::DRIVE, 0.5), (P::HZ, 0.25)).level(6.7)));
    v.push(one(|| new(R, "Slide between floors").twins(SHARK, -1.0, 9.0, 0.5).bottom(1.0).f(LADDER, 800.0, 0.3, 0.5, 0.3).p(&[(P::PUSH, 0.5)]).env(1, 0.0, 1.8, 0.75, 0.1).env(2, 0.0, 0.4, 0.2, 0.1).solo(2.0, 0.17).hands((P::HZ, 0.35), (P::PUSH, 0.4), (P::HZ, 0.3)).level(6.4)));
    v.push(one(|| new(R, "Skipping two step").o(1, PULSE, -1.0, 0.43, &[(O::WIDTH, 0.42), (O::FINE, -10.0)]).o(2, PULSE, -1.0, 0.4, &[(O::WIDTH, 0.3), (O::FINE, 12.0)]).bottom(0.95).f(SILVER, 420.0, 0.45, 0.3, 0.3).env(1, 0.0, 0.6, 0.8, 0.05).env(2, 0.0, 0.2, 0.25, 0.1).solo(1.0, 0.0).link(VEL, P::BY_ENV, 0.12).hands((P::HZ, 0.35), (P::RES, 0.3), (P::HZ, 0.25)).level(6.7)));
    v.push(one(|| new(R, "Growl from the vents").twins(SAW, -1.0, 13.0, 0.55).bottom(1.0).f(SCREAM, 520.0, 0.62, 0.55, 0.0).p(&[(P::BACK, 0.35), (P::PUSH, 0.4)]).lfo(2, "Sine", Beat("1/4 T"), &[(L::MODE, 1.0)]).link(LFO2, P::HZ, 0.2).solo(2.0, 0.04).fx(1, fx::BANDS, 0.55, 0.3, 0.55, 0.8).narrow(2, 0.5).hands((P::HZ, 0.3), (P::BACK, 0.45), (P::RES, 0.2)).level(7.7)));
    v.push(one(|| new(R, "Slow river").twins(TRI, 0.0, 6.0, 0.62).bottom(0.95).f(CASCADE12, 800.0, 0.05, 0.1, 0.0).p(&[(P::MODEL, CHIPS), (P::NOISE, 0.05), (P::NOISE_KIND, 1.0)]).env(1, 0.02, 0.8, 0.9, 0.3).lfo(2, "Sine", Hz(0.17), &[]).link(LFO2, P::HZ, 0.1).solo(2.0, 0.08).chorus(0.25).narrow(1, 0.5).hands((P::HZ, 0.35), (P::NOISE, 0.3), (P::HZ, 0.25)).level(5.0)));
    v.push(one(|| new(R, "Rumble under concrete").twins(SAW, -1.0, 5.0, 0.6).bottom(0.9).f(LADDER, 210.0, 0.3, 0.5, 0.0).p(&[(P::NOISE, 0.3), (P::NOISE_KIND, 2.0), (P::PUSH, 0.6)]).lfo(2, "Chaos", Hz(0.9), &[]).link(LFO2, P::HZ, 0.1).solo(2.0, 0.03).fx(1, fx::ROOM, 0.3, 0.3, 0.1, 0.3).fx(2, fx::LOW, 0.46, 0.1, 0.1, 1.0).narrow(3, 0.45).hands((P::HZ, 0.35), (P::NOISE, 0.4), (P::HZ, 0.3)).level(12.9)));
    v.push(one(|| new(R, "Before the storm").twins(SAW, -1.0, 5.0, 0.42).bottom(1.0).f(CASCADE, 300.0, 0.15, 0.2, 0.18).env(1, 0.4, 1.0, 1.0, 1.6).env(2, 2.5, 2.0, 0.6, 1.5).lfo(2, "Sine", Beat("4 bars"), &[]).link(LFO2, P::HZ, 0.08).solo(2.0, 0.12).hall(2.6, 0.14).fx(1, fx::COPIES, 0.3, 0.5, 0.5, 0.6).narrow(2, 0.55).hands((P::HZ, 0.35), (P::RES, 0.4), (P::HZ, 0.35)).level(7.3)));
    v.push(one(|| new(R, "Overdriven neighbour").twins(SAW, -1.0, 12.0, 0.6).bottom(0.9).f(DIODE, 900.0, 0.35, 0.8, 0.0).p(&[(P::PUSH, 0.85), (P::BACK, 0.2), (P::COLOUR, 0.6)]).lfo(2, "Drift", Hz(0.8), &[]).link(LFO2, P::HZ, 0.1).fx(1, fx::CLIP, 0.4, 0.8, 0.55, 0.7).solo(2.0, 0.05).hands((P::HZ, 0.3), (P::BACK, 0.4), (P::HZ, 0.25)).level(-2.3)));
    v.push(one(|| new(R, "Square underneath").twins(SAW, 0.0, 9.0, 0.5).o(3, PULSE, -1.0, 0.75, &[(O::WIDTH, 0.5)]).f(LADDER, 1500.0, 0.15, 0.35, 0.0).solo(2.0, 0.05).link(M1, P::HZ, 0.35).link(M2, at(3, O::WIDTH), 0.4).link(WHEEL, P::HZ, 0.25).level(11.4)));
    v.push(one(|| new(R, "Gate that opens slowly").twins(SAW, -1.0, 9.0, 0.55).bottom(0.9).f(LADDER, 160.0, 0.3, 0.35, 0.5).env(1, 0.02, 1.0, 1.0, 0.5).env(2, 3.2, 2.0, 0.7, 0.5).solo(2.0, 0.05).hands((P::HZ, 0.3), (P::RES, 0.35), (P::HZ, 0.3)).level(6.7)));
    v.push(one(|| new(R, "Short and grim").twins(SAW, -1.0, 21.0, 0.6).bottom(0.75).stack(2.0, 0.3, 0.7).f(LADDER, 420.0, 0.3, 0.35, 0.42).env(1, 0.0, 0.42, 0.0, 0.1).env(2, 0.0, 0.2, 0.0, 0.1).link(VEL, P::BY_ENV, 0.12).narrow(1, 0.55).solo(1.0, 0.0).hands((P::HZ, 0.3), (P::DETUNE, 0.25), (P::HZ, 0.25)).level(13.7)));
    v.push(one(|| new(R, "Fifths in fog").o(1, SAW, -1.0, 0.5, &[(O::FINE, -6.0)]).o(2, SAW, -1.0, 0.5, &[(O::SEMI, 7.0), (O::FINE, 9.0)]).bottom(0.95).f(CASCADE, 560.0, 0.2, 0.25, 0.0).p(&[(P::MODEL, CHIPS), (P::AGE, 0.5)]).lfo(2, "Drift", Hz(0.6), &[]).lfo(3, "Sine", Hz(0.23), &[]).link(LFO2, at(1, O::FINE), 0.12).link(LFO3, P::HZ, 0.09).solo(2.0, 0.06)
        .link(M1, P::HZ, 0.35).link(M2, at(2, O::LEVEL), 0.35).link(WHEEL, P::HZ, 0.25).level(8.2)));
    v.push(one(|| new(R, "Rings of rust").twins(SAW, -1.0, 16.0, 0.42).bottom(1.0).p(&[(P::RING, 0.9), (P::MODEL, LOOSE), (P::AGE, 0.6)]).f(LADDER12, 2200.0, 0.1, 0.4, 0.0).lfo(2, "Sine", Hz(0.37), &[]).link(LFO2, at(2, O::FINE), 0.15).solo(2.0, 0.04).hands((P::HZ, 0.3), (P::RES, 0.5), (P::HZ, 0.25)).level(6.7)));
    v.push(one(|| new(R, "Flange in the lift").twins(SAW, -1.0, 6.0, 0.42).bottom(1.0).f(LADDER, 1600.0, 0.05, 0.35, 0.0).fx(1, fx::FLANGER, 0.38, 0.35, 0.8, 0.5).narrow(2, 0.5).solo(2.0, 0.05).hands((P::HZ, 0.3), (P::PUSH, 0.5), (P::HZ, 0.25)).level(8.9)));
    v.push(one(|| new(R, "Low, notch, high").o(1, BOTH, -1.0, 0.55, &[(O::FINE, -9.0), (O::WIDTH, 0.3)]).o(2, SAW, 0.0, 0.4, &[(O::FINE, 13.0)]).bottom(0.95).f(SWEEP, 480.0, 0.45, 0.25, 0.0).p(&[(P::COLOUR, 0.25)]).lfo(2, "Sine", Beat("1 bar"), &[]).lfo(3, "Drift", Hz(1.0), &[]).link(LFO2, P::COLOUR, 0.18).link(LFO3, P::HZ, 0.12).solo(2.0, 0.05)
        .hands((P::HZ, 0.3), (P::RES, 0.35), (P::COLOUR, 0.3)).level(4.6)));
    v.push(one(|| new(R, "Eighth note swell").twins(SAW, -1.0, 14.0, 0.55).bottom(0.95).f(LADDER18, 330.0, 0.4, 0.4, 0.0).lfo(2, "Rise", Beat("1/8"), &[(L::MODE, 1.0), (L::SMOOTH, 0.2)]).link(LFO2, P::HZ, 0.15).solo(2.0, 0.03).hands((P::HZ, 0.3), (P::RES, 0.3), (P::HZ, 0.25)).level(8.9)));
}

/// Short ones for quick lines. The first macro opens them, the second one gives them more bite.
#[rustfmt::skip]
fn pluck_basses(v: &mut Vec<Preset>) {
    const B: &str = "Pluck basses";
    v.push(one(|| new(B, "Slap on the desk").o(1, SAW, -1.0, 0.75, &[]).o(2, PULSE, -1.0, 0.45, &[(O::WIDTH, 0.25)]).bottom(0.6).f(LADDER, 230.0, 0.35, 0.4, 0.52).p(&[(P::PUSH, 0.4)]).env(1, 0.0, 0.32, 0.0, 0.06).env(2, 0.0, 0.12, 0.0, 0.08).link(VEL, P::BY_ENV, 0.12).solo(1.0, 0.0).hands((P::HZ, 0.3), (P::DRIVE, 0.4), (P::HZ, 0.3)).level(15.8)));
    v.push(one(|| new(B, "Rubber duck").o(1, SUB, 0.0, 0.75, &[]).f(CASCADE, 210.0, 0.68, 0.2, 0.38).p(&[(P::MODEL, CHIPS)]).env(1, 0.0, 0.36, 0.0, 0.08).env(2, 0.0, 0.16, 0.0, 0.1).link(VEL, P::BY_ENV, 0.12).solo(1.0, 0.0).hands((P::HZ, 0.3), (P::RES, 0.18), (P::HZ, 0.25)).level(14.7)));
    v.push(one(|| new(B, "Two bar house line").o(1, PULSE, -1.0, 0.8, &[(O::WIDTH, 0.5)]).o(2, PULSE, 0.0, 0.3, &[(O::WIDTH, 0.35)]).f(LADDER, 260.0, 0.25, 0.3, 0.38).env(1, 0.0, 0.26, 0.0, 0.05).env(2, 0.0, 0.09, 0.0, 0.05).link(VEL, P::BY_ENV, 0.15).solo(1.0, 0.0).link(M1, P::HZ, 0.3).link(M2, at(2, O::LEVEL), 0.4).link(WHEEL, P::HZ, 0.25).level(15.4)));
    v.push(one(|| new(B, "Deep organ").o(1, SINE, -1.0, 0.85, &[]).o(2, SINE, 0.0, 0.5, &[(O::SEMI, 7.0)]).o(3, SINE, 1.0, 0.3, &[]).f(LADDER12, 2200.0, 0.0, 0.2, 0.15).p(&[(P::TOUCH, 0.35), (P::PUSH, 0.3)]).env(1, 0.0, 0.42, 0.0, 0.06).env(2, 0.0, 0.05, 0.0, 0.05).solo(1.0, 0.0).link(M1, at(3, O::LEVEL), 0.4).link(M2, at(2, O::LEVEL), 0.35).link(WHEEL, P::PUSH, 0.4).level(8.0)));
    v.push(one(|| new(B, "Future bounce").o(1, SAW, -1.0, 0.65, &[]).o(2, SAW, 0.0, 0.5, &[(O::FINE, 7.0)]).bottom(0.6).stack(3.0, 0.36, 0.9).f(CASCADE, 330.0, 0.2, 0.25, 0.58).p(&[(P::MODEL, CHIPS)]).env(1, 0.0, 0.3, 0.0, 0.1).env(2, 0.0, 0.15, 0.0, 0.1).narrow(1, 0.65).solo(1.0, 0.0).hands((P::HZ, 0.3), (P::DETUNE, 0.25), (P::HZ, 0.25)).level(12.0)));
    v.push(one(|| new(B, "Bent metal").o(1, SINE, -1.0, 0.9, &[]).o(2, SINE, 1.0, 0.0, &[(O::SEMI, 5.0)]).p(&[(P::BEND1, 0.05)]).f(LADDER12, 6000.0, 0.0, 0.1, 0.0).env(1, 0.0, 0.4, 0.0, 0.07).env(3, 0.0, 0.1, 0.0, 0.05).link(ENV3, P::BEND1, 0.45).link(VEL, P::BEND1, 0.08).solo(1.0, 0.0).hands((P::BEND1, 0.2), (P::PUSH, 0.5), (P::BEND1, 0.2)).level(8.6)));
    v.push(one(|| new(B, "Knock on wood").o(1, TRI, -1.0, 0.85, &[]).o(2, SINE, 1.0, 0.0, &[(O::SEMI, 7.0)]).f(LADDER, 500.0, 0.1, 0.2, 0.22).p(&[(P::BY_KEY, 0.5)]).env(1, 0.0, 0.2, 0.0, 0.06).env(2, 0.0, 0.05, 0.0, 0.05).env(3, 0.0, 0.025, 0.0, 0.03).link(ENV3, at(2, O::LEVEL), 0.75).link(VEL, P::BY_ENV, 0.15).solo(1.0, 0.0).link(M1, P::HZ, 0.3).link(M2, at(2, O::LEVEL), 0.25).link(WHEEL, P::HZ, 0.25).level(14.4)));
    v.push(one(|| new(B, "Hand on the strings").o(1, SAW, -1.0, 0.7, &[]).o(2, TRI, -1.0, 0.5, &[(O::FINE, 4.0)]).f(LADDER18, 190.0, 0.05, 0.2, 0.34).p(&[(P::COLOUR, 0.4)]).env(1, 0.0, 0.17, 0.0, 0.04).env(2, 0.0, 0.04, 0.0, 0.05).link(VEL, P::BY_ENV, 0.18).solo(1.0, 0.0).hands((P::HZ, 0.35), (P::RES, 0.5), (P::HZ, 0.25)).level(16.7)));
    v.push(one(|| new(B, "Silver line without a slide").o(1, SAW, -1.0, 0.8, &[]).f(SILVER, 210.0, 0.82, 0.35, 0.5).env(1, 0.0, 0.28, 0.0, 0.03).env(2, 0.0, 0.18, 0.0, 0.05).link(VEL, P::BY_ENV, 0.2).solo(1.0, 0.0).fx(1, fx::CLIP, 0.3, 0.4, 0.75, 0.6).hands((P::HZ, 0.35), (P::RES, 0.12), (P::HZ, 0.35)).level(18.1)));
    v.push(one(|| new(B, "Trap tap").o(1, SINE, -1.0, 0.95, &[]).o(2, SAW, 0.0, 0.0, &[]).f(LADDER, 2600.0, 0.1, 0.45, 0.1).p(&[(P::PUSH, 0.5)]).env(1, 0.0, 0.62, 0.0, 0.1).env(2, 0.0, 0.15, 0.0, 0.05).link(ENV2, at(2, O::LEVEL), 0.9).env(3, 0.0, 0.04, 0.0, 0.03).link(ENV3, P::TUNE, 0.14).solo(1.0, 0.0).link(M1, P::PUSH, 0.4).link(M2, at(2, O::LEVEL), 0.3).link(WHEEL, P::HZ, 0.25).level(7.2)));
    v.push(one(|| new(B, "Palm wine").o(1, SHARK, -1.0, 0.8, &[]).o(2, SINE, 0.0, 0.35, &[]).f(CASCADE12, 520.0, 0.3, 0.15, 0.26).p(&[(P::MODEL, CHIPS), (P::BY_KEY, 0.4)]).env(1, 0.0, 0.46, 0.0, 0.09).env(2, 0.0, 0.12, 0.0, 0.1).link(VEL, P::BY_ENV, 0.15).hall(0.6, 0.06).link(M1, P::HZ, 0.3).link(M2, at(2, O::LEVEL), 0.35).link(WHEEL, P::HZ, 0.25).level(16.7)));
    v.push(one(|| new(B, "Hollow step").o(1, PULSE, -1.0, 0.8, &[(O::WIDTH, 0.5)]).f(SCREAM, 420.0, 0.45, 0.3, 0.24).env(1, 0.0, 0.3, 0.0, 0.05).env(2, 0.0, 0.07, 0.0, 0.05).link(ENV2, at(1, O::WIDTH), -0.35).link(VEL, P::BY_ENV, 0.12).solo(1.0, 0.0).hands((P::HZ, 0.3), (P::RES, 0.3), (P::HZ, 0.25)).level(9.9)));
    v.push(one(|| new(B, "Needle pulse").o(1, PULSE, -1.0, 0.85, &[(O::WIDTH, 0.1)]).bottom(0.35).f(RING, 750.0, 0.4, 0.2, 0.3).p(&[(P::MODEL, CLOCK)]).env(1, 0.0, 0.22, 0.0, 0.05).env(2, 0.0, 0.08, 0.0, 0.05).solo(1.0, 0.0).link(M1, P::HZ, 0.3).link(M2, at(1, O::WIDTH), 0.35).link(WHEEL, P::HZ, 0.25).level(12.4)));
    v.push(one(|| new(B, "Tick and tail").o(1, SINE, -1.0, 0.95, &[]).f(LADDER12, 9000.0, 0.0, 0.0, 0.0).p(&[(P::NOISE, 0.0)]).env(1, 0.0, 0.68, 0.0, 0.1).env(3, 0.0, 0.012, 0.0, 0.02).link(ENV3, P::NOISE, 0.6).link(ENV3, P::TUNE, 0.2).solo(1.0, 0.0).hands((P::PUSH, 0.6), (P::NOISE, 0.15), (P::PUSH, 0.4)).level(6.6)));
    v.push(one(|| new(B, "Jump of an octave").o(1, SAW, -1.0, 0.75, &[]).o(2, SAW, 0.0, 0.0, &[]).f(LADDER, 420.0, 0.25, 0.3, 0.32).env(1, 0.0, 0.36, 0.0, 0.05).env(2, 0.0, 0.12, 0.0, 0.05).env(3, 0.05, 0.09, 0.0, 0.05).link(ENV3, at(2, O::LEVEL), 0.8).solo(1.0, 0.0).link(M1, P::HZ, 0.3).link(M2, at(2, O::LEVEL), 0.4).link(WHEEL, P::HZ, 0.25).level(16.9)));
    v.push(one(|| new(B, "Pew from the balcony").o(1, SAW, -1.0, 0.35, &[]).bottom(0.55).f(LADDER, 160.0, 0.95, 0.1, 0.66).p(&[(P::BY_KEY, 0.5)]).env(1, 0.0, 0.3, 0.0, 0.05).env(2, 0.0, 0.1, 0.0, 0.05).link(VEL, P::BY_ENV, 0.1).solo(1.0, 0.0).hands((P::HZ, 0.22), (P::BY_ENV, 0.1), (P::HZ, 0.3)).level(17.3)));
    v.push(one(|| new(B, "Soft landing").o(1, TRI, -1.0, 0.85, &[]).f(CASCADE, 420.0, 0.0, 0.1, 0.12).env(1, 0.002, 0.33, 0.0, 0.09).env(2, 0.0, 0.1, 0.0, 0.05).env(3, 0.0, 0.03, 0.0, 0.03).link(ENV3, P::TUNE, 0.07).solo(1.0, 0.0).hands((P::HZ, 0.35), (P::PUSH, 0.7), (P::HZ, 0.25)).level(11.7)));
    v.push(one(|| new(B, "Blown fuse box").o(1, SAW, -1.0, 0.8, &[]).o(2, SAW, 0.0, 0.5, &[(O::SEMI, 1.0), (O::FINE, -20.0)]).f(DIODE, 520.0, 0.5, 0.85, 0.32).p(&[(P::PUSH, 0.9), (P::BACK, 0.4)]).env(1, 0.0, 0.26, 0.0, 0.05).env(2, 0.0, 0.11, 0.0, 0.05).fx(1, fx::CLIP, 0.5, 0.9, 0.6, 0.8).solo(1.0, 0.0).link(M1, P::HZ, 0.3).link(M2, at(2, O::LEVEL), 0.35).link(WHEEL, P::HZ, 0.25).level(10.2)));
    v.push(one(|| new(B, "Echo in the yard").o(1, SUB, 0.0, 0.7, &[]).o(2, PULSE, 0.0, 0.3, &[(O::WIDTH, 0.3), (O::SEMI, 7.0)]).f(LADDER18, 280.0, 0.35, 0.25, 0.3).env(1, 0.0, 0.24, 0.0, 0.08).env(2, 0.0, 0.1, 0.0, 0.1).solo(1.0, 0.0).rack(&[(C::DELAY, 1.0), (C::DELAY_KIND, 3.0), (C::DELAY_SYNC, 8.0), (C::DELAY_BACK, 0.4), (C::DELAY_MIX, 0.13)]).hands((P::HZ, 0.35), (P::RES, 0.35), (P::HZ, 0.3)).level(17.2)));
    v.push(one(|| new(B, "Small tiled room").o(1, BOTH, -1.0, 0.7, &[(O::WIDTH, 0.4)]).bottom(0.4).f(LADDER12, 330.0, 0.15, 0.3, 0.3).env(1, 0.0, 0.2, 0.0, 0.05).env(2, 0.0, 0.07, 0.0, 0.05).fx(1, fx::ROOM, 0.28, 0.12, 0.55, 0.25).narrow(2, 0.6).solo(1.0, 0.0).hands((P::HZ, 0.35), (P::RES, 0.4), (P::HZ, 0.25)).level(17.4)));
    v.push(one(|| new(B, "Snap in sync").o(1, SAW, -1.0, 0.3, &[]).o(2, SAW, -1.0, 0.8, &[(O::SYNC, 1.0), (O::SEMI, 1.0)]).f(LADDER, 1900.0, 0.1, 0.3, 0.1).env(1, 0.0, 0.29, 0.0, 0.05).env(2, 0.0, 0.1, 0.0, 0.05).env(3, 0.0, 0.13, 0.0, 0.05).link(ENV3, at(2, O::OCTAVE), 0.3).solo(1.0, 0.0).link(M1, P::HZ, 0.3).link(M2, at(2, O::SEMI), 0.4).link(WHEEL, at(2, O::SEMI), 0.35).level(15.2)));
    v.push(one(|| new(B, "Bark of a small dog").o(1, SAW, -1.0, 0.75, &[]).bottom(0.65).f(SCREAM_BOTH, 260.0, 0.78, 0.4, 0.42).p(&[(P::COLOUR, 0.4)]).env(1, 0.0, 0.33, 0.0, 0.05).env(2, 0.012, 0.13, 0.0, 0.05).solo(1.0, 0.0).link(VEL, P::BY_ENV, 0.1).hands((P::HZ, 0.25), (P::RES, 0.15), (P::COLOUR, 0.4)).level(10.8)));
    v.push(one(|| new(B, "Power on one finger").o(1, SAW, -1.0, 0.7, &[]).o(2, SAW, -1.0, 0.6, &[(O::SEMI, 7.0), (O::FINE, 4.0)]).o(3, SAW, 0.0, 0.5, &[(O::FINE, -4.0)]).f(LADDER, 350.0, 0.2, 0.55, 0.45).p(&[(P::PUSH, 0.6)]).env(1, 0.0, 0.38, 0.0, 0.06).env(2, 0.0, 0.15, 0.0, 0.05).link(VEL, P::BY_ENV, 0.12).solo(1.0, 0.0).link(M1, P::HZ, 0.3).link(M2, at(2, O::LEVEL), 0.3).link(WHEEL, P::HZ, 0.25).level(13.4)));
    v.push(one(|| new(B, "Ring modulated tap").o(1, SINE, -1.0, 0.75, &[]).o(2, PULSE, 0.0, 0.0, &[(O::SEMI, 6.0), (O::WIDTH, 0.4)]).p(&[(P::RING, 0.0)]).f(RING_BAND, 420.0, 0.05, 0.2, 0.2).env(1, 0.0, 0.34, 0.0, 0.06).env(2, 0.0, 0.1, 0.0, 0.05).env(3, 0.0, 0.12, 0.0, 0.05).link(ENV3, P::RING, 0.85).solo(1.0, 0.0).link(M1, P::HZ, 0.3).link(M2, at(2, O::SEMI), 0.25).link(WHEEL, P::HZ, 0.25).level(14.6)));
    v.push(one(|| new(B, "Garage door").twins(PULSE, -1.0, 13.0, 0.6).bottom(0.55).f(CASCADE, 380.0, 0.35, 0.3, 0.4).p(&[(P::MODEL, CLOCK)]).env(1, 0.0, 0.46, 0.0, 0.05).env(2, 0.0, 0.09, 0.0, 0.05).link(VEL, P::BY_ENV, 0.12).solo(1.0, 0.0).link(M1, P::HZ, 0.3).link(M2, at(1, O::WIDTH), -0.35).link(WHEEL, P::HZ, 0.25).level(14.1)));
    v.push(one(|| new(B, "Bouncing resonance").o(1, SHARK, -1.0, 0.7, &[]).bottom(0.5).f(SWEEP, 280.0, 0.7, 0.2, 0.36).p(&[(P::COLOUR, 0.2)]).env(1, 0.0, 0.4, 0.0, 0.07).env(2, 0.0, 0.22, 0.0, 0.05).link(ENV2, P::COLOUR, 0.4).solo(1.0, 0.0).hands((P::HZ, 0.3), (P::RES, 0.18), (P::COLOUR, 0.4)).level(11.4)));
}

/// All other new ones, bank by bank.
#[rustfmt::skip]
fn others(v: &mut Vec<Preset>) {
    // ---- Bass ----
    v.push(one(|| new("Bass", "Eight hundred and eight").o(1, SINE, -1.0, 0.95, &[]).f(LADDER12, 6000.0, 0.0, 0.1, 0.0).p(&[(P::PUSH, 0.35)]).env(1, 0.0, 2.8, 0.0, 0.25).env(3, 0.0, 0.05, 0.0, 0.05).link(ENV3, P::TUNE, 0.3).solo(1.0, 0.0).hands((P::PUSH, 0.5), (P::TUNE, -0.05), (P::PUSH, 0.3)).level(2.7)));
    v.push(one(|| new("Bass", "Eight with torn edges").o(1, SINE, -1.0, 0.95, &[]).o(2, TRI, -1.0, 0.25, &[(O::FINE, 3.0)]).f(LADDER, 1400.0, 0.05, 0.7, 0.0).p(&[(P::PUSH, 0.95), (P::BACK, 0.25)]).env(1, 0.0, 1.8, 0.0, 0.12).env(3, 0.0, 0.03, 0.0, 0.03).link(ENV3, P::TUNE, 0.35).fx(1, fx::CLIP, 0.5, 0.75, 0.5, 0.8).solo(2.0, 0.1).hands((P::HZ, 0.3), (P::BACK, 0.4), (P::HZ, 0.3)).level(3.9)));
    v.push(one(|| new("Bass", "Sine and nothing").o(1, SINE, -1.0, 0.9, &[]).f(CASCADE, 300.0, 0.0, 0.0, 0.0).p(&[(P::BY_KEY, 0.8)]).env(1, 0.007, 0.5, 1.0, 0.08).solo(2.0, 0.05).hands((P::HZ, 0.3), (P::DRIVE, 0.7), (P::PUSH, 0.5)).level(7.2)));
    v.push(one(|| new("Bass", "Wobble on the wheel").o(1, SAW, -1.0, 0.65, &[(O::FINE, -5.0)]).o(2, PULSE, -1.0, 0.55, &[(O::FINE, 6.0), (O::WIDTH, 0.35)]).bottom(0.85).f(LADDER, 300.0, 0.35, 0.45, 0.0).lfo(2, "Sine", Beat("1/8"), &[(L::MODE, 1.0)]).link(LFO2, P::HZ, 0.2).via(LFO2, P::HZ, 0.15, WHEEL).solo(2.0, 0.03).link(M1, P::HZ, 0.3).link(M2, P::RES, 0.3).level(12.7)));

    // ---- Leads ----
    v.push(one(|| new("Leads", "Saxophone from a kit").o(1, PULSE, 0.0, 0.6, &[(O::WIDTH, 0.18)]).o(2, SAW, 0.0, 0.5, &[(O::FINE, 3.0)]).f(CASCADE, 850.0, 0.35, 0.4, 0.26).p(&[(P::MODEL, CHIPS), (P::NOISE, 0.12), (P::NOISE_KIND, 1.0), (P::HIGH_KIND, 1.0), (P::HIGH, 170.0), (P::BY_KEY, 0.4)]).env(1, 0.03, 0.6, 0.85, 0.14).env(2, 0.05, 0.45, 0.5, 0.2).env(3, 0.0, 0.07, 0.0, 0.05).link(ENV3, P::TUNE, -0.025)
        .shake(5.1, 0.12, 0.5).solo(2.0, 0.05).link(PRESS, P::HZ, 0.15).link(M1, P::HZ, 0.3).link(M2, P::NOISE, 0.3).fx(1, fx::TUBE, 0.3, 0.65, 0.6, 0.6).hall(1.8, 0.2).level(14.9)));
    v.push(one(|| new("Leads", "Low reed, late").o(1, SHARK, -1.0, 0.7, &[]).o(2, PULSE, -1.0, 0.5, &[(O::WIDTH, 0.12), (O::FINE, 4.0)]).f(RING_BAND, 700.0, 0.25, 0.35, 0.12).p(&[(P::NOISE, 0.1), (P::NOISE_KIND, 2.0), (P::PUSH, 0.4)]).env(1, 0.05, 0.6, 0.85, 0.18).env(2, 0.08, 0.5, 0.5, 0.2).shake(4.8, 0.14, 0.5).solo(2.0, 0.08).hands((P::HZ, 0.3), (P::NOISE, 0.3), (P::PUSH, 0.4)).echo("1/4", 0.25, 0.12).hall(2.2, 0.24).level(20.7)));
    v.push(one(|| new("Leads", "Growling horn section").o(1, SAW, 0.0, 0.7, &[]).o(2, SAW, -1.0, 0.55, &[(O::FINE, 6.0)]).f(LADDER, 450.0, 0.5, 0.6, 0.42).p(&[(P::PUSH, 0.6)]).env(1, 0.02, 0.5, 0.9, 0.12).env(2, 0.03, 0.4, 0.5, 0.15).lfo(2, "Triangle", Hz(26.0), &[]).link(LFO2, P::HZ, 0.09).shake(5.6, 0.1, 0.4).solo(2.0, 0.045).link(M1, P::HZ, 0.3).link(M2, P::BACK, 0.45).link(PRESS, P::HZ, 0.15).hall(1.5, 0.16).level(12.0)));
    v.push(one(|| new("Leads", "Coast whine").o(1, SHARK, 1.0, 0.75, &[]).f(LADDER, 2800.0, 0.15, 0.2, 0.0).env(1, 0.006, 0.4, 0.95, 0.1).shake(5.7, 0.16, 0.5).solo(2.0, 0.13).link(M1, P::HZ, 0.3).link(M2, P::GLIDE, 0.25).echo("1/8", 0.25, 0.12).hall(1.2, 0.1).level(14.3)));
    v.push(one(|| new("Leads", "Forty saws at the fair").o(1, SAW, 0.0, 0.7, &[]).o(2, SAW, 0.0, 0.65, &[(O::FINE, 14.0)]).o(3, SAW, 1.0, 0.4, &[(O::FINE, -9.0)]).stack(5.0, 0.6, 1.0).f(LADDER12, 7500.0, 0.05, 0.15, 0.0).p(&[(P::HIGH_KIND, 2.0), (P::HIGH, 150.0)]).env(1, 0.002, 0.6, 0.9, 0.3).link(M1, P::HZ, -0.45).link(M2, P::DETUNE, 0.2).link(WHEEL, P::HZ, -0.35).echo("1/8 dot", 0.35, 0.18).hall(2.8, 0.22).level(3.7)));
    v.push(one(|| new("Leads", "Quiet square").o(1, PULSE, 0.0, 0.75, &[(O::WIDTH, 0.5)]).o(2, SINE, 1.0, 0.25, &[]).f(LADDER, 1100.0, 0.05, 0.1, 0.0).p(&[(P::BY_KEY, 0.6)]).env(1, 0.05, 0.4, 0.9, 0.25).shake(4.9, 0.1, 0.4).solo(2.0, 0.09).link(M1, P::HZ, 0.35).link(M2, at(2, O::LEVEL), 0.4).hall(2.6, 0.26).level(11.5)));

    // ---- Keys ----
    v.push(one(|| new("Keys", "Warped cassette").o(1, TRI, 0.0, 0.75, &[]).o(2, PULSE, 0.0, 0.3, &[(O::FINE, 9.0), (O::WIDTH, 0.35)]).f(CASCADE12, 1000.0, 0.05, 0.2, 0.15).p(&[(P::MODEL, LOOSE), (P::AGE, 0.9), (P::NOISE, 0.05), (P::NOISE_KIND, 1.0)]).env(1, 0.002, 1.7, 0.1, 0.35).env(2, 0.0, 0.4, 0.0, 0.3).lfo(2, "Drift", Hz(1.6), &[]).lfo(3, "Sine", Hz(0.7), &[]).link(LFO2, P::TUNE, 0.008).link(LFO3, P::TUNE, 0.004)
        .hands((P::HZ, 0.3), (P::NOISE, 0.25), (P::HZ, 0.2)).fx(1, fx::CRUSH, 0.32, 0.1, 0.5, 0.6).hall(1.2, 0.12).level(5.8)));
    v.push(one(|| new("Keys", "House organ in white").o(1, SINE, 0.0, 0.75, &[]).o(2, SINE, 1.0, 0.55, &[(O::SEMI, 7.0)]).o(3, PULSE, -1.0, 0.45, &[]).f(LADDER, 2600.0, 0.0, 0.3, 0.1).p(&[(P::TOUCH, 0.2), (P::PUSH, 0.4)]).env(1, 0.0, 0.5, 0.4, 0.06).env(2, 0.0, 0.06, 0.0, 0.1).link(M1, P::HZ, 0.3).link(M2, at(2, O::LEVEL), 0.3).shake(6.4, 0.0, 0.25).hall(1.1, 0.12).level(2.0)));
    v.push(one(|| new("Keys", "Velour").o(1, SHARK, 0.0, 0.65, &[]).o(2, SINE, 0.0, 0.5, &[(O::FINE, 4.0)]).f(LADDER, 700.0, 0.1, 0.25, 0.28).p(&[(P::SPREAD, 0.7)]).env(1, 0.0, 2.4, 0.15, 0.4).env(2, 0.0, 0.6, 0.05, 0.3).link(VEL, P::BY_ENV, 0.18).lfo(2, "Sine", Hz(3.6), &[]).via(LFO2, P::LEVEL, 0.1, WHEEL).link(M1, P::HZ, 0.35).link(M2, P::DRIVE, 0.45).fx(1, fx::PHASER, 0.28, 0.5, 0.2, 0.4).hall(1.8, 0.16).level(8.5)));

    // ---- Pads ----
    v.push(one(|| new("Pads", "Cinema seats").o(1, SAW, -1.0, 0.65, &[]).o(2, SAW, 0.0, 0.5, &[(O::FINE, 8.0)]).o(3, SUB, 0.0, 0.4, &[(O::FINE, -6.0)]).stack(2.0, 0.34, 0.9).f(LADDER, 260.0, 0.15, 0.35, 0.34).env(1, 0.8, 1.0, 1.0, 2.2).env(2, 2.4, 3.0, 0.5, 2.0).link(M1, P::HZ, 0.35).link(M2, P::DETUNE, 0.3).link(WHEEL, P::HZ, 0.35).hall(3.6, 0.3).level(7.2)));
    v.push(one(|| new("Pads", "High window").o(1, SAW, 1.0, 0.5, &[]).o(2, SAW, 1.0, 0.45, &[(O::FINE, 11.0)]).stack(3.0, 0.4, 1.0).f(RING_BAND, 1800.0, 0.2, 0.1, 0.0).p(&[(P::MODEL, CLOCK)]).env(1, 0.9, 1.0, 0.9, 2.2).lfo(2, "Sine", Hz(0.14), &[]).link(LFO2, P::HZ, 0.14).hands((P::HZ, 0.3), (P::RES, 0.4), (P::HZ, -0.3)).echo("1/4", 0.45, 0.2).hall(4.4, 0.38).level(16.4)));
    v.push(one(|| new("Pads", "Breathing square").o(1, PULSE, 0.0, 0.65, &[(O::WIDTH, 0.5)]).o(2, PULSE, -1.0, 0.5, &[(O::WIDTH, 0.4), (O::FINE, 5.0)]).f(CASCADE, 900.0, 0.1, 0.15, 0.0).p(&[(P::MODEL, CHIPS), (P::SPREAD, 0.9)]).env(1, 0.5, 1.0, 1.0, 1.4).lfo(2, "Swell", Beat("1/2"), &[]).link(LFO2, P::HZ, 0.2).link(LFO2, P::LEVEL, 0.06).lfo(3, "Triangle", Hz(0.4), &[]).link(LFO3, at(1, O::WIDTH), 0.3).hands((P::HZ, 0.3), (P::RES, 0.4), (P::HZ, 0.25)).chorus(0.4).hall(2.4, 0.22).level(6.3)));

    // ---- Brass and strings ----
    v.push(one(|| new("Brass and strings", "Studio strings, one take").o(1, SAW, 0.0, 0.6, &[]).o(2, SAW, 0.0, 0.55, &[(O::FINE, -8.0)]).o(3, SAW, 1.0, 0.35, &[(O::FINE, 5.0)]).stack(4.0, 0.42, 1.0).f(CASCADE12, 2300.0, 0.0, 0.1, 0.08).p(&[(P::MODEL, CHIPS), (P::HIGH_KIND, 1.0), (P::HIGH, 140.0)]).env(1, 0.13, 0.6, 0.9, 0.4).env(2, 0.3, 0.8, 0.5, 0.4).link(VEL, P::HZ, 0.1).shake(5.4, 0.05, 0.25).link(M1, P::HZ, 0.3).link(M2, P::DETUNE, 0.25).hall(2.4, 0.26).level(5.0)));
    v.push(one(|| new("Brass and strings", "Stab of brass").o(1, SAW, 0.0, 0.7, &[]).o(2, SAW, -1.0, 0.6, &[(O::FINE, 7.0)]).o(3, PULSE, 0.0, 0.35, &[(O::WIDTH, 0.25), (O::FINE, -6.0)]).f(LADDER, 480.0, 0.15, 0.5, 0.52).p(&[(P::PUSH, 0.4)]).env(1, 0.004, 0.3, 0.2, 0.1).env(2, 0.012, 0.2, 0.1, 0.1).env(3, 0.0, 0.04, 0.0, 0.05).link(ENV3, P::TUNE, -0.02).link(VEL, P::BY_ENV, 0.12).link(M1, P::HZ, 0.3).link(M2, P::DRIVE, 0.4).link(WHEEL, P::HZ, 0.25).hall(1.3, 0.16).level(11.8)));
    v.push(one(|| new("Brass and strings", "Horns in the valley").o(1, SHARK, -1.0, 0.7, &[]).o(2, SAW, -1.0, 0.45, &[(O::FINE, 5.0)]).f(LADDER, 380.0, 0.0, 0.2, 0.24).p(&[(P::BY_KEY, 0.5), (P::SPREAD, 0.6)]).env(1, 0.1, 0.8, 0.9, 0.5).env(2, 0.35, 1.0, 0.6, 0.5).link(VEL, P::HZ, 0.12).shake(4.9, 0.03, 0.25).link(M1, P::HZ, 0.35).link(M2, P::DRIVE, 0.5).hall(4.0, 0.38).level(3.9)));

    // ---- Voices ----
    v.push(one(|| new("Voices", "Mixed choir").o(1, SAW, 0.0, 0.6, &[]).o(2, PULSE, 0.0, 0.45, &[(O::FINE, 9.0), (O::WIDTH, 0.3)]).o(3, SAW, -1.0, 0.35, &[(O::FINE, -7.0)]).stack(4.0, 0.4, 1.0).f(RING_BAND, 750.0, 0.55, 0.1, 0.0).p(&[(P::NOISE, 0.12), (P::NOISE_KIND, 1.0), (P::MODEL, CHIPS)]).env(1, 0.3, 0.8, 0.9, 0.9).lfo(2, "Drift", Hz(0.4), &[]).link(LFO2, P::HZ, 0.05).shake(4.9, 0.07, 0.25).link(M1, P::HZ, 0.2).link(M2, P::RES, 0.25)
        .fx(1, fx::COMB, 0.5, 0.2, 0.5, 0.2).hall(3.4, 0.36).level(9.8)));
    v.push(one(|| new("Voices", "From oh to ah").o(1, SAW, 0.0, 0.75, &[]).o(2, SAW, 0.0, 0.4, &[(O::FINE, 6.0)]).f(CASCADE_BAND, 450.0, 0.72, 0.2, 0.2).p(&[(P::MODEL, CHIPS)]).env(1, 0.06, 0.6, 0.9, 0.3).env(2, 0.28, 0.6, 0.55, 0.3).shake(5.2, 0.1, 0.35).solo(2.0, 0.09).link(M1, P::HZ, 0.25).link(M2, P::RES, 0.18).link(PRESS, P::HZ, 0.2).echo("1/4", 0.25, 0.12).hall(2.6, 0.28).level(1.7)));
    v.push(one(|| new("Voices", "Humming in the hall").o(1, SHARK, 0.0, 0.7, &[]).o(2, TRI, 0.0, 0.5, &[(O::FINE, 7.0)]).stack(3.0, 0.32, 0.9).f(LADDER, 420.0, 0.35, 0.1, 0.0).p(&[(P::BY_KEY, 0.3), (P::NOISE, 0.05), (P::NOISE_KIND, 1.0)]).env(1, 0.16, 0.5, 0.95, 0.5).shake(5.5, 0.08, 0.3).link(M1, P::HZ, 0.35).link(M2, P::DETUNE, 0.3).hall(4.6, 0.42).level(5.8)));

    // ---- Plucks ----
    v.push(one(|| new("Plucks", "Clean trance pluck").o(1, SAW, 0.0, 0.7, &[]).o(2, SAW, 0.0, 0.6, &[(O::FINE, 10.0)]).stack(2.0, 0.34, 1.0).f(LADDER, 480.0, 0.35, 0.2, 0.56).env(1, 0.0, 0.5, 0.0, 0.3).env(2, 0.0, 0.18, 0.0, 0.2).link(VEL, P::BY_ENV, 0.12).hands((P::HZ, 0.3), (P::RES, 0.3), (P::HZ, 0.25)).echo("1/8 dot", 0.5, 0.3).hall(2.4, 0.2).level(13.7)));
    v.push(one(|| new("Plucks", "Pizzicato by wire").o(1, SHARK, 0.0, 0.7, &[]).o(2, SAW, 1.0, 0.3, &[(O::FINE, 6.0)]).stack(3.0, 0.3, 0.9).f(CASCADE12, 800.0, 0.05, 0.1, 0.32).p(&[(P::BY_KEY, 0.5), (P::HIGH_KIND, 1.0), (P::HIGH, 120.0)]).env(1, 0.002, 0.26, 0.0, 0.18).env(2, 0.0, 0.06, 0.0, 0.1).link(VEL, P::HZ, 0.12).hands((P::HZ, 0.3), (P::DETUNE, 0.3), (P::HZ, 0.25)).hall(2.2, 0.28).level(18.8)));
    v.push(one(|| new("Plucks", "Bell of brass wire").o(1, SINE, 0.0, 0.75, &[]).o(2, SINE, 1.0, 0.0, &[(O::SEMI, 9.0), (O::FINE, 20.0)]).p(&[(P::BEND1, 0.12)]).f(LADDER12, 9000.0, 0.0, 0.0, 0.0).env(1, 0.0, 1.1, 0.0, 0.7).env(3, 0.0, 0.5, 0.0, 0.4).link(ENV3, P::BEND1, 0.25).link(VEL, P::BEND1, 0.1).hands((P::BEND1, 0.2), (P::PUSH, 0.4), (P::BEND1, 0.2)).echo("1/8 dot", 0.35, 0.18).hall(2.8, 0.28).level(7.3)));
    v.push(one(|| new("Plucks", "Dark tap for a hook").o(1, TRI, 0.0, 0.7, &[]).o(2, PULSE, -1.0, 0.4, &[(O::WIDTH, 0.2)]).f(LADDER, 520.0, 0.3, 0.3, 0.34).p(&[(P::AGE, 0.6)]).env(1, 0.0, 0.4, 0.0, 0.2).env(2, 0.0, 0.09, 0.0, 0.1).hands((P::HZ, 0.3), (P::RES, 0.35), (P::HZ, 0.25)).echo("1/4", 0.3, 0.14).hall(2.2, 0.22).level(14.8)));

    // ---- Chords and stabs ----
    v.push(one(|| new("Chords and stabs", "Minor in the basement").o(1, SAW, 0.0, 0.65, &[]).o(2, SAW, 0.0, 0.6, &[(O::SEMI, 3.0)]).o(3, SAW, 0.0, 0.6, &[(O::SEMI, 7.0)]).f(LADDER, 460.0, 0.4, 0.35, 0.46).env(1, 0.0, 0.3, 0.0, 0.15).env(2, 0.0, 0.16, 0.0, 0.1).hands((P::HZ, 0.3), (P::RES, 0.3), (P::HZ, 0.3)).echo("1/8 dot", 0.42, 0.22).hall(1.6, 0.16).level(16.9)));
    v.push(one(|| new("Chords and stabs", "Minor seventh, wide").o(1, PULSE, 0.0, 0.55, &[(O::WIDTH, 0.35), (O::SEMI, 3.0)]).o(2, SAW, 0.0, 0.5, &[(O::SEMI, 7.0)]).o(3, SAW, 0.0, 0.5, &[(O::SEMI, 10.0)]).stack(3.0, 0.34, 1.0).f(CASCADE, 1100.0, 0.1, 0.25, 0.3).p(&[(P::MODEL, CHIPS)]).env(1, 0.004, 1.0, 0.4, 0.4).env(2, 0.0, 0.5, 0.1, 0.3).hands((P::HZ, 0.3), (P::DETUNE, 0.3), (P::HZ, 0.25)).chorus(0.3).hall(2.0, 0.2).level(10.3)));
    v.push(one(|| new("Chords and stabs", "Rave whistle blows").o(1, SAW, 0.0, 0.6, &[]).o(2, SAW, 0.0, 0.6, &[(O::SEMI, 5.0)]).o(3, SAW, 0.0, 0.6, &[(O::SEMI, 9.0)]).stack(2.0, 0.44, 0.9).f(SCREAM, 2100.0, 0.4, 0.6, 0.2).p(&[(P::PUSH, 0.6)]).env(1, 0.0, 0.42, 0.0, 0.08).env(2, 0.0, 0.2, 0.0, 0.1).env(3, 0.0, 0.05, 0.0, 0.05).link(ENV3, P::TUNE, 0.06).hands((P::HZ, 0.25), (P::BACK, 0.45), (P::HZ, 0.25)).hall(1.4, 0.16).level(6.9)));
    v.push(one(|| new("Chords and stabs", "Dub steam").o(1, PULSE, 0.0, 0.6, &[(O::WIDTH, 0.4)]).o(2, SAW, 0.0, 0.5, &[(O::SEMI, 3.0)]).o(3, SAW, 0.0, 0.5, &[(O::SEMI, 10.0)]).f(RING_BAND, 650.0, 0.3, 0.2, 0.2).p(&[(P::NOISE, 0.12), (P::NOISE_KIND, 1.0)]).env(1, 0.0, 0.2, 0.0, 0.2).env(2, 0.0, 0.1, 0.0, 0.1).lfo(2, "Sine", Beat("4 bars"), &[]).link(LFO2, P::HZ, 0.1).hands((P::HZ, 0.3), (P::NOISE, 0.3), (P::HZ, 0.3))
        .rack(&[(C::DELAY, 1.0), (C::DELAY_KIND, 3.0), (C::DELAY_SYNC, 8.0), (C::DELAY_BACK, 0.68), (C::DELAY_MIX, 0.36)]).hall(3.0, 0.22).level(16.9)));

    // ---- Sequences ----
    v.push(one(|| new("Sequences", "Warehouse at four").o(1, SAW, -1.0, 0.75, &[]).bottom(0.5).f(DIODE, 260.0, 0.6, 0.45, 0.36).env(1, 0.0, 0.15, 0.0, 0.04).env(2, 0.0, 0.09, 0.0, 0.05).lfo(2, "Triangle", Beat("4 bars"), &[]).link(LFO2, P::HZ, 0.16).solo(1.0, 0.0).arp(8.0, "1/16", 1.0, 0.6, &[1.0, 0.5, 0.7, 0.9, 0.5, 0.8, 0.5, 0.6], &[0.0, 0.0, 0.0, 12.0, 0.0, 3.0, 0.0, -2.0]).hands((P::HZ, 0.3), (P::RES, 0.25), (P::HZ, 0.3)).echo("1/8 dot", 0.3, 0.1).level(16.0)));
    v.push(one(|| new("Sequences", "Stars on a grid").o(1, TRI, 1.0, 0.7, &[]).o(2, SINE, 2.0, 0.3, &[(O::SEMI, 7.0)]).f(CASCADE12, 3200.0, 0.1, 0.0, 0.1).env(1, 0.0, 0.25, 0.0, 0.3).env(2, 0.0, 0.1, 0.0, 0.1).arp(2.0, "1/16 T", 3.0, 0.7, &[1.0, 0.6, 0.8], &[0.0]).link(M1, P::HZ, 0.3).link(M2, at(2, O::LEVEL), 0.4).link(WHEEL, P::HZ, -0.3).echo("1/8", 0.45, 0.28).hall(3.0, 0.28).level(15.3)));
    v.push(one(|| new("Sequences", "Broken drum machine bass").o(1, PULSE, -1.0, 0.75, &[(O::WIDTH, 0.3)]).o(2, SAW, 0.0, 0.3, &[(O::SEMI, 7.0)]).f(SILVER, 380.0, 0.65, 0.4, 0.36).p(&[(P::PUSH, 0.4)]).env(1, 0.0, 0.18, 0.0, 0.04).env(2, 0.0, 0.1, 0.0, 0.05).lfo(2, "Chance", Beat("1/16"), &[]).link(LFO2, P::HZ, 0.14).solo(1.0, 0.0).arp(8.0, "1/16", 1.0, 0.5, &[1.0, 0.0, 0.0, 0.8, 0.0, 0.7, 0.0, 0.0, 0.9, 0.0, 0.6, 0.0], &[0.0, 0.0, 0.0, 0.0, 0.0, 12.0, 0.0, 0.0, -2.0])
        .hands((P::HZ, 0.3), (P::RES, 0.2), (P::HZ, 0.3)).level(19.9)));

    // ---- Effects ----
    v.push(one(|| new("Effects", "Climb for four bars").o(1, SAW, 0.0, 0.6, &[]).o(2, SAW, 0.0, 0.6, &[(O::FINE, 18.0)]).stack(3.0, 0.5, 1.0).f(LADDER, 240.0, 0.3, 0.3, 0.7).p(&[(P::NOISE, 0.25)]).env(1, 1.2, 0.1, 1.0, 0.4).env(2, 8.0, 0.1, 1.0, 0.5).link(ENV2, P::TUNE, 0.25).hands((P::HZ, 0.25), (P::NOISE, 0.4), (P::TUNE, 0.25)).hall(3.0, 0.25).level(10.0)));
    v.push(one(|| new("Effects", "Down the drain").o(1, SAW, 0.0, 0.6, &[]).o(2, PULSE, 0.0, 0.5, &[(O::FINE, 15.0), (O::WIDTH, 0.3)]).f(SCREAM, 260.0, 0.65, 0.4, 0.55).env(1, 0.0, 3.2, 0.0, 0.6).env(2, 0.0, 2.6, 0.0, 0.5).env(3, 0.0, 2.8, 0.0, 0.5).p(&[(P::TUNE, -18.0)]).link(ENV3, P::TUNE, 0.6).hands((P::HZ, 0.25), (P::RES, 0.2), (P::TUNE, 0.2)).echo("1/8", 0.45, 0.2).hall(3.2, 0.28).level(3.5)));
    v.push(one(|| new("Effects", "Steam valve").o(1, SAW, 0.0, 0.0, &[]).p(&[(P::NOISE, 0.9)]).f(CASCADE_BAND, 500.0, 0.55, 0.2, 0.6).env(1, 1.4, 0.05, 1.0, 0.15).env(2, 1.9, 0.1, 1.0, 0.2).lfo(2, "Fall", Beat("1/16"), &[]).via(LFO2, P::LEVEL, 0.2, M2).link(M1, P::RES, 0.25).link(WHEEL, P::HZ, 0.25).echo("1/8", 0.35, 0.18).hall(1.8, 0.2).level(1.6)));

    // ---- Drum hits ----
    v.push(one(|| new("Drum hits", "Round kick").o(1, SINE, -1.0, 1.0, &[]).f(LADDER12, 9000.0, 0.0, 0.1, 0.0).p(&[(P::PUSH, 0.5), (P::TOUCH, 0.4)]).env(1, 0.0, 0.34, 0.0, 0.08).env(3, 0.0, 0.05, 0.0, 0.04).link(ENV3, P::TUNE, 0.6).link(ENV3, P::NOISE, 0.12).solo(1.0, 0.0).hands((P::PUSH, 0.4), (P::NOISE, 0.4), (P::TUNE, 0.1)).level(7.3)));
    v.push(one(|| new("Drum hits", "Snare of static").o(1, TRI, 0.0, 0.7, &[]).o(2, SINE, 0.0, 0.5, &[(O::SEMI, 6.0)]).f(CASCADE_HIGH, 180.0, 0.1, 0.2, 0.0).p(&[(P::NOISE, 0.75), (P::BY_KEY, 0.5)]).env(1, 0.0, 0.18, 0.0, 0.08).env(3, 0.0, 0.03, 0.0, 0.03).link(ENV3, P::TUNE, 0.2).fx(1, fx::CLIP, 0.4, 0.5, 0.75, 0.7).fx(2, fx::ROOM, 0.3, 0.15, 0.6, 0.2).solo(1.0, 0.0).hands((P::HZ, 0.3), (P::NOISE, 0.25), (P::TUNE, 0.12)).level(19.5)));
    v.push(one(|| new("Drum hits", "Tom through a hose").o(1, SINE, -1.0, 0.95, &[]).o(2, TRI, -1.0, 0.4, &[(O::SEMI, 5.0)]).f(RING, 900.0, 0.3, 0.2, 0.2).env(1, 0.0, 0.5, 0.0, 0.12).env(2, 0.0, 0.08, 0.0, 0.05).env(3, 0.0, 0.16, 0.0, 0.1).link(ENV3, P::TUNE, 0.22).link(ENV2, P::NOISE, 0.35).solo(1.0, 0.0).hands((P::HZ, 0.3), (P::NOISE, 0.2), (P::TUNE, 0.15)).hall(0.9, 0.14).level(6.3)));
    v.push(one(|| new("Drum hits", "Hat from two bells").o(1, PULSE, 3.0, 0.6, &[(O::SEMI, 5.0), (O::KEYS, 0.0)]).o(2, PULSE, 3.0, 0.6, &[(O::SEMI, -3.0), (O::FINE, 37.0), (O::KEYS, 0.0)]).p(&[(P::RING, 0.9), (P::NOISE, 0.4), (P::BY_KEY, 0.2)]).f(SCREAM_HIGH, 6500.0, 0.2, 0.1, 0.0).env(1, 0.0, 0.08, 0.0, 0.05).solo(1.0, 0.0).hands((P::HZ, 0.1), (P::NOISE, 0.4), (P::HZ, -0.15)).level(11.9)));
}

/// Sirens and horns for the dance hall, and the keyboards of wedding singers.
#[rustfmt::skip]
fn parties(v: &mut Vec<Preset>) {
    const S: &str = "Sirens and horns";
    const SPEED: usize = LFO + L::N + L::RATE as usize;
    v.push(one(|| new(S, "Box siren, slow").o(1, PULSE, 0.0, 0.8, &[]).f(LADDER, 2600.0, 0.1, 0.2, 0.0).env(1, 0.003, 0.2, 1.0, 0.05).lfo(2, "Triangle", Hz(0.7), &[(L::MODE, 1.0)]).link(LFO2, P::TUNE, 0.13).solo(2.0, 0.02).link(M1, SPEED, 0.35).link(M2, P::HZ, -0.35).link(WHEEL, P::TUNE, 0.25).rack(&[(C::DELAY, 1.0), (C::DELAY_KIND, 3.0), (C::DELAY_SYNC, 8.0), (C::DELAY_BACK, 0.5), (C::DELAY_MIX, 0.2)]).level(8.4)));
    v.push(one(|| new(S, "Box siren, up and up").o(1, SAW, 0.0, 0.7, &[]).o(2, PULSE, 0.0, 0.4, &[(O::WIDTH, 0.3), (O::FINE, 5.0)]).f(CASCADE, 3000.0, 0.2, 0.2, 0.0).env(1, 0.003, 0.2, 1.0, 0.05).lfo(2, "Rise", Hz(2.6), &[(L::MODE, 1.0)]).link(LFO2, P::TUNE, 0.2).solo(2.0, 0.02).link(M1, SPEED, 0.35).link(M2, P::HZ, -0.35).link(WHEEL, P::TUNE, 0.25).echo("1/8 dot", 0.45, 0.22).level(13.6)));
    v.push(one(|| new(S, "Box siren, square").o(1, PULSE, 0.0, 0.8, &[(O::WIDTH, 0.5)]).f(DIODE, 2000.0, 0.35, 0.4, 0.0).env(1, 0.002, 0.2, 1.0, 0.04).lfo(2, "Square", Hz(3.4), &[(L::MODE, 1.0)]).link(LFO2, P::TUNE, 0.09).solo(2.0, 0.01).link(M1, SPEED, 0.35).link(M2, P::RES, 0.4).link(WHEEL, P::TUNE, 0.25).rack(&[(C::DELAY, 1.0), (C::DELAY_KIND, 3.0), (C::DELAY_SYNC, 7.0), (C::DELAY_BACK, 0.45), (C::DELAY_MIX, 0.18)]).level(10.6)));
    v.push(one(|| new(S, "Siren into the echo").o(1, SINE, 1.0, 0.8, &[]).o(2, TRI, 0.0, 0.3, &[]).f(LADDER12, 4200.0, 0.0, 0.2, 0.0).p(&[(P::PUSH, 0.5)]).env(1, 0.005, 0.45, 0.0, 0.1).env(3, 0.0, 0.6, 0.0, 0.2).lfo(2, "Triangle", Hz(5.5), &[(L::MODE, 1.0)]).link(LFO2, P::TUNE, 0.12).link(ENV3, SPEED, 0.2).solo(1.0, 0.0).link(M1, SPEED, 0.3).link(M2, at(2, O::LEVEL), 0.5).link(WHEEL, P::TUNE, 0.25)
        .rack(&[(C::DELAY, 1.0), (C::DELAY_KIND, 3.0), (C::DELAY_SYNC, 8.0), (C::DELAY_BACK, 0.78), (C::DELAY_MIX, 0.5)]).hall(2.4, 0.2).level(8.0)));
    v.push(one(|| new(S, "Police two streets away").o(1, SAW, 0.0, 0.65, &[]).o(2, SAW, 0.0, 0.5, &[(O::FINE, 12.0)]).f(CASCADE_BAND, 1100.0, 0.2, 0.2, 0.0).p(&[(P::MODEL, LOOSE), (P::AGE, 0.6)]).env(1, 0.4, 0.2, 1.0, 1.2).lfo(2, "Sine", Hz(0.28), &[(L::MODE, 1.0)]).link(LFO2, P::TUNE, 0.11).lfo(3, "Drift", Hz(0.3), &[]).link(LFO3, P::LEVEL, 0.06).solo(2.0, 0.1).link(M1, SPEED, 0.45).link(M2, P::HZ, -0.2).link(WHEEL, P::HZ, 0.3)
        .echo("1/4", 0.35, 0.2).hall(4.5, 0.5).level(8.0)));
    v.push(one(|| new(S, "Air horn, three notes").o(1, PULSE, 0.0, 0.7, &[(O::WIDTH, 0.22)]).o(2, PULSE, 0.0, 0.65, &[(O::WIDTH, 0.28), (O::SEMI, 4.0), (O::FINE, 9.0)]).o(3, PULSE, 0.0, 0.65, &[(O::WIDTH, 0.24), (O::SEMI, 7.0), (O::FINE, -11.0)]).f(CASCADE, 3400.0, 0.2, 0.6, 0.06).p(&[(P::PUSH, 0.75), (P::NOISE, 0.12), (P::TUNE, -5.0)]).env(1, 0.008, 0.2, 1.0, 0.22).env(2, 0.0, 0.15, 0.0, 0.1).env(3, 0.018, 0.1, 1.0, 0.3)
        .link(ENV3, P::TUNE, 0.104).solo(1.0, 0.0).hands((P::HZ, -0.35), (P::BACK, 0.45), (P::TUNE, 0.05)).fx(1, fx::CLIP, 0.5, 0.6, 0.7, 0.7).echo("1/8", 0.3, 0.15).hall(1.4, 0.16).level(0.5)));
    v.push(one(|| new(S, "Air horn, one short").o(1, PULSE, 0.0, 0.75, &[(O::WIDTH, 0.18)]).o(2, SAW, 0.0, 0.6, &[(O::FINE, 14.0)]).o(3, PULSE, 0.0, 0.55, &[(O::WIDTH, 0.4), (O::FINE, -13.0)]).f(LADDER, 2600.0, 0.3, 0.7, 0.14).p(&[(P::PUSH, 0.85), (P::NOISE, 0.15), (P::TUNE, -7.0)]).env(1, 0.006, 0.3, 0.0, 0.1).env(2, 0.0, 0.12, 0.0, 0.1).env(3, 0.012, 0.24, 0.0, 0.2).link(ENV3, P::TUNE, 0.146).solo(1.0, 0.0)
        .hands((P::HZ, -0.35), (P::BACK, 0.4), (P::TUNE, 0.05)).fx(1, fx::CLIP, 0.55, 0.7, 0.7, 0.8).echo("1/16", 0.35, 0.2).hall(1.8, 0.2).level(11.9)));
    v.push(one(|| new(S, "Laser, falling").o(1, SHARK, 0.0, 0.8, &[]).f(SCREAM, 1100.0, 0.5, 0.3, 0.3).env(1, 0.0, 0.4, 0.0, 0.1).env(2, 0.0, 0.25, 0.0, 0.1).env(3, 0.0, 0.2, 0.0, 0.1).p(&[(P::TUNE, -12.0)]).link(ENV3, P::TUNE, 0.75).solo(1.0, 0.0).link(M1, ENV + 2 * E::N + E::DECAY as usize, 0.15).link(M2, P::RES, 0.3).link(WHEEL, P::HZ, 0.25).echo("1/8", 0.5, 0.3).hall(1.6, 0.16).level(11.3)));
    v.push(one(|| new(S, "Alarm in the hall").o(1, PULSE, 1.0, 0.75, &[(O::WIDTH, 0.5)]).o(2, PULSE, 1.0, 0.5, &[(O::WIDTH, 0.2), (O::SEMI, 7.0)]).f(RING, 3800.0, 0.3, 0.4, 0.0).env(1, 0.002, 0.2, 1.0, 0.05).lfo(2, "Square", Hz(2.0), &[(L::MODE, 1.0)]).lfo(3, "Square", Hz(8.0), &[(L::MODE, 1.0)]).link(LFO2, P::TUNE, 0.042).link(LFO3, P::LEVEL, 0.09).solo(2.0, 0.0).link(M1, SPEED, 0.3).link(M2, at(2, O::LEVEL), 0.4).link(WHEEL, P::HZ, -0.35).hall(3.4, 0.4).level(2.2)));
    v.push(one(|| new(S, "Ship in the fog").o(1, SAW, -2.0, 0.75, &[]).o(2, PULSE, -2.0, 0.65, &[(O::WIDTH, 0.3), (O::FINE, 14.0)]).o(3, SAW, -2.0, 0.5, &[(O::SEMI, 7.0), (O::FINE, -8.0)]).f(LADDER, 420.0, 0.1, 0.55, 0.16).p(&[(P::NOISE, 0.1), (P::NOISE_KIND, 2.0), (P::PUSH, 0.5)]).env(1, 0.25, 0.4, 1.0, 0.9).env(2, 0.5, 0.6, 0.7, 0.6).env(3, 0.12, 0.1, 1.0, 1.0).p(&[(P::TUNE, -1.0)]).link(ENV3, P::TUNE, 0.021).solo(2.0, 0.1)
        .hands((P::HZ, 0.3), (P::NOISE, 0.4), (P::HZ, 0.35)).hall(6.0, 0.45).level(9.5)));

    const W: &str = "Wedding keyboards";
    v.push(one(|| new(W, "Clarinet out of a keyboard").o(1, PULSE, 0.0, 0.8, &[(O::WIDTH, 0.5)]).o(2, TRI, 0.0, 0.35, &[(O::FINE, 3.0)]).f(CASCADE, 1500.0, 0.15, 0.2, 0.1).p(&[(P::MODEL, CHIPS), (P::BY_KEY, 0.4), (P::NOISE, 0.05), (P::NOISE_KIND, 1.0)]).env(1, 0.018, 0.4, 0.9, 0.07).env(2, 0.01, 0.12, 0.2, 0.1).shake(5.8, 0.14, 0.7).solo(2.0, 0.03).link(PRESS, P::HZ, 0.15).link(M1, P::HZ, 0.3).link(M2, P::NOISE, 0.3).echo("1/16", 0.25, 0.16).hall(1.6, 0.18).level(9.4)));
    v.push(one(|| new(W, "Zurna out of a keyboard").o(1, PULSE, 0.0, 0.8, &[(O::WIDTH, 0.08)]).o(2, SAW, 0.0, 0.45, &[(O::FINE, 6.0)]).f(RING_BAND, 1900.0, 0.4, 0.5, 0.06).p(&[(P::BY_KEY, 0.2), (P::PUSH, 0.5), (P::NOISE, 0.06)]).env(1, 0.008, 0.3, 0.95, 0.05).env(2, 0.0, 0.1, 0.2, 0.1).shake(6.6, 0.2, 0.7).solo(2.0, 0.025).link(PRESS, P::HZ, 0.12).hands((P::HZ, 0.2), (P::RES, 0.3), (P::PUSH, 0.3)).echo("1/16", 0.3, 0.18).hall(1.2, 0.14).level(14.2)));
    v.push(one(|| new(W, "Fast fingers, half a tone apart").o(1, PULSE, 0.0, 0.7, &[(O::WIDTH, 0.35)]).o(2, SAW, 0.0, 0.45, &[(O::FINE, 7.0)]).f(CASCADE, 2400.0, 0.2, 0.3, 0.1).p(&[(P::MODEL, CHIPS), (P::TUNE, 0.5)]).env(1, 0.002, 0.3, 0.85, 0.06).env(2, 0.0, 0.15, 0.2, 0.1).lfo(2, "Square", Hz(11.0), &[(L::MODE, 1.0), (L::PHASE, 0.5)]).link(LFO2, P::TUNE, 0.010_42).link(WHEEL, P::TUNE, 0.010_42).via(LFO2, P::TUNE, 0.010_42, WHEEL).solo(2.0, 0.0)
        .link(M1, P::HZ, 0.3).link(M2, SPEED, 0.12).echo("1/16", 0.25, 0.15).hall(1.2, 0.12).level(12.5)));
    v.push(one(|| new(W, "Wedding lead, tight glide").o(1, SAW, 0.0, 0.75, &[]).o(2, SAW, 0.0, 0.6, &[(O::SEMI, 7.0), (O::SYNC, 1.0)]).f(LADDER, 3000.0, 0.15, 0.35, 0.1).p(&[(P::PUSH, 0.4)]).env(1, 0.002, 0.3, 0.9, 0.05).env(2, 0.0, 0.2, 0.2, 0.1).shake(6.2, 0.05, 0.8).solo(2.0, 0.022).link(PRESS, P::HZ, 0.12).link(M1, P::HZ, 0.25).link(M2, at(2, O::SEMI), 0.25).echo("1/16", 0.35, 0.2).hall(1.0, 0.1).level(10.5)));
    v.push(one(|| new(W, "Wedding lead, two of them").o(1, SAW, 0.0, 0.65, &[(O::FINE, -9.0)]).o(2, PULSE, 0.0, 0.6, &[(O::WIDTH, 0.3), (O::FINE, 10.0)]).o(3, SAW, -1.0, 0.45, &[]).stack(2.0, 0.42, 1.0).f(CASCADE12, 3600.0, 0.1, 0.25, 0.06).p(&[(P::MODEL, CHIPS)]).env(1, 0.004, 0.4, 0.9, 0.08).shake(5.6, 0.08, 0.7).solo(2.0, 0.035).link(M1, P::HZ, -0.35).link(M2, P::DETUNE, 0.3).link(PRESS, P::HZ, 0.12).chorus(0.3).echo("1/8", 0.25, 0.16).hall(1.4, 0.14).level(12.2)));
    v.push(one(|| new(W, "Violins from the arranger").o(1, SAW, 0.0, 0.65, &[]).o(2, SAW, 1.0, 0.45, &[(O::FINE, 7.0)]).stack(3.0, 0.36, 0.9).f(RING, 4200.0, 0.1, 0.1, 0.0).p(&[(P::MODEL, CLOCK), (P::HIGH_KIND, 2.0), (P::HIGH, 260.0)]).env(1, 0.05, 0.3, 0.95, 0.12).shake(6.0, 0.14, 0.6).solo(2.0, 0.04).link(M1, P::HZ, -0.35).link(M2, at(2, O::LEVEL), 0.35).echo("1/16", 0.25, 0.14).hall(1.8, 0.22).level(14.6)));
    v.push(one(|| new(W, "Tallava at midnight").o(1, SHARK, 0.0, 0.75, &[]).o(2, PULSE, -1.0, 0.5, &[(O::WIDTH, 0.42)]).f(LADDER, 850.0, 0.4, 0.45, 0.14).p(&[(P::PUSH, 0.5), (P::AGE, 0.5)]).env(1, 0.006, 0.4, 0.9, 0.09).env(2, 0.02, 0.35, 0.3, 0.15).shake(7.0, 0.3, 0.6).solo(2.0, 0.04).link(PRESS, P::HZ, 0.15).hands((P::HZ, 0.3), (P::RES, 0.3), (P::HZ, 0.1)).echo("1/8", 0.4, 0.24).hall(2.2, 0.24).level(12.1)));
    v.push(one(|| new(W, "Singer's answer").o(1, SAW, 0.0, 0.7, &[]).o(2, PULSE, 0.0, 0.45, &[(O::WIDTH, 0.2), (O::FINE, 5.0)]).f(CASCADE_BAND, 900.0, 0.62, 0.3, 0.12).p(&[(P::MODEL, CHIPS), (P::NOISE, 0.07), (P::NOISE_KIND, 1.0)]).env(1, 0.02, 0.4, 0.9, 0.1).env(2, 0.09, 0.3, 0.4, 0.2).env(3, 0.0, 0.09, 0.0, 0.05).link(ENV3, P::TUNE, -0.04).shake(5.9, 0.18, 0.6).solo(2.0, 0.04).link(PRESS, P::HZ, 0.15).hands((P::HZ, 0.2), (P::RES, 0.2), (P::HZ, 0.1)).echo("1/8", 0.3, 0.2).hall(1.8, 0.22).level(4.3)));
    v.push(one(|| new(W, "Quarter-tone lead").o(1, SAW, 0.0, 0.7, &[]).o(2, TRI, 1.0, 0.35, &[]).f(SILVER, 1700.0, 0.35, 0.3, 0.14).env(1, 0.003, 0.35, 0.85, 0.06).env(2, 0.0, 0.25, 0.25, 0.1).shake(5.6, 0.1, 0.0).solo(2.0, 0.03).link(M1, P::HZ, 0.3).link(M2, P::TUNE, -0.010_42).link(WHEEL, P::TUNE, 0.010_42).link(PRESS, P::HZ, 0.12).echo("1/16", 0.3, 0.18).hall(1.3, 0.14).level(18.5)));
    v.push(one(|| new(W, "Brass from the arranger").o(1, SAW, 0.0, 0.7, &[]).o(2, SAW, -1.0, 0.55, &[(O::FINE, 6.0)]).o(3, PULSE, 0.0, 0.4, &[(O::WIDTH, 0.3), (O::FINE, -7.0)]).f(LADDER, 650.0, 0.1, 0.4, 0.4).p(&[(P::PUSH, 0.35)]).env(1, 0.006, 0.4, 0.8, 0.07).env(2, 0.02, 0.25, 0.4, 0.1).env(3, 0.0, 0.05, 0.0, 0.05).link(ENV3, P::TUNE, -0.02).shake(5.5, 0.0, 0.6).solo(2.0, 0.02).link(VEL, P::BY_ENV, 0.12).link(M1, P::HZ, 0.3).link(M2, P::DRIVE, 0.4).echo("1/16", 0.2, 0.12).hall(1.1, 0.14).level(12.3)));
}

#[rustfmt::skip]
pub fn all() -> Vec<Preset> {
    let mut v = Vec::new();
    // ---- first impressions ----
    v.push(one(|| new("Pads", "Evening at the harbour").o(1, SAW, 0.0, 0.75, &[]).o(2, SAW, 0.0, 0.7, &[(O::FINE, 7.0)]).o(3, PULSE, -1.0, 0.45, &[(O::WIDTH, 0.4)]).f(CASCADE, 620.0, 0.22, 0.25, 0.32).p(&[(P::MODEL, CHIPS), (P::AGE, 0.45), (P::SPREAD, 0.7)])
        .env(1, 0.25, 1.5, 0.85, 1.4).env(2, 0.5, 2.2, 0.35, 1.5).lfo(2, "Triangle", Hz(0.35), &[]).link(LFO2, at(3, O::WIDTH), 0.25).link(M1, P::HZ, 0.35).link(M2, P::RES, 0.4).shake(5.2, 0.0, 0.3).link(PRESS, P::HZ, 0.2).chorus(0.55).hall(2.8, 0.22).level(3.0)));
    v.push(one(|| new("Bass", "Velvet hammer").o(1, SHARK, -1.0, 0.8, &[]).o(2, PULSE, -1.0, 0.6, &[(O::FINE, -6.0), (O::WIDTH, 0.42)]).o(3, TRI, -2.0, 0.7, &[]).f(LADDER, 210.0, 0.35, 0.45, 0.42).p(&[(P::COLOUR, 0.6), (P::PUSH, 0.4)]).env(1, 0.002, 0.9, 0.75, 0.12).env(2, 0.0, 0.32, 0.08, 0.15)
        .solo(2.0, 0.04).link(M1, P::HZ, 0.4).link(M2, P::DRIVE, 0.5).link(WHEEL, P::HZ, 0.25).link(VEL, P::BY_ENV, 0.12).level(8.1)));
    v.push(one(|| new("Leads", "Brass comet").o(1, SAW, 0.0, 0.8, &[]).o(2, SAW, 0.0, 0.75, &[(O::FINE, 9.0)]).o(3, SAW, -1.0, 0.5, &[(O::FINE, -5.0)]).f(LADDER, 1100.0, 0.28, 0.45, 0.3).p(&[(P::PUSH, 0.4)]).env(1, 0.004, 0.8, 0.85, 0.2).env(2, 0.02, 0.7, 0.45, 0.25).solo(2.0, 0.07).shake(5.6, 0.06, 0.6)
        .link(M1, P::HZ, 0.35).link(M2, P::BACK, 0.6).link(PRESS, P::HZ, 0.2).echo("1/8 dot", 0.35, 0.2).hall(1.8, 0.14).level(9.1)));
    v.push(one(|| new("Keys", "Corduroy").o(1, PULSE, 0.0, 0.75, &[(O::WIDTH, 0.35)]).o(2, SAW, 0.0, 0.5, &[(O::FINE, 5.0)]).f(CASCADE, 700.0, 0.2, 0.3, 0.38).p(&[(P::MODEL, CHIPS), (P::SPREAD, 0.6)]).env(1, 0.002, 1.8, 0.25, 0.35).env(2, 0.0, 0.7, 0.05, 0.3).link(VEL, P::BY_ENV, 0.15).link(M1, P::HZ, 0.35).link(M2, P::RES, 0.45)
        .shake(4.8, 0.0, 0.3).chorus(0.4).hall(1.5, 0.14).level(6.1)));

    // ---- Bass ----
    v.push(one(|| new("Bass", "Under the pedals").o(1, SAW, -2.0, 0.8, &[]).o(2, SAW, -2.0, 0.75, &[(O::FINE, 7.0)]).o(3, SAW, -1.0, 0.3, &[]).f(LADDER, 260.0, 0.2, 0.4, 0.2).p(&[(P::COLOUR, 0.7), (P::BY_KEY, 0.2)]).env(1, 0.01, 1.0, 0.9, 0.5).env(2, 0.03, 0.8, 0.4, 0.5).solo(2.0, 0.05).link(M1, P::HZ, 0.35).link(M2, P::DRIVE, 0.45).link(WHEEL, P::HZ, 0.3).level(7.9)));
    v.push(one(|| new("Bass", "Funk department").o(1, PULSE, -1.0, 0.8, &[(O::WIDTH, 0.3)]).o(2, SAW, -1.0, 0.5, &[]).f(LADDER, 190.0, 0.55, 0.35, 0.5).p(&[(P::COLOUR, 0.7)]).env(1, 0.0, 0.5, 0.4, 0.08).env(2, 0.0, 0.2, 0.0, 0.1).solo(1.0, 0.0).link(VEL, P::BY_ENV, 0.2).link(M1, P::HZ, 0.35).link(M2, P::RES, 0.3).link(WHEEL, P::HZ, 0.3).level(8.4)));
    v.push(one(|| new("Bass", "Silver worm").o(1, SAW, -1.0, 0.85, &[]).f(SILVER, 240.0, 0.8, 0.4, 0.4).p(&[(P::COLOUR, 0.6), (P::PUSH, 0.5)]).env(1, 0.0, 0.6, 0.5, 0.05).env(2, 0.0, 0.25, 0.0, 0.1).solo(2.0, 0.06).link(VEL, P::BY_ENV, 0.2).link(M1, P::HZ, 0.4).link(M2, P::DRIVE, 0.5).link(WHEEL, P::HZ, 0.35)
        .arp(5.0, "1/16", 1.0, 0.6, &[1.0, 0.6, 0.6, 1.0, 0.0, 0.7, 1.0, 0.6], &[0.0, 0.0, 12.0, 0.0, 0.0, 3.0, 0.0, -2.0]).level(10.7)));
    v.push(one(|| new("Bass", "Round corner").o(1, SINE, -1.0, 0.85, &[]).o(2, SUB, -1.0, 0.25, &[]).f(CASCADE, 420.0, 0.05, 0.15, 0.2).p(&[(P::MODEL, CHIPS)]).env(1, 0.002, 0.7, 0.8, 0.1).env(2, 0.0, 0.25, 0.1, 0.1).solo(2.0, 0.05).link(M1, at(2, O::LEVEL), 0.4).link(M2, P::PUSH, 0.6).link(WHEEL, P::HZ, 0.3).level(7.6)));
    v.push(one(|| new("Bass", "Rubber room").o(1, SUB, 0.0, 0.8, &[]).f(CASCADE, 170.0, 0.6, 0.25, 0.52).p(&[(P::MODEL, CLOCK), (P::COLOUR, 0.6)]).env(1, 0.0, 0.6, 0.3, 0.1).env(2, 0.0, 0.28, 0.0, 0.12).solo(1.0, 0.0).link(VEL, P::BY_ENV, 0.15).link(M1, P::HZ, 0.3).link(M2, P::RES, 0.25).link(WHEEL, P::HZ, 0.3).chorus(0.2).level(8.5)));
    v.push(one(|| new("Bass", "Scissors").o(1, PULSE, -1.0, 0.8, &[(O::WIDTH, 0.45)]).o(2, PULSE, 0.0, 0.5, &[(O::SEMI, 7.0), (O::SYNC, 1.0), (O::WIDTH, 0.3)]).f(SCREAM, 320.0, 0.72, 0.4, 0.42).env(1, 0.0, 0.7, 0.6, 0.07).env(2, 0.0, 0.3, 0.1, 0.1).solo(2.0, 0.03).link(ENV2, at(2, O::SEMI), 0.35).link(M1, P::HZ, 0.35).link(M2, P::BACK, 0.7).link(WHEEL, P::HZ, 0.3).level(6.2)));
    v.push(one(|| new("Bass", "Night bus").o(1, SAW, -1.0, 0.7, &[]).o(2, SAW, -1.0, 0.7, &[]).f(LADDER18, 300.0, 0.15, 0.5, 0.15).stack(4.0, 0.45, 0.5).p(&[(P::PUSH, 0.4)]).env(1, 0.003, 1.0, 0.9, 0.15).env(2, 0.0, 0.6, 0.3, 0.2).solo(2.0, 0.08).lfo(2, "Sine", Beat("1 bar"), &[]).link(LFO2, P::HZ, 0.12).link(M1, P::HZ, 0.4).link(M2, P::DETUNE, 0.4).link(WHEEL, P::HZ, 0.3).level(7.9)));
    v.push(one(|| new("Bass", "Wooden stairs").o(1, TRI, -1.0, 0.85, &[]).o(2, PULSE, 0.0, 0.18, &[(O::WIDTH, 0.12)]).f(LADDER, 380.0, 0.1, 0.25, 0.35).env(1, 0.0, 0.55, 0.0, 0.1).env(2, 0.0, 0.09, 0.0, 0.1).solo(1.0, 0.0).link(VEL, P::BY_ENV, 0.25).link(M1, P::HZ, 0.35).link(M2, at(2, O::LEVEL), 0.4).link(WHEEL, P::HZ, 0.25).level(11.0)));
    v.push(one(|| new("Bass", "Generator hall").o(1, SAW, -2.0, 0.8, &[]).o(2, PULSE, -1.0, 0.5, &[(O::FINE, 12.0), (O::WIDTH, 0.2)]).f(DIODE, 420.0, 0.45, 0.6, 0.2).p(&[(P::MODEL, LOOSE), (P::PUSH, 0.6), (P::COLOUR, 0.5), (P::BACK, 0.3)]).env(1, 0.004, 1.0, 1.0, 0.2).env(2, 0.0, 0.8, 0.3, 0.2).solo(2.0, 0.06).link(M1, P::HZ, 0.35).link(M2, P::BACK, 0.5).link(WHEEL, at(2, O::WIDTH), 0.4).level(8.6)));

    // ---- Leads ----
    v.push(one(|| new("Leads", "Lone whistle").o(1, SINE, 1.0, 0.8, &[]).o(2, TRI, 1.0, 0.2, &[(O::FINE, 4.0)]).f(LADDER, 3800.0, 0.0, 0.1, 0.0).p(&[(P::NOISE, 0.14), (P::NOISE_KIND, 1.0)]).env(1, 0.04, 0.5, 0.9, 0.18).solo(2.0, 0.12).shake(5.4, 0.18, 0.5).link(M1, at(2, O::LEVEL), 0.6).link(M2, P::NOISE, 0.4).echo("1/4", 0.35, 0.25).hall(2.6, 0.25).level(7.4)));
    v.push(one(|| new("Leads", "Torn sync").o(1, SAW, 0.0, 0.15, &[]).o(2, SAW, 0.0, 0.85, &[(O::SYNC, 1.0), (O::SEMI, 5.0)]).f(LADDER, 5200.0, 0.1, 0.35, 0.0).env(1, 0.002, 0.8, 0.85, 0.15).env(3, 0.0, 0.7, 0.2, 0.2).solo(2.0, 0.05).link(ENV3, at(2, O::FINE), 0.5).link(ENV3, at(2, O::OCTAVE), 0.32).shake(5.8, 0.0, 0.5).link(M1, P::HZ, -0.35).link(M2, at(2, O::SEMI), 0.4).link(PRESS, at(2, O::SEMI), 0.3)
        .echo("1/8", 0.35, 0.18).level(9.9)));
    v.push(one(|| new("Leads", "Square dance").o(1, PULSE, 0.0, 0.85, &[(O::WIDTH, 0.5)]).o(2, PULSE, 0.0, 0.3, &[(O::WIDTH, 0.25), (O::FINE, 6.0)]).f(CASCADE, 2300.0, 0.15, 0.2, 0.12).p(&[(P::MODEL, CHIPS)]).env(1, 0.002, 0.4, 0.8, 0.1).env(2, 0.0, 0.3, 0.2, 0.1).solo(2.0, 0.06).shake(5.3, 0.05, 0.5).link(M1, P::HZ, 0.3).link(M2, at(1, O::WIDTH), 0.4).link(PRESS, P::HZ, 0.2).echo("1/8 dot", 0.3, 0.2).hall(1.6, 0.12).level(10.2)));
    v.push(one(|| new("Leads", "Copper wasp").o(1, PULSE, 0.0, 0.8, &[(O::WIDTH, 0.2)]).o(2, SAW, 1.0, 0.4, &[(O::FINE, -8.0)]).f(SCREAM_BOTH, 1600.0, 0.75, 0.5, 0.25).p(&[(P::MODEL, LOOSE), (P::COLOUR, 0.4)]).env(1, 0.002, 0.6, 0.8, 0.12).env(2, 0.0, 0.4, 0.3, 0.15).solo(2.0, 0.05).shake(6.1, 0.06, 0.5).lfo(2, "Triangle", Hz(0.6), &[]).link(LFO2, at(1, O::WIDTH), 0.2).link(M1, P::HZ, 0.3).link(M2, P::RES, 0.25)
        .link(PRESS, P::HZ, 0.2).echo("1/8", 0.3, 0.16).level(7.6)));
    v.push(one(|| new("Leads", "Six fathers").o(1, SAW, 0.0, 0.75, &[]).o(2, SAW, 0.0, 0.6, &[(O::FINE, 6.0)]).f(CASCADE, 3000.0, 0.1, 0.3, 0.15).stack(6.0, 0.5, 0.9).p(&[(P::MODEL, CHIPS)]).env(1, 0.003, 0.8, 0.9, 0.3).env(2, 0.0, 0.6, 0.3, 0.3).solo(2.0, 0.08).shake(5.5, 0.0, 0.4).link(M1, P::HZ, 0.3).link(M2, P::DETUNE, 0.4).link(PRESS, P::HZ, 0.15).echo("1/8 dot", 0.35, 0.2).hall(2.2, 0.2).level(11.0)));
    v.push(one(|| new("Leads", "Glass cutter").o(1, SHARK, 0.0, 0.7, &[]).o(2, SINE, 1.0, 0.0, &[(O::SEMI, 7.0)]).f(RING, 3400.0, 0.55, 0.3, 0.2).p(&[(P::BEND1, 0.45)]).env(1, 0.002, 0.6, 0.7, 0.2).env(2, 0.0, 0.5, 0.2, 0.2).env(3, 0.0, 0.5, 0.15, 0.2).link(ENV3, P::BEND1, 0.3).solo(2.0, 0.04).shake(5.7, 0.0, 0.5).link(M1, P::HZ, 0.3).link(M2, P::BEND1, 0.4).link(PRESS, P::BEND1, 0.2).echo("1/8", 0.35, 0.2).hall(1.5, 0.12).level(12.3)));
    v.push(one(|| new("Leads", "Fuzzy uncle").o(1, SAW, 0.0, 0.8, &[]).o(2, PULSE, -1.0, 0.6, &[(O::WIDTH, 0.4)]).f(DIODE, 1500.0, 0.5, 0.85, 0.2).p(&[(P::PUSH, 0.8), (P::BACK, 0.35), (P::COLOUR, 0.6)]).env(1, 0.003, 0.7, 0.9, 0.2).env(2, 0.0, 0.5, 0.3, 0.2).solo(2.0, 0.09).shake(5.2, 0.08, 0.6).link(M1, P::HZ, 0.3).link(M2, P::BACK, 0.4).link(PRESS, P::HZ, 0.15).echo("1/4", 0.35, 0.2).hall(1.6, 0.12).level(6.1)));
    v.push(one(|| new("Leads", "Paper aeroplane").o(1, TRI, 0.0, 0.8, &[(O::WIDTH, 0.25)]).o(2, PULSE, 0.0, 0.3, &[(O::WIDTH, 0.5), (O::FINE, 3.0)]).f(CASCADE12, 1500.0, 0.25, 0.1, 0.15).p(&[(P::MODEL, CHIPS)]).env(1, 0.02, 0.5, 0.8, 0.2).env(2, 0.02, 0.4, 0.3, 0.2).solo(2.0, 0.06).shake(5.0, 0.1, 0.4).link(M1, P::HZ, 0.35).link(M2, at(2, O::LEVEL), 0.5).link(PRESS, P::HZ, 0.2).chorus(0.35).hall(2.2, 0.22).level(14.0)));

    // ---- Keys ----
    v.push(one(|| new("Keys", "Basement clav").o(1, PULSE, 0.0, 0.85, &[(O::WIDTH, 0.14)]).o(2, PULSE, 0.0, 0.4, &[(O::WIDTH, 0.3)]).f(RING_BAND, 1300.0, 0.35, 0.3, 0.3).p(&[(P::MODEL, CHIPS), (P::HIGH_KIND, 1.0), (P::HIGH, 180.0)]).env(1, 0.0, 0.9, 0.0, 0.06).env(2, 0.0, 0.2, 0.0, 0.1).link(VEL, P::BY_ENV, 0.25).link(M1, P::HZ, 0.3).link(M2, P::DRIVE, 0.5).link(WHEEL, P::HZ, 0.3).fx(1, fx::CLIP, 0.3, 0.3, 0.8, 1.0).level(12.1)));
    v.push(one(|| new("Keys", "Hollow organ").o(1, PULSE, 0.0, 0.7, &[]).o(2, SINE, 1.0, 0.55, &[]).o(3, SINE, -1.0, 0.7, &[]).f(CASCADE, 1900.0, 0.05, 0.2, 0.08).p(&[(P::MODEL, CLOCK), (P::TOUCH, 0.1)]).env(1, 0.002, 0.2, 0.95, 0.06).env(2, 0.0, 0.08, 0.0, 0.1).shake(6.2, 0.0, 0.25).link(M1, P::HZ, 0.35).link(M2, at(2, O::LEVEL), 0.3).fx(1, fx::COPIES, 0.7, 0.3, 0.3, 0.5).hall(1.8, 0.18).level(-1.5)));
    v.push(one(|| new("Keys", "Electric orchard").o(1, TRI, 0.0, 0.8, &[]).o(2, SINE, 2.0, 0.25, &[(O::SEMI, 7.0)]).f(LADDER12, 1500.0, 0.05, 0.3, 0.25).env(1, 0.0, 2.6, 0.0, 0.4).env(2, 0.0, 0.5, 0.0, 0.3).env(3, 0.0, 0.18, 0.0, 0.1).link(ENV3, at(2, O::LEVEL), 0.35).link(VEL, P::BY_ENV, 0.2).link(M1, P::HZ, 0.35).link(M2, at(2, O::LEVEL), 0.3).lfo(2, "Sine", Hz(4.4), &[]).via(LFO2, P::LEVEL, 0.12, WHEEL).chorus(0.4).hall(1.7, 0.16).level(4.4)));
    v.push(one(|| new("Keys", "Stage left").o(1, SAW, 0.0, 0.7, &[]).o(2, SAW, 0.0, 0.7, &[(O::FINE, 8.0)]).f(CASCADE, 1500.0, 0.12, 0.3, 0.3).p(&[(P::MODEL, CHIPS), (P::SPREAD, 0.8)]).env(1, 0.002, 1.2, 0.5, 0.25).env(2, 0.0, 0.5, 0.15, 0.25).link(VEL, P::BY_ENV, 0.15).link(M1, P::HZ, 0.3).link(M2, P::RES, 0.4).shake(5.0, 0.0, 0.3).chorus(0.35).hall(1.9, 0.18).level(4.7)));
    v.push(one(|| new("Keys", "Toy piano room").o(1, PULSE, 1.0, 0.7, &[(O::WIDTH, 0.4)]).o(2, SINE, 3.0, 0.2, &[(O::SEMI, 4.0)]).f(RING, 2600.0, 0.3, 0.1, 0.25).p(&[(P::MODEL, LOOSE), (P::AGE, 0.6)]).env(1, 0.0, 0.8, 0.0, 0.3).env(2, 0.0, 0.15, 0.0, 0.1).link(CHANCE, P::TUNE, 0.004).link(VEL, P::BY_ENV, 0.2).link(M1, P::HZ, 0.3).link(M2, at(2, O::LEVEL), 0.4).link(WHEEL, P::HZ, 0.2).hall(1.4, 0.2).level(10.2)));
    v.push(one(|| new("Keys", "Slow lullaby").o(1, SINE, 0.0, 0.75, &[]).o(2, TRI, 1.0, 0.4, &[(O::FINE, 5.0)]).f(CASCADE, 1100.0, 0.05, 0.1, 0.2).p(&[(P::SPREAD, 0.7)]).env(1, 0.02, 2.2, 0.3, 0.9).env(2, 0.0, 1.0, 0.1, 0.8).shake(3.8, 0.03, 0.2).link(M1, P::HZ, 0.35).link(M2, at(2, O::LEVEL), 0.3).echo("1/4", 0.4, 0.22).hall(3.0, 0.3).level(3.8)));

    // ---- Brass and strings ----
    v.push(one(|| new("Brass and strings", "Town hall brass").o(1, SAW, 0.0, 0.75, &[]).o(2, SAW, 0.0, 0.7, &[(O::FINE, -7.0)]).f(CASCADE, 420.0, 0.1, 0.35, 0.42).p(&[(P::MODEL, CHIPS), (P::AGE, 0.5), (P::SPREAD, 0.5)]).env(1, 0.02, 0.6, 0.9, 0.2).env(2, 0.06, 0.6, 0.55, 0.25).link(VEL, P::BY_ENV, 0.12).link(M1, P::HZ, 0.3).link(M2, P::DRIVE, 0.45).shake(5.2, 0.0, 0.3).link(PRESS, P::HZ, 0.15).hall(1.9, 0.2).level(2.3)));
    v.push(one(|| new("Brass and strings", "Poly parade").o(1, SAW, 0.0, 0.75, &[]).o(2, PULSE, 0.0, 0.6, &[(O::FINE, 9.0), (O::WIDTH, 0.35)]).o(3, SAW, -1.0, 0.35, &[]).f(LADDER, 700.0, 0.12, 0.4, 0.38).stack(2.0, 0.35, 0.8).env(1, 0.006, 0.7, 0.8, 0.25).env(2, 0.025, 0.5, 0.4, 0.3).link(VEL, P::BY_ENV, 0.12).link(M1, P::HZ, 0.3).link(M2, P::DETUNE, 0.4).shake(5.4, 0.0, 0.3).hall(1.8, 0.18).level(3.1)));
    v.push(one(|| new("Brass and strings", "Paper strings").o(1, SAW, 0.0, 0.7, &[]).o(2, SAW, 1.0, 0.4, &[(O::FINE, 5.0)]).f(CASCADE_HIGH, 240.0, 0.1, 0.1, 0.0).p(&[(P::MODEL, CLOCK), (P::BY_KEY, 0.5)]).env(1, 0.12, 0.8, 0.9, 0.5).fx(1, fx::COPIES, 0.45, 0.6, 0.6, 0.75).link(M1, P::HZ, 0.35).link(M2, at(2, O::LEVEL), 0.35).shake(5.6, 0.02, 0.25).hall(2.4, 0.25).level(7.4)));
    v.push(one(|| new("Brass and strings", "Ensemble street").o(1, SAW, 0.0, 0.65, &[]).o(2, SAW, 1.0, 0.55, &[]).f(LADDER12, 4200.0, 0.0, 0.1, 0.0).p(&[(P::MODEL, CLOCK), (P::HIGH_KIND, 1.0), (P::HIGH, 160.0)]).env(1, 0.18, 0.5, 1.0, 0.7).fx(1, fx::COPIES, 0.62, 0.75, 0.4, 0.8).fx(2, fx::PHASER, 0.12, 0.6, 0.3, 0.35).link(M1, P::HZ, -0.35).link(M2, at(2, O::LEVEL), 0.3).link(WHEEL, P::HIGH, 0.4).hall(2.2, 0.22).level(4.6)));
    v.push(one(|| new("Brass and strings", "Low quartet").o(1, SAW, -1.0, 0.8, &[]).o(2, SAW, -1.0, 0.7, &[(O::FINE, 8.0)]).f(LADDER18, 900.0, 0.1, 0.2, 0.14).stack(2.0, 0.3, 0.8).env(1, 0.16, 0.8, 0.9, 0.4).env(2, 0.3, 1.0, 0.6, 0.4).shake(5.1, 0.08, 0.3).link(M1, P::HZ, 0.35).link(M2, P::DETUNE, 0.4).link(PRESS, P::HZ, 0.2).hall(2.3, 0.24).level(1.4)));

    // ---- Pads ----
    v.push(one(|| new("Pads", "Snow on the line").o(1, TRI, 0.0, 0.7, &[]).o(2, SINE, 1.0, 0.5, &[(O::FINE, 6.0)]).f(RING_NOTCH, 900.0, 0.4, 0.1, 0.1).p(&[(P::NOISE, 0.13), (P::NOISE_KIND, 1.0), (P::SPREAD, 0.9)]).env(1, 0.9, 1.0, 0.9, 2.4).env(2, 1.5, 2.0, 0.5, 2.0).lfo(2, "Sine", Hz(0.11), &[]).link(LFO2, P::HZ, 0.25).link(M1, P::NOISE, 0.35).link(M2, P::RES, 0.4).shake(4.5, 0.0, 0.2).hall(4.0, 0.35).level(2.3)));
    v.push(one(|| new("Pads", "Wide valley").o(1, SAW, 0.0, 0.7, &[]).o(2, PULSE, 0.0, 0.5, &[(O::WIDTH, 0.35)]).f(LADDER, 800.0, 0.15, 0.25, 0.18).stack(2.0, 0.4, 1.0).env(1, 0.7, 1.5, 0.9, 2.0).env(2, 1.2, 2.5, 0.5, 2.0).lfo(2, "Triangle", Hz(0.25), &[]).link(LFO2, at(2, O::WIDTH), 0.25).link(M1, P::HZ, 0.35).link(M2, P::DETUNE, 0.35).shake(5.0, 0.0, 0.25).hall(3.2, 0.28).level(6.3)));
    v.push(one(|| new("Pads", "Rust and honey").o(1, SHARK, 0.0, 0.75, &[]).o(2, SAW, -1.0, 0.55, &[(O::FINE, 10.0)]).f(SWEEP, 1100.0, 0.45, 0.25, 0.1).p(&[(P::MODEL, LOOSE), (P::AGE, 0.7), (P::COLOUR, 0.35), (P::SPREAD, 0.7)]).env(1, 0.5, 1.0, 0.95, 1.8).env(2, 1.0, 2.0, 0.4, 1.5).lfo(2, "Sine", Hz(0.16), &[]).link(LFO2, P::COLOUR, 0.4).link(M1, P::HZ, 0.35).link(M2, P::RES, 0.35).shake(4.6, 0.03, 0.25)
        .chorus(0.35).hall(3.0, 0.26).level(4.5)));
    v.push(one(|| new("Pads", "Choir of valves").o(1, PULSE, 0.0, 0.7, &[(O::WIDTH, 0.5)]).o(2, SAW, 0.0, 0.5, &[(O::FINE, 6.0)]).f(CASCADE_BAND, 900.0, 0.45, 0.25, 0.05).stack(2.0, 0.35, 0.9).env(1, 0.45, 1.0, 0.9, 1.3).lfo(2, "Drift", Hz(0.5), &[]).link(LFO2, P::HZ, 0.12).link(M1, P::HZ, 0.3).link(M2, P::RES, 0.3).shake(5.3, 0.04, 0.25).hall(3.4, 0.32).level(-1.7)));
    v.push(one(|| new("Pads", "Moss").o(1, SUB, 0.0, 0.7, &[]).o(2, TRI, 0.0, 0.6, &[(O::FINE, 7.0)]).f(CASCADE, 360.0, 0.2, 0.2, 0.15).p(&[(P::MODEL, CHIPS), (P::SPREAD, 0.8), (P::NOISE, 0.08), (P::NOISE_KIND, 1.0)]).env(1, 0.6, 1.2, 0.9, 1.6).env(2, 1.4, 2.0, 0.4, 1.4).link(M1, P::HZ, 0.4).link(M2, P::NOISE, 0.35).shake(4.7, 0.0, 0.2).chorus(0.45).hall(2.8, 0.26).level(5.6)));
    v.push(one(|| new("Pads", "Ice rink").o(1, PULSE, 1.0, 0.6, &[(O::WIDTH, 0.3)]).o(2, SAW, 0.0, 0.55, &[]).f(SCREAM_HIGH, 700.0, 0.5, 0.15, 0.1).p(&[(P::SPREAD, 1.0), (P::MODEL, CHIPS)]).env(1, 0.35, 1.0, 0.85, 1.6).env(2, 0.8, 1.5, 0.4, 1.5).lfo(2, "Triangle", Hz(0.3), &[]).link(LFO2, at(1, O::WIDTH), 0.3).link(M1, P::HZ, 0.3).link(M2, P::RES, 0.3).shake(5.0, 0.0, 0.25).echo("1/4", 0.4, 0.2).hall(3.6, 0.32).level(3.9)));

    // ---- Plucks ----
    v.push(one(|| new("Leads", "Marching wire").o(1, BOTH, 0.0, 0.75, &[(O::WIDTH, 0.35)]).o(2, SHARK, -1.0, 0.5, &[(O::FINE, 7.0)]).f(LADDER, 1700.0, 0.2, 0.6, 0.18).p(&[(P::PUSH, 0.5)]).env(1, 0.003, 0.6, 0.85, 0.15).env(2, 0.0, 0.5, 0.3, 0.2).solo(2.0, 0.06).shake(5.8, 0.05, 0.5).link(M1, P::HZ, 0.3).link(M2, at(1, O::WIDTH), 0.4).link(PRESS, P::HZ, 0.2).echo("1/8", 0.3, 0.16).hall(1.6, 0.12).level(9.1)));
    v.push(one(|| new("Keys", "Late show").o(1, PULSE, 0.0, 0.6, &[(O::WIDTH, 0.45)]).o(2, TRI, 0.0, 0.7, &[(O::FINE, 4.0)]).f(CASCADE12, 900.0, 0.15, 0.2, 0.3).p(&[(P::MODEL, CHIPS), (P::SPREAD, 0.5)]).env(1, 0.002, 1.6, 0.3, 0.4).env(2, 0.0, 0.9, 0.1, 0.4).lfo(2, "Sine", Hz(5.6), &[]).link(LFO2, P::WIDTH, 0.2).link(LFO2, P::LEVEL, 0.03).link(VEL, P::BY_ENV, 0.2).link(M1, P::HZ, 0.35).link(M2, P::DRIVE, 0.5).shake(4.6, 0.0, 0.3).chorus(0.35).hall(1.8, 0.18).level(6.8)));
    v.push(one(|| new("Pads", "Low tide").o(1, SAW, -1.0, 0.7, &[]).o(2, SAW, 0.0, 0.5, &[(O::FINE, -6.0)]).f(LADDER, 300.0, 0.35, 0.3, 0.12).p(&[(P::SPREAD, 0.9), (P::AGE, 0.5)]).env(1, 0.8, 1.0, 1.0, 2.2).env(2, 1.5, 2.0, 0.5, 2.0).lfo(2, "Sine", Beat("4 bars"), &[]).link(LFO2, P::HZ, 0.3).link(M1, P::HZ, 0.35).link(M2, P::RES, 0.35).shake(4.8, 0.0, 0.25).chorus(0.3).hall(3.4, 0.3).level(8.6)));
    v.push(one(|| new("Effects", "Wrong number").o(1, PULSE, 1.0, 0.6, &[]).o(2, SINE, 0.0, 0.0, &[(O::KEYS, 0.0), (O::OCTAVE, 2.0)]).f(RING_BAND, 1900.0, 0.5, 0.4, 0.0).p(&[(P::BEND1, 0.55), (P::MODEL, CLOCK)]).env(1, 0.0, 0.3, 0.9, 0.05).lfo(2, "Square", Beat("1/16"), &[]).lfo(3, "Chance", Beat("1/8"), &[]).link(LFO2, P::TUNE, 0.12).link(LFO3, at(2, O::SEMI), 0.6).link(M1, P::HZ, 0.3).link(M2, P::BEND1, 0.4).link(WHEEL, P::HZ, 0.3).echo("1/8 dot", 0.4, 0.25).level(7.4)));
    v.push(one(|| new("Plucks", "Tangerine").o(1, SAW, 0.0, 0.75, &[]).o(2, PULSE, 0.0, 0.5, &[(O::FINE, 7.0), (O::WIDTH, 0.3)]).f(LADDER, 380.0, 0.3, 0.3, 0.5).p(&[(P::SPREAD, 0.6)]).env(1, 0.0, 0.6, 0.0, 0.3).env(2, 0.0, 0.17, 0.0, 0.2).link(VEL, P::BY_ENV, 0.15).link(M1, P::HZ, 0.35).link(M2, P::RES, 0.4).link(WHEEL, P::HZ, 0.25).echo("1/8 dot", 0.45, 0.28).hall(1.8, 0.2).level(13.4)));
    v.push(one(|| new("Plucks", "Bamboo").o(1, TRI, 0.0, 0.85, &[]).o(2, SINE, 1.0, 0.0, &[(O::SEMI, 5.0)]).f(LADDER, 1200.0, 0.1, 0.2, 0.3).p(&[(P::BEND1, 0.0), (P::NOISE, 0.12)]).env(1, 0.0, 0.45, 0.0, 0.2).env(2, 0.0, 0.08, 0.0, 0.1).env(3, 0.0, 0.03, 0.0, 0.05).link(ENV3, P::BEND1, 0.5).link(ENV2, P::NOISE, 0.25).link(VEL, P::BY_ENV, 0.2).link(M1, P::HZ, 0.3).link(M2, P::BEND1, 0.3).link(WHEEL, P::HZ, 0.2).hall(1.7, 0.2).level(12.1)));
    v.push(one(|| new("Plucks", "Clean spoon").o(1, PULSE, 0.0, 0.75, &[(O::WIDTH, 0.18)]).f(RING, 1000.0, 0.62, 0.15, 0.35).p(&[(P::MODEL, CHIPS), (P::SPREAD, 0.7)]).env(1, 0.0, 0.5, 0.0, 0.25).env(2, 0.0, 0.12, 0.0, 0.1).link(OTHER, P::HZ, 0.04).link(VEL, P::BY_ENV, 0.2).link(M1, P::HZ, 0.3).link(M2, P::RES, 0.25).link(WHEEL, P::HZ, 0.25).echo("1/16", 0.35, 0.2).hall(1.5, 0.18).level(10.2)));
    v.push(one(|| new("Plucks", "Wire sculpture").o(1, SAW, 0.0, 0.6, &[]).o(2, SAW, 1.0, 0.5, &[(O::SEMI, 7.0), (O::FINE, 3.0)]).f(DIODE, 700.0, 0.6, 0.3, 0.42).p(&[(P::COLOUR, 0.6), (P::SPREAD, 0.7)]).env(1, 0.0, 0.7, 0.0, 0.35).env(2, 0.0, 0.2, 0.0, 0.2).link(VEL, P::BY_ENV, 0.2).link(M1, P::HZ, 0.3).link(M2, P::RES, 0.3).link(WHEEL, P::HZ, 0.25).echo("1/8", 0.4, 0.25).hall(2.0, 0.2).level(14.5)));
    v.push(one(|| new("Plucks", "Disco string").o(1, SAW, 0.0, 0.8, &[]).o(2, SAW, 1.0, 0.6, &[(O::FINE, 6.0)]).f(CASCADE, 1300.0, 0.25, 0.3, 0.4).stack(2.0, 0.4, 0.9).p(&[(P::MODEL, CHIPS)]).env(1, 0.0, 0.35, 0.1, 0.18).env(2, 0.0, 0.18, 0.0, 0.15).link(VEL, P::BY_ENV, 0.15).link(M1, P::HZ, 0.3).link(M2, P::DETUNE, 0.35).link(WHEEL, P::HZ, 0.25).chorus(0.3).hall(1.6, 0.18).level(12.5)));

    // ---- Sequences ----
    v.push(one(|| new("Sequences", "Motorway at four").o(1, SAW, -1.0, 0.8, &[]).o(2, PULSE, -1.0, 0.6, &[(O::FINE, 5.0), (O::WIDTH, 0.4)]).f(LADDER, 340.0, 0.45, 0.35, 0.38).p(&[(P::COLOUR, 0.5)]).env(1, 0.0, 0.25, 0.3, 0.08).env(2, 0.0, 0.16, 0.0, 0.1).solo(1.0, 0.0).arp(8.0, "1/16", 1.0, 0.5, &[1.0, 0.6, 0.7, 0.6, 0.9, 0.6, 0.7, 0.8], &[0.0, 0.0, 12.0, 0.0, 7.0, 0.0, 10.0, 0.0])
        .lfo(2, "Triangle", Beat("4 bars"), &[]).link(LFO2, P::HZ, 0.2).link(M1, P::HZ, 0.35).link(M2, P::RES, 0.35).link(WHEEL, P::HZ, 0.3).echo("1/8 dot", 0.45, 0.28).hall(1.6, 0.12).level(12.7)));
    v.push(one(|| new("Sequences", "Laser hopscotch").o(1, PULSE, 0.0, 0.75, &[(O::WIDTH, 0.25)]).f(RING, 900.0, 0.75, 0.2, 0.4).p(&[(P::MODEL, CHIPS), (P::SPREAD, 0.8)]).env(1, 0.0, 0.18, 0.0, 0.1).env(2, 0.0, 0.1, 0.0, 0.08).arp(2.0, "1/16", 3.0, 0.4, &[1.0, 0.0, 0.7, 0.8, 0.0, 0.9, 0.6, 0.0], &[0.0]).link(CHANCE, P::HZ, 0.1).link(M1, P::HZ, 0.3).link(M2, P::RES, 0.15).link(WHEEL, P::HZ, 0.3).fx(1, fx::CLIP, 0.3, 0.3, 0.8, 1.0).echo("1/8 dot", 0.5, 0.3).hall(1.8, 0.16).level(12.1)));
    v.push(one(|| new("Sequences", "Clockwork cat").o(1, SUB, 0.0, 0.75, &[]).f(CASCADE, 420.0, 0.4, 0.3, 0.42).p(&[(P::MODEL, CLOCK)]).env(1, 0.0, 0.22, 0.2, 0.08).env(2, 0.0, 0.14, 0.0, 0.08).arp(0.0, "1/16", 2.0, 0.45, &[1.0, 0.6, 0.6, 0.9, 0.6, 0.6, 0.9, 0.6], &[0.0]).lfo(2, "Sine", Hz(0.08), &[]).link(LFO2, P::HZ, 0.2).link(M1, P::HZ, 0.35).link(M2, P::RES, 0.35).link(WHEEL, P::HZ, 0.3).chorus(0.4).echo("1/8", 0.3, 0.18).level(16.4)));
    v.push(one(|| new("Sequences", "Broken lift").o(1, SAW, 0.0, 0.6, &[]).o(2, SINE, 0.0, 0.5, &[(O::SEMI, 6.0)]).f(LADDER_BAND, 1100.0, 0.5, 0.4, 0.3).p(&[(P::RING, 0.7), (P::MODEL, LOOSE), (P::AGE, 0.6)]).env(1, 0.0, 0.3, 0.1, 0.15).env(2, 0.0, 0.2, 0.0, 0.1).arp(6.0, "1/8 T", 2.0, 0.6, &[1.0, 0.7, 0.0, 0.8, 0.6, 0.9], &[0.0, 0.0, 0.0, 12.0, 0.0, -12.0]).link(CHANCE, at(2, O::FINE), 0.4).link(M1, P::HZ, 0.3).link(M2, P::RING, 0.3).link(WHEEL, P::HZ, 0.3).fx(1, fx::CLIP, 0.3, 0.3, 0.8, 1.0).echo("1/8 T", 0.4, 0.25).hall(1.8, 0.18).level(12.6)));
    v.push(one(|| new("Sequences", "Rolling pins").o(1, SAW, -1.0, 0.85, &[]).f(SILVER, 300.0, 0.7, 0.35, 0.35).p(&[(P::COLOUR, 0.6)]).env(1, 0.0, 0.2, 0.0, 0.05).env(2, 0.0, 0.14, 0.0, 0.08).solo(1.0, 0.0).arp(0.0, "1/16", 2.0, 0.5, &[0.0, 0.8, 0.8, 1.0], &[0.0]).lfo(2, "Triangle", Beat("2 bars"), &[]).link(LFO2, P::HZ, 0.18).link(M1, P::HZ, 0.35).link(M2, P::DRIVE, 0.5).link(WHEEL, P::HZ, 0.3).echo("1/16", 0.3, 0.14).level(16.2)));

    // ---- Effects ----
    v.push(one(|| new("Effects", "Rocket shed").o(1, SAW, -2.0, 0.4, &[]).f(LADDER, 260.0, 0.6, 0.5, 0.55).p(&[(P::NOISE, 0.85), (P::NOISE_KIND, 1.0)]).env(1, 0.4, 2.0, 0.9, 2.5).env(2, 2.5, 3.0, 0.5, 2.5).link(M1, P::HZ, 0.3).link(M2, P::RES, 0.35).link(WHEEL, P::HZ, 0.3).fx(1, fx::FLANGER, 0.15, 0.6, 0.8, 0.5).hall(4.0, 0.3).level(8.2)));
    v.push(one(|| new("Effects", "Submarine door").o(1, SINE, -2.0, 0.7, &[]).o(2, SINE, 0.0, 0.0, &[(O::SEMI, 1.0), (O::KEYS, 0.0)]).f(LADDER, 1600.0, 0.5, 0.4, 0.2).p(&[(P::BEND1, 0.75), (P::MODEL, LOOSE)]).env(1, 0.004, 3.5, 0.2, 3.0).env(2, 0.0, 1.5, 0.1, 1.0).env(3, 0.0, 2.5, 0.0, 1.0).link(ENV3, P::BEND1, -0.4).link(M1, P::HZ, 0.3).link(M2, at(2, O::SEMI), 0.4).link(WHEEL, P::BEND1, 0.2).fx(1, fx::ROOM, 0.8, 0.75, 0.4, 0.5).level(8.6)));
    v.push(one(|| new("Effects", "Bird on the wire").o(1, SINE, 2.0, 0.8, &[]).f(LADDER, 9000.0, 0.0, 0.1, 0.0).env(1, 0.02, 0.4, 0.8, 0.4).lfo(2, "Chance", Hz(9.0), &[]).lfo(3, "Fall", Hz(3.1), &[]).link(LFO2, P::TUNE, 0.12).link(LFO3, P::TUNE, 0.2).link(M1, at(1, O::OCTAVE), -0.3).link(M2, P::BEND1, 0.5).link(WHEEL, P::TUNE, 0.2).echo("1/8", 0.45, 0.3).hall(2.6, 0.3).level(0.1)));
    v.push(one(|| new("Effects", "Siren school").o(1, PULSE, 0.0, 0.75, &[(O::WIDTH, 0.4)]).f(CASCADE, 1800.0, 0.3, 0.3, 0.0).env(1, 0.05, 0.5, 1.0, 0.5).solo(2.0, 0.3).lfo(1, "Triangle", Hz(0.35), &[]).link(LFO1, P::TUNE, 0.22).link(M1, P::HZ, 0.3).link(M2, P::RES, 0.4).link(WHEEL, P::HZ, 0.3).echo("1/4", 0.5, 0.3).hall(2.8, 0.25).level(11.3)));
    v.push(one(|| new("Effects", "Self-made thunder").o(1, SAW, -3.0, 0.5, &[]).f(SCREAM, 140.0, 0.8, 0.8, 0.35).p(&[(P::NOISE, 1.0), (P::NOISE_KIND, 1.0), (P::PUSH, 0.8)]).env(1, 0.01, 2.8, 0.15, 3.0).env(2, 0.0, 1.8, 0.1, 2.0).lfo(2, "Chaos", Hz(6.0), &[]).link(LFO2, P::HZ, 0.15).link(M1, P::HZ, 0.3).link(M2, P::DRIVE, 0.2).link(WHEEL, P::HZ, 0.3).fx(1, fx::ROOM, 0.95, 0.8, 0.4, 0.5).level(2.0)));
    v.push(one(|| new("Effects", "The filter sings").o(1, SAW, 0.0, 0.03, &[]).f(LADDER, 262.0, 0.98, 0.0, 0.0).p(&[(P::BY_KEY, 1.0), (P::NOISE, 0.05)]).env(1, 0.05, 1.0, 1.0, 0.6).solo(2.0, 0.12).lfo(1, "Sine", Hz(5.2), &[(L::FADE, 0.5)]).link(LFO1, P::HZ, 0.004).via(LFO1, P::HZ, 0.012, WHEEL).link(M1, P::NOISE, 0.4).link(M2, at(1, O::LEVEL), 0.4).echo("1/4", 0.4, 0.28).hall(3.0, 0.3).level(12.0)));

    // ---- a plain start ----
    v.push(one(|| new("Basics", "Bare board").p(&[(P::AGE, 0.0)]).f(LADDER, 18_000.0, 0.0, 0.0, 0.0).rack(&[(C::REVERB, 0.0)]).level(3.7)));
    v.push(one(|| new("Basics", "Three and a filter").o(1, SAW, 0.0, 0.7, &[]).o(2, SAW, 0.0, 0.7, &[(O::FINE, 6.0)]).o(3, PULSE, -1.0, 0.5, &[]).p(&[(P::MODEL, TRANSISTORS)]).f(LADDER, 1200.0, 0.2, 0.2, 0.3).level(4.8)));

    // ---- many more ----
    reeses(&mut v);
    pluck_basses(&mut v);
    others(&mut v);
    parties(&mut v);
    v
}
