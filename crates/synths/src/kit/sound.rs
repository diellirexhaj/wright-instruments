//! Short ways to write sounds down.

use super::arp::{A, LANES, LONGEST};
use super::chain::K;
use super::env::E;
use super::lfo::{self, L};
use super::matrix::X;
use super::synth::Layout;
use wright_core::Preset;
use wright_core::common::{C, SYNC};

/// A sound that is being put together. `own` is the number of the plugin's parameters, `links`
/// the first one of its connections.
#[derive(Clone)]
pub struct Make {
    pub p: Preset,
    own: usize,
    links: usize,
    slot: usize,
}

impl Make {
    #[inline(never)]
    pub fn new(bank: &str, name: &str, own: usize, links: usize) -> Self {
        Self { p: Preset::new(bank, name), own, links, slot: 0 }
    }

    #[inline(never)]
    pub fn set(mut self, values: &[(usize, f32)]) -> Self {
        self.p = self.p.with(values);
        self
    }

    /// Sets some of the parameters of a group that begins at `at`.
    #[inline(never)]
    pub fn group<K: Copy + Into<usize>>(self, at: usize, values: &[(K, f32)]) -> Self {
        let all: Vec<(usize, f32)> = values.iter().map(|(k, v)| (at + (*k).into(), *v)).collect();
        self.set(&all)
    }

    /// Connects a source to a control with the next free connection.
    #[inline(never)]
    pub fn link(self, from: usize, to: usize, amount: f32) -> Self {
        self.link_by(from, to, amount, 0, 0)
    }

    #[inline(never)]
    pub fn link_by(mut self, from: usize, to: usize, amount: f32, via: usize, shape: usize) -> Self {
        let at = self.links + self.slot * X::N;
        self.slot += 1;
        self.set(&[
            (at + X::FROM as usize, from as f32),
            (at + X::TO as usize, to as f32 + 1.0),
            (at + X::AMOUNT as usize, amount),
            (at + X::VIA as usize, via as f32),
            (at + X::SHAPE as usize, shape as f32),
        ])
    }

    #[inline(never)]
    pub fn array(mut self, name: &str, data: Vec<f32>) -> Self {
        self.p = self.p.array(name, data);
        self
    }

    /// Draws a slow wave: one of the given ones by its name.
    #[inline(never)]
    pub fn wave(self, table: &str, name: &str) -> Self {
        let points = lfo::STARTS.iter().find(|s| s.0 == name).unwrap_or_else(|| panic!("there is no wave {name:?}")).1;
        self.array(table, lfo::pack(points))
    }

    /// Draws a slow wave of equal steps.
    #[inline(never)]
    pub fn steps(self, table: &str, heights: &[f32]) -> Self {
        let n = heights.len() as f32;
        let points: Vec<[f32; 3]> =
            heights.iter().enumerate().flat_map(|(k, h)| [[k as f32 / n, *h, 0.0], [(k as f32 + 1.0) / n, *h, 0.0]]).collect();
        self.array(table, lfo::pack(&points))
    }

    #[inline(never)]
    pub fn fx(mut self, values: &[(C, f32)]) -> Self {
        self.p = self.p.fx(self.own, values);
        self
    }
}

/// Lets the names of a group's places be used with [`Make::group`].
macro_rules! places {
    ($($E:ty),*) => { $( impl From<$E> for usize { fn from(k: $E) -> usize { k as usize } } )* };
}
places!(super::env::E, super::lfo::L, super::arp::A, super::chain::K);
pub(crate) use places;

/// How fast a slow wave runs: turns in a second, or a beat of the song.
#[derive(Clone, Copy)]
pub enum Speed {
    Hz(f32),
    Beat(&'static str),
}

/// Number of a length of time in the list of beats.
pub fn sync(name: &str) -> f32 {
    SYNC.iter().position(|s| *s == name).unwrap_or_else(|| panic!("there is no beat {name:?}")) as f32
}

/// Short ways that need to know where a plugin keeps its things.
#[derive(Clone)]
pub struct Sound {
    pub make: Make,
    at: &'static Layout,
}

impl Sound {
    #[inline(never)]
    pub fn new(at: &'static Layout, bank: &str, name: &str) -> Self {
        Self { make: Make::new(bank, name, at.defs.len(), at.links), at }
    }
    #[inline(never)]
    pub fn set(mut self, values: &[(usize, f32)]) -> Self {
        self.make = self.make.set(values);
        self
    }
    /// Own parameters by their names.
    #[inline(never)]
    pub fn p<K: Copy + Into<usize>>(self, values: &[(K, f32)]) -> Self {
        self.group(0, values)
    }
    #[inline(never)]
    pub fn group<K: Copy + Into<usize>>(mut self, at: usize, values: &[(K, f32)]) -> Self {
        self.make = self.make.group(at, values);
        self
    }
    /// Envelope `k` from 1 on.
    #[inline(never)]
    pub fn env(self, k: usize, attack: f32, decay: f32, sustain: f32, release: f32) -> Self {
        let at = self.at.envs[k - 1];
        self.group(at, &[(E::ATTACK, attack), (E::DECAY, decay), (E::SUSTAIN, sustain), (E::RELEASE, release)])
    }
    /// Slow wave `k` from 1 on.
    #[inline(never)]
    pub fn lfo(mut self, k: usize, wave: &str, speed: Speed, v: &[(L, f32)]) -> Self {
        let at = self.at.lfos[k - 1];
        self = match speed {
            Speed::Hz(f) => self.group(at, &[(L::RATE, f)]),
            Speed::Beat(b) => self.group(at, &[(L::SYNC, sync(b))]),
        };
        match wave {
            "Chance" => self = self.group(at, &[(L::KIND, 1.0)]),
            "Drift" => self = self.group(at, &[(L::KIND, 2.0)]),
            "Chaos" => self = self.group(at, &[(L::KIND, 3.0)]),
            _ => self.make = self.make.wave(self.at.waves[k - 1], wave),
        }
        self.group(at, v)
    }
    #[inline(never)]
    pub fn lfo_steps(mut self, k: usize, heights: &[f32], beat: &'static str) -> Self {
        let at = self.at.lfos[k - 1];
        self = self.group(at, &[(L::SYNC, sync(beat))]);
        self.make = self.make.steps(self.at.waves[k - 1], heights);
        self
    }
    #[inline(never)]
    pub fn link(mut self, from: usize, to: impl Into<usize>, amount: f32) -> Self {
        self.make = self.make.link(from, to.into(), amount);
        self
    }
    #[inline(never)]
    pub fn via(mut self, from: usize, to: impl Into<usize>, amount: f32, via: usize) -> Self {
        self.make = self.make.link_by(from, to.into(), amount, via, 0);
        self
    }
    /// Effect at a place from 1 on, with its three knobs and the mix.
    #[inline(never)]
    pub fn fx(self, place: usize, kind: usize, one: f32, two: f32, three: f32, mix: f32) -> Self {
        let at = self.at.chain + (place - 1) * K::N;
        self.group(at, &[(K::KIND, kind as f32), (K::ONE, one), (K::TWO, two), (K::THREE, three), (K::MIX, mix)])
    }
    #[inline(never)]
    pub fn rack(mut self, v: &[(C, f32)]) -> Self {
        self.make = self.make.fx(v);
        self
    }
    #[inline(never)]
    pub fn hall(self, decay: f32, mix: f32) -> Self {
        self.rack(&[(C::REVERB, 1.0), (C::REVERB_KIND, 2.0), (C::REVERB_DECAY, decay), (C::REVERB_MIX, mix)])
    }
    #[inline(never)]
    pub fn echo(self, beat: &str, back: f32, mix: f32) -> Self {
        self.rack(&[(C::DELAY, 1.0), (C::DELAY_KIND, 2.0), (C::DELAY_SYNC, sync(beat)), (C::DELAY_BACK, back), (C::DELAY_MIX, mix)])
    }
    #[inline(never)]
    pub fn chorus(self, mix: f32) -> Self {
        self.rack(&[(C::CHORUS, 1.0), (C::CHORUS_KIND, 1.0), (C::CHORUS_MIX, mix)])
    }
    /// One voice: 1 begins every note anew, 2 ties them together.
    #[inline(never)]
    pub fn solo(self, mode: f32, glide: f32) -> Self {
        let (m, g) = (self.at.mode, self.at.glide);
        self.set(&[(m, mode), (g, glide)])
    }
    /// Order, beat, octaves, length and the loudness and pitch of the steps.
    #[inline(never)]
    pub fn arp(mut self, mode: f32, beat: &str, octaves: f32, gate: f32, level: &[f32], pitch: &[f32]) -> Self {
        let fill = |v: &[f32]| (0..LONGEST).map(|k| v[k % v.len()]).collect::<Vec<_>>();
        let steps = level.len().max(pitch.len()) as f32;
        let at = self.at.arp;
        self = self
            .group(at, &[(A::ON, 1.0), (A::MODE, mode), (A::RATE, sync(beat)), (A::OCTAVES, octaves), (A::GATE, gate), (A::STEPS, steps)]);
        self.make = self.make.array(LANES[0].0, fill(level)).array(LANES[1].0, fill(pitch));
        self
    }
    #[inline(never)]
    pub fn array(mut self, name: &str, data: Vec<f32>) -> Self {
        self.make = self.make.array(name, data);
        self
    }
    #[inline(never)]
    pub fn level(self, db: f32) -> Preset {
        let at = self.at.level;
        self.set(&[(at, db)]).make.p
    }
}

/// Keeps every sound a function of its own. All of them in one take the compiler many minutes.
#[inline(never)]
pub fn one(sound: impl Fn() -> Preset) -> Preset {
    sound()
}
