//! Small plugins for tests, whose sound can be calculated by hand.

use wright_core::{Ctx, Engine, Event, Family, Io, Spec, Values};

/// One sine per key.
#[derive(Default)]
struct Beep {
    /// Key, loudness now, loudness wanted, phase.
    voices: Vec<(u8, f32, f32, f32)>,
}

impl Engine for Beep {
    fn event(&mut self, e: Event, _v: &Values, _ctx: &mut Ctx) {
        match e {
            Event::On { key, vel, .. } => {
                if self.voices.len() < self.voices.capacity() {
                    self.voices.push((key, 0.0, 0.2 * vel, 0.0));
                }
            }
            Event::Off { key, .. } => self.voices.iter_mut().filter(|v| v.0 == key).for_each(|v| v.2 = 0.0),
            Event::Panic => self.voices.clear(),
            _ => {}
        }
    }

    fn render(&mut self, io: &mut Io, _v: &Values, ctx: &mut Ctx) {
        for v in &mut self.voices {
            let step = 440.0 * ((v.0 as f32 - 69.0) / 12.0).exp2() / ctx.rate;
            for (l, r) in io.l.iter_mut().zip(io.r.iter_mut()) {
                v.1 += (v.2 - v.1).clamp(-0.0002, 0.0002);
                v.3 = (v.3 + step).fract();
                let x = v.1 * (v.3 * std::f32::consts::TAU).sin();
                *l += x;
                *r += x;
            }
        }
        self.voices.retain(|v| v.1 > 0.0 || v.2 > 0.0);
    }
}

pub static BEEP: Spec =
    Spec { name: "Beep", id: "test-beep", engine: |_, _| Box::new(Beep { voices: Vec::with_capacity(32) }), ..Spec::BASE };

struct Each(fn(f32) -> f32);

impl Engine for Each {
    fn render(&mut self, io: &mut Io, _v: &Values, _ctx: &mut Ctx) {
        for x in io.l.iter_mut().chain(io.r.iter_mut()) {
            *x = (self.0)(*x);
        }
    }
}

/// The order of these two can be heard.
pub static HALF: Spec =
    Spec { name: "Half", id: "test-half", family: Family::Effect, engine: |_, _| Box::new(Each(|x| x * 0.5)), ..Spec::BASE };
pub static CUT: Spec =
    Spec { name: "Cut", id: "test-cut", family: Family::Effect, engine: |_, _| Box::new(Each(|x| x.clamp(-0.08, 0.08))), ..Spec::BASE };

struct Octave;

impl Engine for Octave {
    fn event(&mut self, e: Event, _v: &Values, ctx: &mut Ctx) {
        let up = match e {
            Event::On { key, ch, vel } => Event::On { key: key + 12, ch, vel },
            Event::Off { key, ch, vel } => Event::Off { key: key + 12, ch, vel },
            _ => return,
        };
        let now = ctx.now;
        ctx.out.push((now, up));
    }

    fn render(&mut self, _io: &mut Io, _v: &Values, _ctx: &mut Ctx) {}
}

/// Sends every note an octave higher.
pub static OCTAVE: Spec =
    Spec { name: "Octave", id: "test-octave", family: Family::Effect, sends: true, engine: |_, _| Box::new(Octave), ..Spec::BASE };

struct Crash(u32);

impl Engine for Crash {
    fn render(&mut self, _io: &mut Io, _v: &Values, _ctx: &mut Ctx) {
        self.0 += 1;
        assert!(self.0 < 100, "this plugin crashes for a test");
    }
}

pub static CRASH: Spec = Spec { name: "Crash", id: "test-crash", family: Family::Effect, engine: |_, _| Box::new(Crash(0)), ..Spec::BASE };
