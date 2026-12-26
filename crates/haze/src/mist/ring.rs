//! The last seconds of the sound. This is the one large thing here, so a sample takes sixteen bits.

/// Below this level the steps between two values stay equal, above it they grow with the sound.
const FLOOR: f32 = 1.0 / 8192.0;
const BASE: u32 = FLOOR.to_bits();

/// Sixteen bits with eleven of them behind the point and sixteen octaves of range: the error is
/// about 80 dB below the sound at any level, and it never needs a limit.
#[inline]
pub fn pack(x: f32) -> u16 {
    let a = x.abs().min(7.9);
    let b = ((a + FLOOR).to_bits() - BASE + 2048) >> 12;
    b as u16 | (x.to_bits() >> 16) as u16 & 0x8000
}

#[inline]
pub fn unpack(c: u16) -> f32 {
    let size = f32::from_bits(((c as u32 & 0x7fff) << 12) + BASE) - FLOOR;
    f32::from_bits(size.to_bits() | (c as u32 & 0x8000) << 16)
}

/// Both ears, addressed by the number of the sample since the start.
#[derive(Default)]
pub struct Ring {
    data: [Vec<u16>; 2],
    len: usize,
    /// How many samples have been written. The newest one has this number less one.
    pub now: i64,
}

impl Ring {
    /// The memory is asked for as zeros, which the system hands out only when it is written to.
    pub fn new(len: usize) -> Self {
        Self { data: [vec![0; len], vec![0; len]], len, now: 0 }
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn bytes(&self) -> usize {
        4 * self.len
    }

    fn place(&self, at: i64) -> usize {
        at.rem_euclid(self.len as i64) as usize
    }

    /// Calls `each` for the one or two pieces that `n` samples from `at` on lie in.
    #[inline]
    fn pieces(&self, at: i64, n: usize, mut each: impl FnMut(usize, usize, usize)) {
        let from = self.place(at);
        let first = n.min(self.len - from);
        each(from, 0, first);
        if first < n {
            each(0, first, n - first);
        }
    }

    pub fn write(&mut self, l: &[f32], r: &[f32]) {
        if self.len < l.len() {
            return;
        }
        let from = self.place(self.now);
        let first = l.len().min(self.len - from);
        for (data, x) in self.data.iter_mut().zip([l, r]) {
            for (z, x) in data[from..].iter_mut().zip(&x[..first]) {
                *z = pack(*x);
            }
            for (z, x) in data.iter_mut().zip(&x[first..]) {
                *z = pack(*x);
            }
        }
        self.now += l.len() as i64;
    }

    /// Copies the samples from number `at` on. What is not there any more or not yet is silent.
    pub fn read(&self, side: usize, at: i64, out: &mut [f32]) {
        let oldest = (self.now - self.len as i64).max(0);
        if self.len == 0 || at >= self.now || at + (out.len() as i64) <= oldest {
            out.fill(0.0);
            return;
        }
        let n = out.len();
        let data = &self.data[side];
        self.pieces(at, n, |from, to, count| {
            for (y, c) in out[to..to + count].iter_mut().zip(&data[from..from + count]) {
                *y = unpack(*c);
            }
        });
        if at < oldest {
            out[..(oldest - at) as usize].fill(0.0);
        }
        if at + n as i64 > self.now {
            out[(self.now - at) as usize..].fill(0.0);
        }
    }

    /// Lets the newest samples fade out, so that something else can go on behind them.
    pub fn seal(&mut self, n: usize) {
        if self.len <= n {
            return;
        }
        for k in 0..n {
            let at = self.place(self.now - 1 - k as i64);
            let g = k as f32 / n as f32;
            for data in &mut self.data {
                data[at] = pack(unpack(data[at]) * g);
            }
        }
    }

    /// Takes over what the old ring knew, as far as it has room.
    pub fn inherit(&mut self, old: &Ring) {
        self.now = old.now;
        let n = self.len.min(old.len) as i64;
        let mut at = (self.now - n).max(0);
        while at < self.now {
            let (a, b) = (old.place(at), self.place(at));
            let m = ((self.now - at) as usize).min(old.len - a).min(self.len - b);
            for (new, old) in self.data.iter_mut().zip(&old.data) {
                new[b..b + m].copy_from_slice(&old[a..a + m]);
            }
            at += m as i64;
        }
        // Where the old one had already forgotten, the sound must not begin with a click.
        if self.len > old.len && self.now > n && n > 512 {
            for k in 0..256 {
                let at = self.place(self.now - n + k);
                for data in &mut self.data {
                    data[at] = pack(unpack(data[at]) * k as f32 / 256.0);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wright_dsp::Rng;

    #[test]
    fn sixteen_bits_are_enough() {
        let mut rng = Rng::new(3);
        for level in [4.0f32, 1.0, 0.1, 0.01, 0.001] {
            let (mut noise, mut sound) = (0f64, 0f64);
            for _ in 0..20_000 {
                let x = level * rng.both();
                noise += ((unpack(pack(x)) - x) as f64).powi(2);
                sound += (x as f64).powi(2);
            }
            let db = 10.0 * (noise / sound).log10();
            assert!(db < -72.0, "{level}: {db:.1} dB");
        }
        assert_eq!(unpack(pack(0.0)), 0.0);
        assert!(unpack(pack(-0.5)) < -0.49 && unpack(pack(99.0)) < 8.0);
    }

    #[test]
    fn a_new_ring_remembers_what_the_old_one_knew() {
        let mut old = Ring::new(1000);
        let x: Vec<f32> = (0..3000).map(|k| (k as f32 * 0.01).sin()).collect();
        for c in x.chunks(37) {
            old.write(c, c);
        }
        for len in [700, 1000, 2500] {
            let mut new = Ring::new(len);
            new.inherit(&old);
            let mut y = vec![0.0; 600];
            new.read(1, 2400, &mut y);
            for (k, y) in y.iter().enumerate() {
                assert!((y - x[2400 + k]).abs() < 1e-3, "{len} {k}");
            }
            // Beyond the ends there is silence.
            new.read(0, 2990, &mut y);
            assert!(y[10..].iter().all(|y| *y == 0.0));
            new.read(0, 100, &mut y);
            assert!(y.iter().all(|y| *y == 0.0));
        }
    }
}
