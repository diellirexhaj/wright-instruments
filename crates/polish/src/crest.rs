//! The largest value of the last moment. It stands still for a steady tone, where a follower that
//! falls between two waves would tremble and make new tones out of it.

#[derive(Clone, Copy, Debug, Default)]
pub struct Crest {
    now: f32,
    before: f32,
    age: u32,
}

impl Crest {
    /// `x` is the largest of the last `samples`. Looks back for one to two times `span` samples.
    #[inline]
    pub fn tick(&mut self, x: f32, samples: u32, span: u32) -> f32 {
        self.now = self.now.max(x);
        let most = self.now.max(self.before);
        self.age += samples;
        if self.age >= span {
            self.age = 0;
            self.before = self.now;
            self.now = 0.0;
        }
        most
    }
}
