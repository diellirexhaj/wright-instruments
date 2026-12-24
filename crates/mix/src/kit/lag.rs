//! Keeps the delay of a plugin honest.
//!
//! Hosts ask for the delay once, before the sound starts and before the settings are known. So
//! the delay that the current settings need is kept in a table (`delay`) that is saved with the
//! project, and read when the plugin starts. Settings that need less are padded; settings that
//! need more are late until the host asks again, and the window says so.

use wright_core::Shared;

pub const TABLE: &str = "delay";

pub struct Lag {
    told: usize,
    need: usize,
    line: Vec<[f64; 2]>,
    at: usize,
}

impl Lag {
    pub fn new(told: usize) -> Self {
        Self { told, need: 0, line: vec![[0.0; 2]; told.max(1)], at: 0 }
    }

    /// How many samples late the sound will be with this one.
    pub fn need(&mut self, samples: usize) {
        self.need = samples;
    }

    pub fn latency(&self) -> usize {
        self.told.max(self.need)
    }

    /// What the host was told when the sound started.
    pub fn told(&self) -> usize {
        self.told
    }

    #[inline]
    pub fn run(&mut self, buf: &mut [[f64; 2]]) {
        let pad = self.told.saturating_sub(self.need);
        if pad == 0 {
            return;
        }
        if self.at >= pad {
            self.at = 0;
        }
        for x in buf {
            std::mem::swap(x, &mut self.line[self.at]);
            self.at += 1;
            if self.at == pad {
                self.at = 0;
            }
        }
    }
}

/// Remembers the settings that decide about the delay. For the helper thread only.
pub fn remember(shared: &Shared, now: &[f32]) {
    let old = shared.array(TABLE);
    let same = match &old {
        Some(o) => o == now,
        None => now.iter().all(|x| *x == 0.0),
    };
    if !same {
        shared.set_array(TABLE, now.to_vec());
    }
}

/// The settings that were remembered, zeros if there are none.
pub fn remembered<const N: usize>(shared: &Shared) -> [f32; N] {
    let mut out = [0.0; N];
    if let Some(t) = shared.array(TABLE) {
        for (o, x) in out.iter_mut().zip(t) {
            *o = x;
        }
    }
    out
}
