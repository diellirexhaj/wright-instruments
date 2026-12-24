//! Steps of a pattern that follow the beat of the host, or begin with the first note.

use wright_core::Ctx;

#[derive(Clone, Copy, Debug)]
pub struct Beat {
    /// Steps in a quarter note.
    pub per: f64,
    pub pace: f64,
    /// 0 is straight, 1 as long and short as a dotted pair.
    pub swing: f64,
    pub sixteenths: bool,
    /// Follows the place in the song, not the moment of the first note.
    pub song: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct Clock {
    origin: f64,
    last: i64,
}

/// A step that begins in this slice, and how many samples from now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tick {
    pub step: i64,
    pub late: f32,
    /// False if the step runs already.
    pub new: bool,
    /// Share of the step that is over.
    pub over: f64,
}

impl Default for Clock {
    fn default() -> Self {
        Self { origin: 0.0, last: i64::MIN }
    }
}

impl Clock {
    /// The first note: the pattern starts here.
    pub fn start(&mut self, ctx: &Ctx) {
        self.origin = ctx.beat;
        self.last = i64::MIN;
    }

    pub fn advance(&mut self, n: usize, b: &Beat, ctx: &Ctx) -> Tick {
        let per_sample = ctx.beats_per_sample() * b.pace;
        let from = if b.song { ctx.beat } else { ctx.beat - self.origin } * b.pace;
        let to = from + n as f64 * per_sample;
        // Swing makes the first half of a beat longer than the second.
        let unit = if b.sixteenths { 0.5 } else { 1.0 };
        let r = if (b.per - 3.0).abs() < 0.1 { 0.5 } else { 0.5 + 0.25 * b.swing };
        let split = |p: f64| ((p / unit).floor(), (p / unit).rem_euclid(1.0));
        let straight = |p: f64| {
            let (w, f) = split(p);
            (w + if f < r { 0.5 * f / r } else { 0.5 + 0.5 * (f - r) / (1.0 - r) }) * unit
        };
        let swung = |p: f64| {
            let (w, f) = split(p);
            (w + if f < 0.5 { 2.0 * f * r } else { r + 2.0 * (f - 0.5) * (1.0 - r) }) * unit
        };
        let step = (straight(to) * b.per).ceil() as i64 - 1;
        let onset = swung(step as f64 / b.per);
        // After a jump in the song the step that runs is skipped.
        let new = step != self.last && (step == self.last.wrapping_add(1) || onset >= from - 1e-9);
        self.last = step;
        Tick { step, late: ((onset - from) / per_sample).clamp(0.0, n as f64) as f32, new, over: (from - onset) * b.per }
    }
}
