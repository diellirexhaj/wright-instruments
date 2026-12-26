//! The sounds of Scratchwright.

use super::P::{self, *};
use wright_core::Preset;
use wright_core::common::C;

struct Sound(Vec<(P, f32)>, Vec<(C, f32)>, Vec<(&'static str, Vec<f32>)>);

/// Rounds.
const R32: f32 = 1.0;
const R16: f32 = 2.0;
const R8T: f32 = 3.0;
const R8: f32 = 4.0;
const R4: f32 = 5.0;
const R2: f32 = 6.0;
const R1: f32 = 7.0;

fn s(record: f32) -> Sound {
    Sound(vec![(RECORD, record)], vec![], vec![])
}

impl Sound {
    fn set(mut self, all: &[(P, f32)]) -> Self {
        self.0.extend(all);
        self
    }
    /// One scratch: which, how long a round, how far.
    fn one(self, scratch: f32, round: f32, reach: f32) -> Self {
        self.set(&[(KEY_MODE, 0.0), (SCRATCH, scratch), (ROUND, round), (REACH, reach)])
    }
    /// The record itself, a deck for each key.
    fn plain(self) -> Self {
        self.set(&[(KEY_MODE, 2.0), (DECK, 1.0), (NOISE, -42.0)])
    }
    fn every(self) -> Self {
        self.set(&[(KEY_MODE, 1.0)])
    }
    fn routine(mut self, steps: [f32; 8], round: f32) -> Self {
        self.2.push(("routine", steps.to_vec()));
        self.set(&[(KEY_MODE, 3.0), (ROUND, round)])
    }
    fn fx(mut self, all: &[(C, f32)]) -> Self {
        self.1.extend(all);
        self
    }
    fn hall(self, kind: f32, long: f32, mix: f32) -> Self {
        self.fx(&[(C::REVERB, 1.0), (C::REVERB_KIND, kind), (C::REVERB_DECAY, long), (C::REVERB_MIX, mix)])
    }
    fn echo(self, sync: f32, back: f32, mix: f32) -> Self {
        self.fx(&[(C::DELAY, 1.0), (C::DELAY_KIND, 3.0), (C::DELAY_SYNC, sync), (C::DELAY_BACK, back), (C::DELAY_MIX, mix)])
    }
    fn named(self, bank: &str, name: &str, level: f32) -> Preset {
        let me = self.set(&[(LEVEL, level)]);
        let mut p = Preset::new(bank, name).with(&me.0).fx(super::DEFS.len(), &me.1);
        for (n, t) in me.2 {
            p = p.array(n, t);
        }
        p
    }
}

pub fn all() -> Vec<Preset> {
    let mut out = Vec::new();
    let b = "Kits";
    out.extend([
        s(0.0).every().set(&[(REACH, 0.26)]).named(b, "Ahh, every key another scratch", 2.6),
        s(1.0).every().set(&[(REACH, 0.30)]).named(b, "Fresh, every key another scratch", 5.7),
        s(12.0).every().set(&[(REACH, 0.25)]).hall(0.0, 0.8, 0.12).named(b, "Horn, every key another scratch", -1.0),
        s(21.0).every().set(&[(REACH, 0.30), (AROUND, 1.0)]).named(b, "Drums, every key another scratch", -2.6),
        s(26.0).every().set(&[(REACH, 0.30)]).named(b, "Noise, every key another scratch", 2.9),
    ]);
    let b = "Scratches";
    out.extend([
        s(0.0).one(0.0, R2, 0.42).named(b, "Baby, slow", 4.2),
        s(0.0).one(0.0, R8, 0.17).named(b, "Baby, eighths", 4.1),
        s(1.0).one(1.0, R4, 0.32).named(b, "Forward, on the beat", 11.7),
        s(2.0).one(2.0, R4, 0.30).named(b, "Backwards only", 2.2),
        s(10.0).one(3.0, R8, 0.24).named(b, "Stabs", 3.2),
        s(0.0).one(4.0, R8, 0.24).named(b, "Chirps", 4.9),
        s(0.0).one(4.0, R8T, 0.20).named(b, "Chirps in three", 5.1),
        s(9.0).one(5.0, R4, 0.36).named(b, "Tears", 1.7),
        s(3.0).one(6.0, R2, 0.46).named(b, "Tears in three", 3.4),
        s(4.0).one(7.0, R2, 0.52).set(&[(TURNS, 0.1)]).named(b, "Transformer", 3.7),
        s(3.0).one(8.0, R4, 0.34).named(b, "Flare, one click", 3.0),
        s(1.0).one(9.0, R4, 0.38).named(b, "Flare, two clicks", 10.9),
        s(3.0).one(10.0, R2, 0.50).named(b, "Flare, three clicks", 4.4),
        s(5.0).one(11.0, R4, 0.34).set(&[(SHARP, 1.0)]).named(b, "Crab", 3.9),
        s(15.0).one(12.0, R4, 0.32).named(b, "Twiddle", 2.7),
        s(2.0).one(13.0, R4, 0.30).named(b, "Scribble", 7.5),
        s(6.0).one(14.0, R2, 0.34).named(b, "Orbit", 7.9),
        s(4.0).one(15.0, R1, 0.55).set(&[(TURNS, 0.8)]).named(b, "Long drag", 2.4),
        s(0.0).one(16.0, R2, 0.40).named(b, "Finger against the record", 4.3),
        s(7.0).one(17.0, R2, 0.34).named(b, "Boomerang", 4.4),
        s(6.0).one(18.0, R8, 0.26).named(b, "Chops", 7.7),
        s(3.0).one(19.0, R2, 0.50).named(b, "Shaking hand", 2.7),
        s(17.0).one(20.0, R4, 0.30).named(b, "Swinging baby", -2.0),
    ]);
    let b = "Beats";
    out.extend([
        s(21.0).one(21.0, R2, 0.30).set(&[(AROUND, 1.0)]).named(b, "Beat juggle", 0.7),
        s(20.0).one(21.0, R1, 0.30).set(&[(AROUND, 1.0)]).named(b, "Kick and snare, thrown", 5.0),
        s(21.0).one(0.0, R4, 0.24).named(b, "Drum break by hand", 0.7),
        s(20.0).one(4.0, R8, 0.16).named(b, "Kick, chirped", 2.5),
        s(22.0).one(7.0, R2, 0.55).named(b, "Snare through the fader", 9.2),
        s(21.0).plain().set(&[(AROUND, 1.0), (DECK, 0.0)]).named(b, "Break that goes around", 2.3),
    ]);
    let b = "Stops and starts";
    out.extend([
        s(3.0).one(23.0, R2, 0.3).named(b, "Backspin", 2.0),
        s(16.0).one(23.0, R1, 0.3).set(&[(AROUND, 1.0)]).named(b, "Backspin, a whole bar", 2.5),
        s(21.0).one(24.0, 0.0, 0.3).set(&[(AROUND, 1.0), (THUMP, 0.9), (NOISE, -22.0), (WOW, 0.4)]).named(b, "Needle drop", 1.8),
        s(21.0).one(25.0, R2, 0.3).set(&[(AROUND, 1.0)]).named(b, "Motor off", 2.6),
        s(17.0).one(26.0, 0.0, 0.3).set(&[(AROUND, 1.0)]).named(b, "Motor on", -2.6),
        s(11.0).one(22.0, R1, 0.22).named(b, "Pull and let go", 0.9),
        s(17.0).plain().set(&[(END, 2.0), (STOP, 1.4), (AROUND, 1.0)]).hall(2.0, 2.0, 0.15).named(b, "Strings, and the motor dies", -2.3),
        s(9.0).plain().set(&[(END, 3.0), (STOP, 0.7), (AROUND, 1.0), (DECK, 0.0)]).named(b, "Shout, thrown back", 1.7),
    ]);
    let b = "The record itself";
    out.extend([
        s(10.0).plain().named(b, "Brass stab", -1.3),
        s(11.0).plain().hall(1.0, 1.4, 0.12).named(b, "Orchestra hit", 4.3),
        s(12.0).plain().hall(5.0, 2.0, 0.15).named(b, "Air horn", 0.0),
        s(16.0).plain().set(&[(WOW, 0.45), (WEAR, 0.45), (NOISE, -26.0)]).named(b, "Piano on an old record", 2.8),
        s(15.0).plain().set(&[(WOW, 0.3)]).named(b, "Organ from the crate", 2.1),
        s(18.0).plain().named(b, "Wah chord", 0.0),
        s(19.0).plain().set(&[(DIRT, 0.35)]).named(b, "Bass note", 2.7),
        s(0.0).plain().hall(3.0, 1.6, 0.18).named(b, "Ahh as a choir", 4.6),
        s(8.0).plain().set(&[(DECK, 0.0)]).named(b, "Robot, straight", 8.2),
        s(29.0).plain().named(b, "Your own sound", -2.9),
    ]);
    let b = "Routines";
    out.extend([
        s(2.0).routine([0.0, 0.0, 4.0, 4.0, 8.0, 8.0, 13.0, 1.0], R4).set(&[(REACH, 0.28)]).named(b, "Answer to the singer", 0.1),
        s(1.0).routine([1.0, 1.0, 8.0, 11.0, 0.0, 9.0, 4.0, 11.0], R4).set(&[(REACH, 0.32)]).named(b, "Chorus of scratches", 11.3),
        s(0.0).routine([11.0, 9.0, 11.0, 14.0, 12.0, 9.0, 13.0, 11.0], R4).set(&[(REACH, 0.34), (SHARP, 1.0)]).named(b, "Fast hands", 2.3),
        s(3.0).routine([15.0, 5.0, 16.0, 5.0, 15.0, 6.0, 0.0, 13.0], R2).set(&[(REACH, 0.42), (TIGHT, 0.6)]).named(
            b,
            "Lazy afternoon",
            3.4,
        ),
        s(12.0).routine([1.0, 3.0, 3.0, 7.0, 1.0, 3.0, 8.0, 23.0], R4).set(&[(REACH, 0.30)]).echo(8.0, 0.4, 0.2).named(
            b,
            "Horns at the block party",
            -0.9,
        ),
        s(11.0).routine([3.0, 3.0, 1.0, 13.0, 3.0, 18.0, 4.0, 7.0], R8).set(&[(REACH, 0.22), (DIRT, 0.4)]).named(
            b,
            "Intro in the dark",
            5.0,
        ),
    ]);
    let b = "Strange";
    out.extend([
        s(28.0).one(15.0, R1, 0.9).set(&[(TURNS, 1.0), (SLIP, 0.6)]).hall(5.0, 5.0, 0.35).named(b, "Whale on the plate", -2.9),
        s(27.0).one(9.0, R4, 0.40).hall(2.0, 2.0, 0.2).named(b, "Metal record", 4.1),
        s(13.0).one(7.0, R2, 0.60).echo(8.0, 0.55, 0.3).named(b, "Siren on the fader", -3.3),
        s(14.0).one(8.0, R4, 0.30).named(b, "Laser duel", -1.8),
        s(24.0).one(0.0, R4, 0.34).set(&[(TURNS, 1.0)]).named(b, "Tone that bends", -3.6),
        s(25.0).one(14.0, R2, 0.45).set(&[(DIRT, 0.3)]).named(b, "Telephone in the crate", 0.0),
        s(2.0).one(0.0, R4, 0.34).set(&[(SLIP, 1.0), (TIGHT, 0.2)]).named(b, "Greasy fingers", -1.2),
        s(1.0).one(1.0, R4, 0.30).set(&[(WEAR, 1.0), (NOISE, -12.0), (WOW, 0.8), (DIRT, 0.5)]).named(b, "Worn out", 13.5),
        s(4.0).one(0.0, R16, 0.10).set(&[(TURNS, 0.6)]).hall(3.0, 1.4, 0.2).named(b, "Bee in the groove", 1.6),
        s(26.0).one(13.0, R32, 0.5).set(&[(SHARP, 0.4)]).named(b, "Sandpaper", 3.4),
        s(5.0).one(27.0, R2, 0.5).named(b, "Drawn by you", 2.8),
        s(0.0).one(0.0, R4, 0.3).set(&[(KEY_MODE, 2.0), (WHEEL, 1.0), (BEND, 0.0), (DECK, 0.0), (END, 1.0)]).named(
            b,
            "Wheel and bender are the hands",
            2.1,
        ),
    ]);
    out
}
