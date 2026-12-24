//! Plays plugins without a host: for tests, for measuring, and for pictures of the window.

use crate::common::C;
use crate::def::Def;
use crate::engine::{Event, Family, Spec};
use crate::offscreen::{Offscreen, Picture};
use crate::preset::Preset;
use crate::runner::Runner;
use crate::shared::Shared;
use crate::ui::{Link, Page, Window, fonts};
use std::sync::Arc;
use std::time::Instant;
use wright_dsp::Rng;

/// A plugin with everything it needs to sound.
pub struct Rig {
    pub spec: &'static Spec,
    pub run: Runner,
    pub shared: Arc<Shared>,
    /// Size of the blocks that a host would ask for.
    pub block: usize,
    /// Goes into the second input.
    pub side: Option<Sound>,
}

pub struct Sound {
    pub l: Vec<f32>,
    pub r: Vec<f32>,
    pub rate: f32,
}

impl Rig {
    pub fn new(spec: &'static Spec, rate: f32) -> Self {
        let shared = Arc::new(Shared::new(spec.all_defs().len()));
        Self { spec, run: Runner::new(spec, rate, shared.clone(), true), shared, block: 256, side: None }
    }

    pub fn load(mut self, p: &Preset) -> Self {
        let n = self.run.defs.len();
        for i in 0..n {
            if !self.run.defs[i].personal {
                let d = self.run.defs[i].default();
                self.run.set_plain(i, d);
            }
        }
        for (i, v) in &p.values {
            self.run.set_plain(*i, *v);
        }
        self.shared.set_arrays(p.arrays.clone());
        self.shared.set_name(&p.name);
        self.run.jump();
        self
    }

    pub fn preset(self, name: &str) -> Self {
        let p = (self.spec.presets)().into_iter().find(|p| p.name == name);
        self.load(&p.unwrap_or_else(|| panic!("there is no sound {name:?}")))
    }

    pub fn with(mut self, p: impl Into<usize>, value: f32) -> Self {
        self.run.set_plain(p.into(), value);
        self.run.jump();
        self
    }

    pub fn common(mut self, c: C, value: f32) -> Self {
        let i = self.run.common(c);
        self.run.set_plain(i, value);
        self.run.jump();
        self
    }

    /// Plays events at times in seconds. `input` goes in, for effects.
    pub fn play(&mut self, events: &[(f32, Event)], seconds: f32, input: Option<&Sound>) -> Sound {
        let rate = self.run.ctx.rate;
        let n = (seconds * rate) as usize;
        let mut all: Vec<(usize, Event)> = events.iter().map(|(t, e)| ((t * rate) as usize, *e)).collect();
        all.sort_by_key(|e| e.0);
        let mut out = match input {
            Some(s) => Sound { l: s.l.clone(), r: s.r.clone(), rate },
            None => Sound { l: vec![0.0; n], r: vec![0.0; n], rate },
        };
        out.l.resize(n, 0.0);
        out.r.resize(n, 0.0);
        let mut next = 0;
        let mut block = Vec::with_capacity(256);
        for start in (0..n).step_by(self.block) {
            let end = (start + self.block).min(n);
            while let Some((t, e)) = all.get(next).filter(|e| e.0 < end) {
                if let Event::Cc { cc, value, .. } = e {
                    self.run.controller(*cc, *value);
                }
                block.push(((t - start.min(*t)) as u32, *e));
                next += 1;
            }
            let side = self.side.as_ref().filter(|s| s.l.len() >= end).map(|s| (&s.l[start..end], &s.r[start..end]));
            self.run.process(&mut out.l[start..end], &mut out.r[start..end], side, &mut block);
        }
        out
    }

    /// One note, held for `held` seconds.
    pub fn note(&mut self, key: u8, vel: f32, held: f32, seconds: f32) -> Sound {
        self.play(&[(0.0, Event::On { key, ch: 0, vel }), (held, Event::Off { key, ch: 0, vel: 0.5 })], seconds, None)
    }

    pub fn chord(&mut self, keys: &[u8], vel: f32, held: f32, seconds: f32) -> Sound {
        let on = keys.iter().map(|k| (0.0, Event::On { key: *k, ch: 0, vel }));
        let off = keys.iter().map(|k| (held, Event::Off { key: *k, ch: 0, vel: 0.5 }));
        self.play(&on.chain(off).collect::<Vec<_>>(), seconds, None)
    }
}

impl Sound {
    pub fn peak(&self) -> f32 {
        self.l.iter().chain(&self.r).fold(0.0, |a, x| a.max(x.abs()))
    }

    pub fn rms(&self) -> f32 {
        let sum: f64 = self.l.iter().chain(&self.r).map(|x| (*x as f64).powi(2)).sum();
        (sum / (2 * self.l.len().max(1)) as f64).sqrt() as f32
    }

    /// From one time to another, in seconds.
    pub fn cut(&self, from: f32, to: f32) -> Sound {
        let at = |t: f32| ((t * self.rate) as usize).min(self.l.len());
        Sound { l: self.l[at(from)..at(to)].to_vec(), r: self.r[at(from)..at(to)].to_vec(), rate: self.rate }
    }

    pub fn is_finite(&self) -> bool {
        self.l.iter().chain(&self.r).all(|x| x.is_finite())
    }

    pub fn mono(&self) -> Vec<f64> {
        self.l.iter().zip(&self.r).map(|(a, b)| 0.5 * (*a as f64 + *b as f64)).collect()
    }

    /// Strength of one frequency in dB, 0 dB is a sine of full level.
    pub fn tone(&self, freq: f32) -> f32 {
        wright_dsp::spectrum::tone_level(&self.mono(), freq as f64, self.rate as f64) as f32
    }

    /// The exact frequency near `guess`, from the strongest partial within a semitone.
    pub fn pitch_near(&self, guess: f32) -> f32 {
        let (mut best, mut width) = (guess, guess * 0.055);
        while width > guess * 0.00002 {
            let steps = 10;
            let level = |f: f32| self.tone(f);
            best = (0..=steps)
                .map(|k| best - width + 2.0 * width * k as f32 / steps as f32)
                .max_by(|a, b| level(*a).total_cmp(&level(*b)))
                .unwrap_or(best);
            width *= 0.35;
        }
        best
    }

    /// Where the middle of the spectrum lies: higher is brighter.
    pub fn brightness(&self) -> f32 {
        let n = 1 << (self.l.len().max(2).ilog2().min(15));
        let mono: Vec<f64> = self.mono()[..n]
            .iter()
            .enumerate()
            .map(|(k, x)| x * (0.5 - 0.5 * (k as f64 / n as f64 * std::f64::consts::TAU).cos()))
            .collect();
        let s = wright_dsp::spectrum::amplitude_spectrum(&mono);
        let (mut a, mut b) = (0.0, 1e-20);
        for (k, x) in s.iter().enumerate() {
            a += x * k as f64;
            b += x;
        }
        (a / b * self.rate as f64 / n as f64) as f32
    }

    pub fn write(&self, path: &str) {
        if let Some(folder) = std::path::Path::new(path).parent() {
            std::fs::create_dir_all(folder).expect("the folder can be made");
        }
        let spec =
            hound::WavSpec { channels: 2, sample_rate: self.rate as u32, bits_per_sample: 16, sample_format: hound::SampleFormat::Int };
        let mut w = hound::WavWriter::create(path, spec).expect("the file can be written");
        for (a, b) in self.l.iter().zip(&self.r) {
            for x in [a, b] {
                w.write_sample((x.clamp(-1.0, 1.0) * 32767.0) as i16).expect("the file can be written");
            }
        }
        w.finalize().expect("the file can be written");
    }
}

/// Something to send through effects: a plucked chord progression with drums, or noise bursts.
pub fn music(rate: f32, seconds: f32) -> Sound {
    let n = (seconds * rate) as usize;
    let mut rng = Rng::new(9);
    let (mut l, mut r) = (vec![0f32; n], vec![0f32; n]);
    let beat = (0.5 * rate) as usize;
    let chords = [[45.0, 57.0, 60.0, 64.0], [41.0, 57.0, 60.0, 65.0], [36.0, 55.0, 60.0, 64.0], [43.0, 55.0, 59.0, 62.0]];
    for (k, start) in (0..n).step_by(beat).enumerate() {
        for (j, note) in chords[k / 4 % 4].iter().enumerate() {
            let f = wright_dsp::hz(*note);
            for i in 0..(beat * 2).min(n - start) {
                let t = i as f32 / rate;
                let mut x = 0.0;
                for h in 1..9 {
                    let hf = h as f32;
                    if f * hf < rate * 0.45 {
                        x += (std::f32::consts::TAU * f * hf * t).sin() / hf * (-t * (2.0 + hf)).exp();
                    }
                }
                x *= 0.09 * (1.0 - (-t * 900.0).exp());
                l[start + i] += x * (1.0 - 0.15 * j as f32);
                r[start + i] += x * (0.55 + 0.15 * j as f32);
            }
        }
        for i in 0..(beat / 2).min(n - start) {
            let t = i as f32 / rate;
            let kick = if k % 2 == 0 {
                (std::f32::consts::TAU * (52.0 * t + 6.0 * (1.0 - (-t * 30.0).exp()))).sin() * (-t * 9.0).exp() * 0.45
            } else {
                rng.both() * (-t * 22.0).exp() * 0.25
            };
            l[start + i] += kick;
            r[start + i] += kick;
        }
    }
    Sound { l, r, rate }
}

pub fn sine(rate: f32, freq: f32, level: f32, seconds: f32) -> Sound {
    let l: Vec<f32> = (0..(seconds * rate) as usize)
        .map(|i| level * (std::f64::consts::TAU * freq as f64 * i as f64 / rate as f64).sin() as f32)
        .collect();
    Sound { r: l.clone(), l, rate }
}

pub fn noise(rate: f32, level: f32, seconds: f32) -> Sound {
    let mut rng = Rng::new(4);
    let mut make = || (0..(seconds * rate) as usize).map(|_| level * rng.both()).collect::<Vec<_>>();
    Sound { l: make(), r: make(), rate }
}

fn phrase(low: u8) -> Vec<(f32, Event)> {
    let keys = [low, low + 7, low + 12, low + 16, low + 19];
    let mut out = Vec::new();
    for (k, key) in keys.iter().enumerate() {
        out.push((0.02 + k as f32 * 0.12, Event::On { key: *key, ch: 0, vel: 0.35 + 0.15 * k as f32 }));
        out.push((1.0, Event::Off { key: *key, ch: 0, vel: 0.5 }));
    }
    out
}

/// What every plugin has to pass, with every one of its sounds. Panics with the reasons.
pub fn check(spec: &'static Spec) {
    let presets = (spec.presets)();
    let mut faults: Vec<String> = Vec::new();
    let defs = spec.all_defs();
    for (i, d) in defs.iter().enumerate() {
        if defs[..i].iter().any(|e| e.id == d.id) {
            faults.push(format!("the id {:?} is there twice", d.id));
        }
        let v = d.default();
        if (d.plain(d.norm(v, defs.len()), defs.len()) - v).abs() > 1e-3 * v.abs().max(1.0) {
            faults.push(format!("{} has a default outside its range", d.id));
        }
    }
    for (i, p) in presets.iter().enumerate() {
        if presets[..i].iter().any(|q| q.name == p.name) {
            faults.push(format!("two sounds are called {:?}", p.name));
        }
        for (k, v) in &p.values {
            let d = &defs[*k];
            if (d.plain(d.norm(*v, defs.len()), defs.len()) - v).abs() > 1e-3 * v.abs().max(1.0) {
                faults.push(format!("{}: {} = {v} is outside the range", p.name, d.id));
            }
        }
    }
    let threads = 8;
    let results: Vec<Vec<String>> = std::thread::scope(|s| {
        let handles: Vec<_> = (0..threads)
            .map(|t| {
                let presets = &presets;
                s.spawn(move || {
                    presets.iter().enumerate().filter(|(i, _)| i % threads == t).flat_map(|(_, p)| try_preset(spec, p)).collect::<Vec<_>>()
                })
            })
            .chain([s.spawn(move || extremes(spec)), s.spawn(move || blocks(spec)), s.spawn(move || rates(spec))])
            .collect();
        handles.into_iter().map(|h| h.join().unwrap_or_else(|_| vec!["the sound crashed".into()])).collect()
    });
    faults.extend(results.into_iter().flatten());
    assert!(faults.is_empty(), "{}:\n  {}", spec.name, faults.join("\n  "));
}

/// Adds a hi-hat twice a second.
fn hats(m: &mut Sound) {
    let (mut rng, mut poles) = (Rng::new(5), [wright_dsp::Pole::default(); 2]);
    let (c, half) = (wright_dsp::corner(7000.0, m.rate), (0.5 * m.rate) as usize);
    for i in 0..m.l.len() {
        let t = ((i + half / 2) % half) as f32 / m.rate;
        let x = poles.iter_mut().fold(rng.both(), |x, p| p.high(x, c)) * (-t * 60.0).exp() * 0.5;
        m.l[i] += x;
        m.r[i] += x;
    }
}

fn stimulus(spec: &Spec, rate: f32, seconds: f32) -> (Vec<(f32, Event)>, Option<Sound>) {
    match spec.family {
        Family::Instrument => (phrase(48), None),
        Family::Effect => {
            let mut m = music(rate, seconds * 0.5);
            m.l.resize((seconds * rate) as usize, 0.0);
            m.r.resize((seconds * rate) as usize, 0.0);
            (Vec::new(), Some(m))
        }
    }
}

fn try_preset(spec: &'static Spec, p: &Preset) -> Vec<String> {
    let mut faults = Vec::new();
    let rate = 48_000.0;
    let (events, input) = stimulus(spec, rate, 3.0);
    let mut rig = Rig::new(spec, rate).load(p);
    let started = Instant::now();
    let s = rig.play(&events, 3.0, input.as_ref());
    let _ = started;
    if !s.is_finite() {
        faults.push(format!("{}: broken numbers", p.name));
    }
    let (peak, mut rms) = (s.peak(), s.cut(0.0, 1.4).rms());
    if rms < 0.004
        && let Some(mut m) = input
    {
        // Some effects wait for one kind of sound only, and the music has no hi-hats.
        m.l.fill(0.0);
        m.r.fill(0.0);
        hats(&mut m);
        rms = Rig::new(spec, rate).load(p).play(&events, 3.0, Some(&m)).cut(0.0, 1.4).rms();
    }
    if rms < 0.004 {
        faults.push(format!("{}: too quiet, {:.1} dB", p.name, wright_dsp::to_db(rms)));
    }
    if peak > 1.6 || rms > 0.42 {
        faults.push(format!("{}: too loud, peak {peak:.2}, average {:.1} dB", p.name, wright_dsp::to_db(rms)));
    }
    let dc = s.cut(0.5, 3.0).mono();
    let dc = dc.iter().sum::<f64>() / dc.len().max(1) as f64;
    if dc.abs() > 0.02 {
        faults.push(format!("{}: the wave is not centred, {dc:.3}", p.name));
    }
    faults
}

/// All controls at their ends and in wild combinations.
fn extremes(spec: &'static Spec) -> Vec<String> {
    let mut faults = Vec::new();
    let rate = 44_100.0;
    let n = spec.defs.len();
    let mut rng = Rng::new(31);
    let (events, input) = stimulus(spec, rate, 0.5);
    let volume = n + C::VOLUME as usize;
    let mut one = |what: String, set: &mut dyn FnMut(usize) -> f32| {
        let mut rig = Rig::new(spec, rate);
        for i in 0..rig.run.defs.len() {
            if i != volume && !(n..n + 2).contains(&i) {
                let x = set(i);
                rig.run.set(i, x);
            }
        }
        rig.run.jump();
        let s = rig.play(&events, 0.5, input.as_ref());
        if !s.is_finite() || s.peak() > 60.0 {
            faults.push(format!("{what}: peak {}", s.peak()));
        }
    };
    one("everything at the lowest".into(), &mut |_| 0.0);
    one("everything at the highest".into(), &mut |_| 1.0);
    for k in 0..24 {
        one(format!("random settings {k}"), &mut |_| {
            if rng.unit() < 0.4 { rng.bits() as f32 / u32::MAX as f32 } else { (rng.unit() > 0.5) as u8 as f32 }
        });
    }
    faults
}

/// Hosts cut the time into pieces of any size. The sound must not depend on it.
fn blocks(spec: &'static Spec) -> Vec<String> {
    let rate = 48_000.0;
    let Some(p) = (spec.presets)().into_iter().next() else {
        return vec!["there are no sounds".into()];
    };
    let (events, input) = stimulus(spec, rate, 0.8);
    let run = |block: usize| {
        let mut rig = Rig::new(spec, rate).load(&p);
        rig.block = block;
        rig.play(&events, 0.8, input.as_ref())
    };
    let (a, b) = (run(512), run(96));
    let (la, lb) = (a.rms(), b.rms());
    if (wright_dsp::to_db(la) - wright_dsp::to_db(lb)).abs() > 0.5 {
        return vec![format!("the level depends on the block size: {la} and {lb}")];
    }
    Vec::new()
}

fn rates(spec: &'static Spec) -> Vec<String> {
    let mut faults = Vec::new();
    let Some(p) = (spec.presets)().into_iter().next() else {
        return faults;
    };
    let level = |rate: f32| {
        let (events, input) = stimulus(spec, rate, 1.0);
        let s = Rig::new(spec, rate).load(&p).play(&events, 1.0, input.as_ref());
        (s.rms(), s.is_finite())
    };
    let base = level(48_000.0).0;
    for rate in [44_100.0, 96_000.0, 192_000.0] {
        let (rms, fine) = level(rate);
        if !fine || (wright_dsp::to_db(rms) - wright_dsp::to_db(base)).abs() > 2.5 {
            faults.push(format!("at {rate} Hz the level is {:.1} dB instead of {:.1} dB", wright_dsp::to_db(rms), wright_dsp::to_db(base)));
        }
    }
    faults
}

/// Share of real time that eight held notes (or music) need, for the slowest sound.
pub fn load(spec: &'static Spec) -> (f32, String) {
    let rate = 48_000.0;
    let mut worst = (0.0, String::new());
    let measure = |p: &Preset| {
        let mut rig = Rig::new(spec, rate).load(p);
        let (events, input) = match spec.family {
            Family::Instrument => {
                ([36, 43, 48, 52, 55, 60, 64, 67].iter().map(|k| (0.0, Event::On { key: *k, ch: 0, vel: 0.8 })).collect(), None)
            }
            Family::Effect => stimulus(spec, rate, 1.5),
        };
        // The first moment includes work that is done only once.
        rig.play(&events, 0.5, input.as_ref());
        let t = Instant::now();
        rig.play(&[], 1.5, input.as_ref());
        t.elapsed().as_secs_f32() / 1.5
    };
    for p in (spec.presets)() {
        let mut share = measure(&p);
        // Other programs only ever make it slower, so a suspicious one gets two more chances.
        for _ in 0..2 {
            if share > worst.0 {
                share = share.min(measure(&p));
            }
        }
        if share > worst.0 {
            worst = (share, p.name.clone());
        }
    }
    worst
}

/// Parameters without a host.
pub struct Loose(pub Vec<f32>);

impl Loose {
    pub fn new(defs: &[Def]) -> Self {
        Self(defs.iter().map(|d| d.norm(d.default(), defs.len())).collect())
    }
}

impl Link for Loose {
    fn norm(&self, i: usize) -> f32 {
        self.0[i]
    }
    fn begin(&mut self, _i: usize) {}
    fn set(&mut self, i: usize, norm: f32) {
        self.0[i] = norm;
    }
    fn end(&mut self, _i: usize) {}
}

/// The window as a picture. With a sound it is played for a moment first, so that displays show
/// something. `prepare` can change what the window has open.
pub fn picture(
    spec: &'static Spec,
    page: Page,
    browsing: bool,
    preset: Option<&str>,
    scale: f32,
    prepare: impl FnOnce(&mut Window),
) -> Picture {
    let presets = (spec.presets)();
    let p = preset.map_or_else(
        || presets.first().cloned().unwrap_or_default(),
        |n| presets.iter().find(|p| p.name == n).unwrap_or_else(|| panic!("there is no sound {n:?}")).clone(),
    );
    let mut rig = Rig::new(spec, 48_000.0).load(&p);
    let (mut events, input) = stimulus(spec, 48_000.0, 0.9);
    events.retain(|e| matches!(e.1, Event::On { .. }));
    rig.play(&events, 0.9, input.as_ref());
    let defs = rig.run.defs.clone();
    let mut link = Loose::new(&defs);
    let mut window = Window::new(spec, rig.shared.clone(), defs);
    window.load(&mut link, &p);
    window.page = page;
    window.browsing = browsing;
    prepare(&mut window);
    let peaks: Vec<f32> = rig.shared.peaks.iter().map(|p| p.get()).collect();
    let mut off = Offscreen::new(Window::size(spec) * scale, 1.0);
    off.ctx.set_fonts(fonts());
    off.ctx.set_zoom_factor(scale);
    let mut last = None;
    for _ in 0..4 {
        for (a, b) in rig.shared.peaks.iter().zip(&peaks) {
            a.set(*b);
        }
        last = Some(off.frame(0.05, Vec::new(), |ui| window.show(ui, &mut link)));
    }
    off.draw(last.expect("there was a frame"))
}

/// Loads WAV files for tests by hand.
pub fn read_wav(path: &str) -> Sound {
    let t = crate::audio::read(std::path::Path::new(path), 600.0).expect("a readable file");
    Sound { l: t[1..].iter().step_by(2).copied().collect(), r: t[2..].iter().step_by(2).copied().collect(), rate: t[0] }
}

#[cfg(feature = "pictures")]
pub fn save_picture(p: &Picture, path: &str) {
    image::save_buffer(path, &p.rgba, p.width as u32, p.height as u32, image::ColorType::Rgba8).expect("the picture can be written");
}

/// The workbench of a crate with plugins: `look`, `hear`, `levels`, `load` and `check`.
#[cfg(feature = "pictures")]
pub fn bench(specs: &[&'static Spec]) {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let find = |id: &str| *specs.iter().find(|s| s.id == id).unwrap_or_else(|| panic!("there is no {id:?}"));
    let arg = |k: usize| args.get(k).map(String::as_str);
    let page = |name: &str| match name {
        "effects" => (Page::Effects, false),
        "movement" => (Page::Movement, false),
        "keyboard" => (Page::Keyboard, false),
        "sounds" => (Page::Play, true),
        _ => (Page::Play, false),
    };
    match (arg(0), arg(1)) {
        // look <id> <play|effects|movement|keyboard|sounds> <file.png> [preset] [scale] [name=number for the face]…
        (Some("look"), Some(id)) => {
            let (p, browsing) = page(arg(2).unwrap_or("play"));
            let scale = arg(5).and_then(|s| s.parse().ok()).unwrap_or(1.0);
            let pic = picture(find(id), p, browsing, arg(4).filter(|n| !n.is_empty() && *n != "-"), scale, |w| {
                for a in args.iter().skip(6) {
                    if let Some((k, v)) = a.split_once('=') {
                        w.number(Box::leak(k.to_owned().into_boxed_str()), v.parse().expect("a number"));
                    }
                }
            });
            save_picture(&pic, arg(3).unwrap_or("look.png"));
        }
        // hear <id> <preset> <file.wav> [lowest key]
        (Some("hear"), Some(id)) => {
            let spec = find(id);
            let mut rig = Rig::new(spec, 48_000.0).preset(arg(2).expect("a sound"));
            let low = arg(4).and_then(|k| k.parse().ok()).unwrap_or(48);
            let sound = match spec.family {
                Family::Instrument => rig.play(&phrase(low), 4.0, None),
                Family::Effect => rig.play(&[], 6.0, Some(&music(48_000.0, 6.0))),
            };
            sound.write(arg(3).unwrap_or("hear.wav"));
        }
        (Some("levels"), Some(id)) => {
            let spec = find(id);
            for p in (spec.presets)() {
                let (events, input) = stimulus(spec, 48_000.0, 2.0);
                // Turned down, so that the last limiter does not hide anything.
                let s = Rig::new(spec, 48_000.0).load(&p).common(C::VOLUME, -24.0).play(&events, 2.0, input.as_ref());
                let t = s.cut(0.0, 1.2);
                println!(
                    "{:<32} average {:>6.1} dB  peak {:>6.1} dB  bright {:>6.0} Hz",
                    p.name,
                    wright_dsp::to_db(t.rms()) + 24.0,
                    wright_dsp::to_db(s.peak()) + 24.0,
                    t.brightness()
                );
            }
        }
        // scale <id> [sound]: how every sixth key sounds, soft, normal and loud
        (Some("scale"), Some(id)) => {
            let spec = find(id);
            let p = arg(2).map(|n| (spec.presets)().into_iter().find(|p| p.name == n).expect("a sound"));
            for key in (24..=108).step_by(6) {
                print!("{key:>4}");
                for vel in [0.25, 0.6, 1.0] {
                    let mut rig = Rig::new(spec, 48_000.0);
                    if let Some(p) = &p {
                        rig = rig.load(p);
                    }
                    let s = rig.common(C::VOLUME, -24.0).note(key, vel, 2.5, 2.8);
                    let t = s.cut(0.0, 0.4);
                    let level = |a: f32| wright_dsp::to_db(s.cut(a, a + 0.15).rms());
                    print!(
                        "   {:>6.1} dB  peak {:>6.1}  {:>5.0} Hz  -{:>4.1} dB/s",
                        wright_dsp::to_db(t.rms()) + 24.0,
                        wright_dsp::to_db(s.peak()) + 24.0,
                        t.brightness(),
                        (level(0.15) - level(2.15)) / 2.0
                    );
                }
                println!();
            }
        }
        (Some("load"), None) => {
            for s in specs {
                let (share, name) = load(s);
                println!("{:<16} {:>5.1} % ({name})", s.name, share * 100.0);
            }
        }
        (Some("load"), Some(id)) => {
            let (share, name) = load(find(id));
            println!("{:.1} % of real time in the slowest sound, {name}", share * 100.0);
        }
        (Some("check"), Some(id)) => check(find(id)),
        _ => println!(
            "look <id> <page> <file.png> [sound] [scale] [name=number]… | hear <id> <sound> <file.wav> [key] | levels <id> | load [id] | check <id>"
        ),
    }
}
