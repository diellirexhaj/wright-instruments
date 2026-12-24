//! The sounds of Analogwright. The first macro opens the filter, the second one adds dirt or
//! movement, the wheel brings vibrato or opens a little.

use super::{LAYOUT, LFO1, O, OSC, P};
use crate::kit::chain::fx;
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
    v
}
