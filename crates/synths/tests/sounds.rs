//! Listens to the sounds of the three big synthesizers with numbers, because nobody hears them here:
//! a Reese bass has to beat above a steady and narrow bottom, a pluck bass has to be quick, and no
//! new sound may be a copy of another one. The table behind it:
//! `cargo test --profile quick -p wright-synths --test sounds -- --ignored --nocapture table`

use wright_core::common::C;
use wright_core::harness::{Rig, Sound};
use wright_core::{Event, Preset, Spec};
use wright_dsp::spectrum::amplitude_spectrum;
use wright_synths::{analog, fm, wave};

const SPECS: [&Spec; 3] = [&wave::SPEC, &analog::SPEC, &fm::SPEC];
const RATE: f32 = 48_000.0;
const REESE: &str = "Reese basses";
const PLUCK: &str = "Pluck basses";
const BETWEEN: &str = "Between four";
/// The basses here sound an octave below their key: this one is an A of 55 Hz.
const LOW_A: u8 = 45;
/// The sound is played this much softer, so that the last limiter does not hide anything.
const DOWN: f32 = 24.0;

fn rig(spec: &'static Spec, p: &Preset) -> Rig {
    Rig::new(spec, RATE).load(p).common(C::VOLUME, -DOWN)
}

fn to_db(x: f64) -> f64 {
    20.0 * x.max(1e-9).log10()
}

/// The value below which this part of the list lies.
fn part(list: &[f64], at: f64) -> f64 {
    let mut v = list.to_vec();
    v.sort_by(f64::total_cmp);
    v.get(((v.len().max(1) - 1) as f64 * at).round() as usize).copied().unwrap_or(0.0)
}

fn rms(x: &[f64]) -> f64 {
    (x.iter().map(|x| x * x).sum::<f64>() / x.len().max(1) as f64).sqrt()
}

/// What makes a Reese bass.
#[derive(Debug, Default, Clone, Copy)]
struct Beating {
    /// How far the harmonics from 80 to 1000 Hz go up and down, in dB, the strong ones count more.
    moves: f64,
    /// The same change between two moments half a second apart, at the time when least happens.
    least: f64,
    /// How far the level below 120 Hz goes up and down, in dB.
    bottom: f64,
    /// Difference of left and right below 120 Hz against their sum, in dB.
    side: f64,
}

/// Everything below `hz`, falling by 24 dB for an octave.
fn lows(x: &[f64], hz: f64) -> Vec<f64> {
    let mut y = x.to_vec();
    for q in [0.541_196, 1.306_563] {
        let w = std::f64::consts::TAU * hz / RATE as f64;
        let (s, c) = w.sin_cos();
        let a = s / (2.0 * q);
        let (b, a0) = ((1.0 - c) / 2.0, 1.0 + a);
        let mut z = [0.0; 2];
        for x in &mut y {
            let out = (b * *x) / a0 + z[0];
            z[0] = 2.0 * b * *x / a0 + 2.0 * c * out / a0 + z[1];
            z[1] = b * *x / a0 - (1.0 - a) * out / a0;
            *x = out;
        }
    }
    y
}

fn beating(spec: &'static Spec, p: &Preset) -> Beating {
    let s = rig(spec, p).note(LOW_A, 0.8, 4.6, 4.6);
    // A stab is over early, so it is judged while it sounds.
    let short = s.cut(1.2, 1.6).rms() < 0.05 * s.cut(0.0, 0.3).rms();
    let (from, to) = if short { (0.02, 0.5) } else { (0.5, 4.5) };
    let s = s.cut(from, to);
    let mono = s.mono();
    const N: usize = 4096;
    let bin = RATE as f64 / N as f64;
    // Levels of the harmonics of 55 Hz, moment by moment.
    let rows: Vec<Vec<f64>> = (0..mono.len().saturating_sub(N))
        .step_by(RATE as usize / 50)
        .map(|at| {
            let spectrum = amplitude_spectrum(&mono[at..at + N]);
            (2..=18)
                .map(|h| {
                    let hz = 55.0 * h as f64;
                    let (a, b) = (((hz - 25.0) / bin).ceil() as usize, ((hz + 25.0) / bin).floor() as usize);
                    spectrum[a..=b].iter().map(|x| x * x).sum::<f64>().sqrt()
                })
                .collect()
        })
        .collect();
    let mean: Vec<f64> = (0..17).map(|h| rms(&rows.iter().map(|r| r[h]).collect::<Vec<_>>())).collect();
    let top = mean.iter().copied().fold(1e-9, f64::max);
    let weight: Vec<f64> = mean.iter().map(|m| if *m > 0.01 * top { *m } else { 0.0 }).collect();
    let all: f64 = weight.iter().sum::<f64>().max(1e-9);
    // Nobody hears how deep a gap is beyond 30 dB.
    let level = |r: &[f64], h: usize| to_db(r[h] / mean[h].max(1e-9)).max(-30.0);
    let moves = (0..17)
        .map(|h| {
            let list: Vec<f64> = rows.iter().map(|r| level(r, h)).collect();
            weight[h] * (part(&list, 0.92) - part(&list, 0.08))
        })
        .sum::<f64>()
        / all;
    let apart = if short { 8 } else { 25 };
    let steps: Vec<f64> = rows
        .windows(apart + 1)
        .map(|w| (0..17).map(|h| weight[h] * (level(&w[apart], h) - level(&w[0], h)).abs()).sum::<f64>() / all)
        .collect();
    // Averaged over a second, so that two crossings do not count as standing still.
    let least = steps.windows((steps.len() / 2).clamp(1, 50)).map(|w| w.iter().sum::<f64>() / w.len() as f64).fold(f64::MAX, f64::min);

    let (l, r): (Vec<f64>, Vec<f64>) = (s.l.iter().map(|x| *x as f64).collect(), s.r.iter().map(|x| *x as f64).collect());
    let (l, r) = (lows(&l, 120.0), lows(&r, 120.0));
    let mid: Vec<f64> = l.iter().zip(&r).map(|(a, b)| 0.5 * (a + b)).collect();
    let side: Vec<f64> = l.iter().zip(&r).map(|(a, b)| 0.5 * (a - b)).collect();
    let skip = (0.1 * RATE) as usize;
    let list: Vec<f64> = mid[skip.min(mid.len() / 4)..].chunks_exact((0.0909 * RATE) as usize).map(|c| to_db(rms(c))).collect();
    let bottom = if short { 0.0 } else { part(&list, 0.92) - part(&list, 0.08) };
    Beating { moves, least, bottom, side: to_db(rms(&side) / rms(&mid).max(1e-9)) }
}

/// What makes a pluck bass, times in milliseconds.
#[derive(Debug, Default, Clone, Copy)]
struct Quick {
    attack: f64,
    /// Until it has fallen by 20 dB while the key is held.
    decay: f64,
    /// How far each of eight quick notes stands out of the one before, in dB, for the worst one.
    rise: f64,
    /// Level of the lowest note against the highest of them, in dB.
    slope: f64,
}

fn quick(spec: &'static Spec, p: &Preset) -> Quick {
    // Sounds as 130 Hz, where a quarter of a turn is below 2 ms.
    let s = rig(spec, p).note(60, 0.8, 2.0, 2.0).mono();
    let top = s[..(0.06 * RATE) as usize].iter().fold(0f64, |m, x| m.max(x.abs()));
    let attack = s.iter().position(|x| x.abs() >= 0.5 * top).unwrap_or(0) as f64 / RATE as f64 * 1000.0;
    let s = rig(spec, p).note(LOW_A, 0.8, 2.0, 2.0).mono();
    let step = (0.0182 * RATE) as usize;
    let list: Vec<f64> = s.windows(step).step_by(step / 4).map(rms).collect();
    let (at, top) = list.iter().enumerate().fold((0, 0.0), |m, (k, x)| if *x > m.1 { (k, *x) } else { m });
    let end = list[at..].iter().position(|x| *x < 0.1 * top).unwrap_or(list.len());
    let decay = (at + end) as f64 * 18.2 / 4.0;
    // Sixteenths at 140 beats a minute, from E1 to C3 as they sound.
    let keys = [40u8, 43, 45, 48, 52, 55, 57, 60];
    let gap = 60.0 / 140.0 / 4.0;
    let events: Vec<(f32, Event)> = keys
        .iter()
        .enumerate()
        .flat_map(|(k, key)| {
            let t = k as f32 * gap;
            [(t, Event::On { key: *key, ch: 0, vel: 0.8 }), (t + 0.6 * gap, Event::Off { key: *key, ch: 0, vel: 0.5 })]
        })
        .collect();
    let s = rig(spec, p).play(&events, 1.0, None);
    let loud = |a: f32, b: f32| to_db(s.cut(a, b).rms() as f64);
    let first = |k: usize| loud(k as f32 * gap + 0.002, k as f32 * gap + 0.040);
    let rise = (1..8).map(|k| first(k) - loud(k as f32 * gap - 0.022, k as f32 * gap)).fold(f64::MAX, f64::min);
    Quick { attack, decay, rise, slope: first(0).max(first(1)) - first(7).max(first(6)) }
}

const BANDS: usize = 26;
const TIMES: [f32; 7] = [0.0, 0.04, 0.12, 0.3, 0.6, 1.0, 1.6];
const FLOOR: f64 = -48.0;

/// How a sound looks: bands from 40 Hz to 16 kHz in six stretches of time, how much each stretch
/// moves within itself, and how wide it is.
struct Look {
    bands: Vec<f64>,
    moves: Vec<f64>,
    wide: f64,
}

fn look(spec: &'static Spec, p: &Preset, key: u8) -> Look {
    hear(spec, p, key, None)
}

/// The same with the first macro (0), the second one (1) or the wheel (2) turned up.
fn hear(spec: &'static Spec, p: &Preset, key: u8, turned: Option<usize>) -> Look {
    let r = rig(spec, p);
    let (mut r, wheel) = match turned {
        Some(0) => (r.common(C::MACRO1, 1.0), 0.0),
        Some(1) => (r.common(C::MACRO2, 1.0), 0.0),
        Some(_) => (r, 1.0),
        None => (r, 0.0),
    };
    let events = [
        (0.0, Event::Cc { ch: 0, cc: 1, value: wheel }),
        (0.0, Event::On { key, ch: 0, vel: 0.8 }),
        (1.0, Event::Off { key, ch: 0, vel: 0.5 }),
    ];
    let s = r.play(&events, 1.6, None);
    let mono = s.mono();
    const N: usize = 2048;
    let bin = RATE as f64 / N as f64;
    let edge = |k: usize| 40.0 * 400f64.powf(k as f64 / BANDS as f64);
    let mut rows: Vec<Vec<Vec<f64>>> = vec![Vec::new(); TIMES.len() - 1];
    let mut padded = vec![0.0; N / 2];
    padded.extend(&mono);
    padded.extend(vec![0.0; N / 2]);
    for at in (0..mono.len()).step_by(480) {
        let t = at as f32 / RATE;
        let k = TIMES[1..].iter().position(|e| t < *e).unwrap_or(TIMES.len() - 2);
        let spectrum = amplitude_spectrum(&padded[at..at + N]);
        let row = (0..BANDS)
            .map(|b| {
                let (a, z) = (edge(b) / bin, edge(b + 1) / bin);
                let (i, j) = (a.floor() as usize, (z.ceil() as usize).max(a.floor() as usize + 1));
                spectrum[i..j].iter().map(|x| x * x).sum::<f64>()
            })
            .collect();
        rows[k].push(row);
    }
    let mean = |rows: &[Vec<f64>], b: usize| rows.iter().map(|r| r[b]).sum::<f64>() / rows.len().max(1) as f64;
    let top = rows.iter().flat_map(|r| (0..BANDS).map(|b| mean(r, b))).fold(1e-18, f64::max);
    let level = |x: f64| (10.0 * (x / top).max(1e-9).log10()).max(FLOOR);
    let bands = rows.iter().flat_map(|r| (0..BANDS).map(|b| level(mean(r, b))).collect::<Vec<_>>()).collect();
    let moves = rows
        .iter()
        .map(|r| {
            let total: f64 = (0..BANDS).map(|b| level(mean(r, b)) - FLOOR).sum::<f64>().max(1.0);
            (0..BANDS)
                .map(|b| {
                    let m = r.iter().map(|x| level(x[b])).sum::<f64>() / r.len().max(1) as f64;
                    let v = (r.iter().map(|x| (level(x[b]) - m).powi(2)).sum::<f64>() / r.len().max(1) as f64).sqrt();
                    v * (level(mean(r, b)) - FLOOR)
                })
                .sum::<f64>()
                / total
        })
        .collect();
    let (mut mid, mut side) = (1e-12, 0.0);
    for (l, r) in s.l.iter().zip(&s.r) {
        mid += (l + r).powi(2) as f64;
        side += (l - r).powi(2) as f64;
    }
    Look { bands, moves, wide: (side / mid).sqrt().min(1.0) }
}

/// How far two sounds are apart, in dB.
fn apart(a: &Look, b: &Look) -> f64 {
    let (mut sum, mut all) = (0.0, 1e-9);
    for (x, y) in a.bands.iter().zip(&b.bands) {
        let w = (x.max(*y) - FLOOR) / -FLOOR;
        sum += w * (x - y).powi(2);
        all += w;
    }
    let moves = a.moves.iter().zip(&b.moves).map(|(x, y)| (x - y).powi(2)).sum::<f64>() / a.moves.len() as f64;
    (sum / all + moves + (8.0 * (a.wide - b.wide)).powi(2)).sqrt()
}

/// Works through a list with several threads and keeps the order.
fn each<P: Sync, T: Send, R: Fn(&P) -> T + Sync>(list: &[P], f: R) -> Vec<T> {
    const THREADS: usize = 6;
    let mut parts: Vec<Vec<(usize, T)>> = std::thread::scope(|s| {
        let f = &f;
        let work = |t: usize| move || list.iter().enumerate().filter(|(i, _)| i % THREADS == t).map(|(i, p)| (i, f(p))).collect::<Vec<_>>();
        let handles: Vec<_> = (0..THREADS).map(|t| s.spawn(work(t))).collect();
        handles.into_iter().map(|h| h.join().expect("no sound crashes")).collect()
    });
    let mut all: Vec<(usize, T)> = parts.iter_mut().flat_map(std::mem::take).collect();
    all.sort_by_key(|x| x.0);
    all.into_iter().map(|x| x.1).collect()
}

fn bank(spec: &'static Spec, name: &str) -> Vec<Preset> {
    (spec.presets)().into_iter().filter(|p| p.bank == name).collect()
}

/// The phrase of the workbench: average of the first 1.2 seconds and peak, in dB.
fn levels(spec: &'static Spec, p: &Preset) -> (f64, f64) {
    let keys = [48u8, 55, 60, 64, 67];
    let mut events = Vec::new();
    for (k, key) in keys.iter().enumerate() {
        events.push((0.02 + k as f32 * 0.12, Event::On { key: *key, ch: 0, vel: 0.35 + 0.15 * k as f32 }));
        events.push((1.0, Event::Off { key: *key, ch: 0, vel: 0.5 }));
    }
    let s: Sound = rig(spec, p).play(&events, 2.0, None);
    (to_db(s.cut(0.0, 1.2).rms() as f64) + DOWN as f64, to_db(s.peak() as f64) + DOWN as f64)
}

#[test]
fn reese_basses_beat_above_a_steady_bottom() {
    let mut bad = Vec::new();
    for (spec, least) in SPECS.into_iter().zip([30, 24, 14]) {
        let list = bank(spec, REESE);
        assert!(list.len() >= least, "{}: {} Reese basses", spec.name, list.len());
        for (p, b) in list.iter().zip(each(&list, |p| beating(spec, p))) {
            if b.moves < 6.0 || b.least < 1.5 || b.bottom > 5.0 || b.side > -12.0 {
                bad.push(format!("{} {}: {b:.1?}", spec.name, p.name));
            }
        }
    }
    assert!(bad.is_empty(), "\n{}", bad.join("\n"));
}

#[test]
fn pluck_basses_are_quick() {
    let mut bad = Vec::new();
    for (spec, least) in SPECS.into_iter().zip([30, 24, 24]) {
        let list = bank(spec, PLUCK);
        assert!(list.len() >= least, "{}: {} pluck basses", spec.name, list.len());
        for (p, q) in list.iter().zip(each(&list, |p| quick(spec, p))) {
            if q.attack > 5.0 || !(50.0..=750.0).contains(&q.decay) || q.rise < 3.0 || q.slope.abs() > 12.0 {
                bad.push(format!("{} {}: {q:.1?}", spec.name, p.name));
            }
        }
    }
    assert!(bad.is_empty(), "\n{}", bad.join("\n"));
}

#[test]
fn no_sound_is_a_copy_of_another_one() {
    let mut bad = Vec::new();
    for spec in SPECS {
        let list = (spec.presets)();
        let looks = each(&list, |p| look(spec, p, 48));
        for (i, a) in looks.iter().enumerate() {
            for (j, b) in looks.iter().enumerate().take(i) {
                // Those begin in one of the four sounds they stand between.
                let d = if list[i].bank == BETWEEN || list[j].bank == BETWEEN { f64::MAX } else { apart(a, b) };
                if d < 3.0 {
                    bad.push(format!("{}: {} and {} are only {d:.1} dB apart", spec.name, list[j].name, list[i].name));
                }
            }
        }
    }
    assert!(bad.is_empty(), "\n{}", bad.join("\n"));
}

/// How far the two macros and the wheel move a sound when they are turned all the way up, in dB.
fn hands(spec: &'static Spec, p: &Preset, plain: &Look) -> [f64; 3] {
    [0, 1, 2].map(|k| apart(plain, &hear(spec, p, 48, Some(k))))
}

/// Everything about the sounds of one plugin (`SYNTH=wavewright`) or of all three.
#[test]
#[ignore = "prints a table for whoever writes sounds"]
fn table() {
    let wanted = std::env::var("SYNTH").unwrap_or_default();
    for spec in SPECS.into_iter().filter(|s| wanted.is_empty() || s.id == wanted) {
        let list = (spec.presets)();
        let looks = each(&list, |p| look(spec, p, 48));
        let turned = each(&(0..list.len()).collect::<Vec<_>>(), |i| hands(spec, &list[*i], &looks[*i]));
        let loud = each(&list, |p| levels(spec, p));
        let extra = each(&list, |p| match p.bank.as_str() {
            REESE => {
                let b = beating(spec, p);
                format!("moves {:.1} least {:.1} bottom {:.1} side {:.0}", b.moves, b.least, b.bottom, b.side)
            }
            PLUCK => {
                let q = quick(spec, p);
                format!("attack {:.1} decay {:.0} rise {:.1} slope {:.1}", q.attack, q.decay, q.rise, q.slope)
            }
            _ => String::new(),
        });
        let bright = each(&list, |p| rig(spec, p).note(48, 0.8, 1.0, 1.0).brightness());
        for (i, p) in list.iter().enumerate() {
            let (near, d) =
                (0..list.len()).filter(|j| *j != i).map(|j| (j, apart(&looks[i], &looks[j]))).min_by(|a, b| a.1.total_cmp(&b.1)).unwrap();
            let [one, two, wheel] = turned[i];
            println!(
                "{}|{}|{}|{:.1}|{:.1}|{:.0}|{d:.1}|{}|{one:.1} {two:.1} {wheel:.1}|{}",
                spec.id, p.bank, p.name, loud[i].0, loud[i].1, bright[i], list[near].name, extra[i]
            );
        }
    }
}

/// The sounds that need most work, with eight held notes, as a share of real time.
#[test]
#[ignore = "prints times, which only mean something on a quiet computer"]
fn work() {
    for spec in SPECS {
        let on: Vec<(f32, Event)> = [36, 43, 48, 52, 55, 60, 64, 67].map(|key| (0.0, Event::On { key, ch: 0, vel: 0.8 })).to_vec();
        let mut list: Vec<(f32, String)> = (spec.presets)()
            .iter()
            .map(|p| {
                let once = || {
                    let mut r = Rig::new(spec, RATE).load(p);
                    r.play(&on, 0.5, None);
                    let t = std::time::Instant::now();
                    r.play(&[], 1.0, None);
                    t.elapsed().as_secs_f32()
                };
                ((0..3).map(|_| once()).fold(f32::MAX, f32::min), format!("{} / {}", p.bank, p.name))
            })
            .collect();
        list.sort_by(|a, b| b.0.total_cmp(&a.0));
        for (t, name) in &list[..25] {
            println!("{}|{:.1} %|{name}", spec.id, t * 100.0);
        }
    }
}
