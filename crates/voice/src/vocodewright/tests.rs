use super::P::*;
use super::{KINDS, LEARNED, OWN, ROOTS, SPEC};
use crate::testing::*;
use wright_core::Event;
use wright_core::harness::{Rig, Sound, noise};
use wright_dsp::hz;

const RATE: f32 = 48_000.0;

/// One plain saw on A2, nothing behind it.
fn rig() -> Rig {
    let r = Rig::new(&SPEC, RATE)
        .with(WALK, 0.0)
        .with(OCTAVE, 2.0)
        .with(UNISON, 1.0)
        .with(SUB, 0.0)
        .with(NOISE, 0.0)
        .with(WIDE, 0.0)
        .with(TOGETHER, 0.0);
    r.shared.set_array(ROOTS, vec![9.0; 8]);
    r.shared.set_array(KINDS, vec![0.0; 8]);
    r
}

fn on(key: u8, t: f32) -> (f32, Event) {
    (t, Event::On { key, ch: 0, vel: 0.8 })
}

fn off(key: u8, t: f32) -> (f32, Event) {
    (t, Event::Off { key, ch: 0, vel: 0.5 })
}

/// The voice as an ear hears it: loudness in 18 bands, a hundred times a second, in dB.
fn words(x: &[f32]) -> Vec<[f32; 18]> {
    let n = 1536;
    (0..(x.len() - n) / 480)
        .map(|t| {
            let part: Vec<f64> = x[t * 480..t * 480 + n].iter().map(|v| *v as f64).collect();
            let s = wright_dsp::spectrum::amplitude_spectrum(&part);
            std::array::from_fn(|k| {
                let f = |k: f32| 180.0 * (7000f32 / 180.0).powf(k / 18.0);
                let bin = |f: f32| (f * n as f32 / RATE) as usize;
                let (a, b) = (bin(f(k as f32) * 0.92).max(1), bin(f(k as f32 + 1.0) * 1.08));
                (10.0 * (s[a..=b].iter().map(|x| x * x).sum::<f64>() + 1e-9).log10() as f32).max(-60.0)
            })
        })
        .collect()
}

/// How much of the movement of a voice is in another sound: 1 is all of it, 0 none.
fn understood(a: &Sound, b: &Sound) -> f32 {
    // Loudness by itself does not count.
    let same = a.rms() / b.rms();
    let (a, b) = (words(&a.l), words(&b.l.iter().map(|x| x * same).collect::<Vec<_>>()));
    let n = a.len().min(b.len());
    let mut sum = 0.0;
    for k in 0..18 {
        let (x, y): (Vec<f32>, Vec<f32>) = (0..n).map(|t| (a[t][k], b[t][k])).unzip();
        let mean = |v: &[f32]| v.iter().sum::<f32>() / n as f32;
        let (mx, my) = (mean(&x), mean(&y));
        let (mut xy, mut xx, mut yy) = (0.0, 1e-9, 1e-9);
        for (p, q) in x.iter().zip(&y) {
            xy += (p - mx) * (q - my);
            xx += (p - mx) * (p - mx);
            yy += (q - my) * (q - my);
        }
        sum += xy / (xx * yy as f32).sqrt();
    }
    sum / 18.0
}

#[test]
fn words_stay_words() {
    // The test voice changes its vowel all the time and has two hisses.
    let song = take(RATE, 0.0);
    let itself = song.rms();
    let mut all = Vec::new();
    for (name, set, least) in [
        ("8 bands", vec![(BANDS, 0.0)], 0.6),
        ("16 bands", vec![(BANDS, 2.0)], 0.7),
        ("24 bands", vec![(BANDS, 4.0)], 0.75),
        ("64 bands", vec![(BANDS, 8.0)], 0.75),
        ("speech model", vec![(MODE, 1.0)], 0.75),
        ("talk box", vec![(MODE, 2.0)], 0.6),
    ] {
        let mut r = rig();
        for (p, x) in &set {
            r = r.with(*p, *x);
        }
        let s = r.play(&[], 7.0, Some(&song));
        s.write(&format!("../../target/look/vocodewright-{}.wav", name.replace(' ', "-")));
        let (x, level) = (understood(&song, &s), 20.0 * (s.rms() / itself).log10());
        println!("{name:<14} {x:.3} of the voice, {level:+.1} dB");
        all.push((name, x, least, level));
    }
    for (name, x, least, level) in &all {
        assert!(x > least && level.abs() < 4.0, "{name}: {x} {level}");
    }
    assert!(all[2].1 > all[0].1);
}

#[test]
fn bands_together_are_flat() {
    // All bands open: what goes in has to come out, whatever their number.
    let x = noise(RATE, 0.3, 4.0);
    for bands in super::COUNTS {
        let mut b = super::bank::Bank::new(RATE);
        let plan = super::bank::Plan { bands, low: 110.0, high: 9500.0, shift: 0.0, stretch: 0.0, sharp: 1.0, order: 0 };
        b.set(plan);
        b.level = [1.0; super::bank::MOST];
        let how = super::bank::Move { attack: 0.001, release: 0.01, freeze: true, clear: 0.0, wide: 0.0 };
        let (mut l, mut r) = (vec![0f32; x.l.len()], vec![0f32; x.l.len()]);
        for ((x, l), r) in x.l.chunks(32).zip(l.chunks_mut(32)).zip(r.chunks_mut(32)) {
            b.run(x, [x, x], &[1.0; super::bank::MOST], &how, [l, r]);
        }
        let (a, c) = (outline(&x.l[48_000..], RATE), outline(&l[48_000..], RATE));
        let mean = c.iter().zip(&a).map(|(p, q)| p - q).sum::<f32>() / 60.0;
        let worst = c.iter().zip(&a).map(|(p, q)| (p - q - mean).abs()).fold(0f32, f32::max);
        println!("{bands} bands: at most {worst:.2} dB from flat between 200 and 5000 Hz");
        assert!(worst < 2.0);
    }
}

#[test]
fn the_notes_are_those_of_the_synth() {
    let song = sing(RATE, 2.0, |_| Now { note: 53.4, vowel: 0.4, level: 1.0, ..Now::default() });
    for mode in [0.0, 1.0, 2.0] {
        // A2 from the chord, then whatever is played.
        let s = rig().with(MODE, mode).play(&[on(52, 1.0)], 2.0, Some(&song));
        let (a, b) = (hear(&s.l, RATE, 0.8, 45.0), hear(&s.l, RATE, 1.7, 52.0));
        println!("kind {mode}: {a:.3}, then {b:.3}");
        assert!((a - 45.0).abs() < 0.02 && (b - 52.0).abs() < 0.02);
    }
    // A chord, and none of the notes beside it.
    let r = rig().with(BANDS, 8.0);
    r.shared.set_array(KINDS, vec![4.0; 8]);
    let mut r = r;
    let s = r.play(&[], 2.0, Some(&song)).cut(0.6, 1.8);
    for (note, there) in [(45.0, true), (48.0, true), (52.0, true), (46.0, false), (50.0, false)] {
        // The third overtone of D3 lies at 440.5 Hz and the fourth of A2 at 440. What belongs to
        // the chord as well says nothing about a note beside it.
        let shared = |f: f32| [45.0, 48.0, 52.0].iter().any(|c| (1..12).any(|k| (hz(*c) * k as f32 - f).abs() < 4.0));
        let x = (1..5).map(|k| hz(note) * k as f32).filter(|f| there || !shared(*f)).map(|f| s.tone(f)).fold(-200f32, f32::max);
        println!("{note}: {x:.1} dB");
        assert_eq!(x > -45.0, there);
    }
}

#[test]
fn it_knows_songs_by_heart() {
    let song = sing(RATE, 5.0, |_| Now { note: 57.0, vowel: 0.4, level: 1.0, ..Now::default() });
    let mut r = rig().with(WALK, 3.0).with(COUNT, 2.0);
    r.shared.set_array(ROOTS, vec![9.0, 4.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]);
    r.run.ctx.playing = true;
    r.run.ctx.beat = 0.0;
    // 120 beats a minute: a bar takes two seconds.
    let s = r.play(&[], 4.5, Some(&song));
    let (a, b) = (hear(&s.l, RATE, 1.0, 45.0), hear(&s.l, RATE, 3.0, 40.0));
    println!("first bar {a:.2}, second {b:.2}");
    assert!((a - 45.0).abs() < 0.02 && (b - 40.0).abs() < 0.02);
    // The melody that is sung, moved into the scale.
    let mut r = rig().with(NOTES, 2.0).with(OCTAVE, 3.0);
    let s = r.play(
        &[],
        2.0,
        Some(&sing(RATE, 2.0, |t| Now { note: if t < 1.0 { 60.3 } else { 64.7 }, vowel: 0.4, level: 1.0, ..Now::default() })),
    );
    let (a, b) = (hear(&s.l, RATE, 0.7, 60.0), hear(&s.l, RATE, 1.7, 65.0));
    println!("sung 60.3 and 64.7, spoken {a:.2} and {b:.2}");
    assert!((a - 60.0).abs() < 0.02 && (b - 65.0).abs() < 0.02);
}

#[test]
fn keys_do_what_they_say() {
    let song = sing(RATE, 3.0, |_| Now { note: 57.0, vowel: 0.4, level: 1.0, ..Now::default() });
    let loud = |s: &Sound, note: f32| (1..5).map(|k| s.tone(hz(note) * k as f32)).fold(-200f32, f32::max);
    // Without a key it is silent, afterwards too, except with Latch.
    let keys = [on(50, 0.5), off(50, 1.0)];
    let mut r = rig().with(NOTES, 0.0);
    // Before the very first key it sings by heart.
    assert!((hear(&r.play(&[], 1.0, Some(&song)).l, RATE, 0.7, 45.0) - 45.0).abs() < 0.02);
    r.play(&[on(50, 0.0), off(50, 0.1)], 1.0, Some(&song));
    let s = r.play(&keys, 3.0, Some(&song));
    println!("before {:.5}, held {:.5}, after {:.5}", s.cut(0.1, 0.45).rms(), s.cut(0.6, 0.95).rms(), s.cut(2.5, 3.0).rms());
    assert!(s.cut(0.1, 0.45).rms() < 1e-4 && s.cut(0.6, 0.95).rms() > 0.02 && s.cut(2.5, 3.0).rms() < 1e-3);
    let s = rig().with(NOTES, 0.0).with(LATCH, 1.0).play(&keys, 3.0, Some(&song));
    assert!((hear(&s.l, RATE, 2.7, 50.0) - 50.0).abs() < 0.02);
    // One key plays the learned chord.
    let mut r = rig().with(NOTES, 0.0).with(ONE_KEY, 1.0).with(BANDS, 8.0);
    r.shared.set_array(KINDS, vec![LEARNED as f32; 8]);
    r.shared.set_array(OWN, vec![2.0, 0.0, 6.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]);
    let s = r.play(&[on(50, 0.1)], 3.0, Some(&song)).cut(1.0, 2.8);
    println!("learned: {:.1} and {:.1} dB, beside them {:.1} dB", loud(&s, 50.0), loud(&s, 56.0), loud(&s, 53.0));
    assert!(loud(&s, 50.0) > -45.0 && loud(&s, 56.0) > -45.0 && loud(&s, 53.0) < -60.0);
}

#[test]
fn a_frozen_mouth_stays_open() {
    let song = sing(RATE, 4.0, |t| if t < 1.0 { Now { note: 57.0, vowel: 0.4, level: 1.0, ..Now::default() } } else { Now::default() });
    for mode in [0.0, 1.0, 2.0] {
        let mut r = rig().with(MODE, mode);
        let part = |a: f32, b: f32| Sound {
            l: song.l[(a * RATE) as usize..(b * RATE) as usize].to_vec(),
            r: song.r[(a * RATE) as usize..(b * RATE) as usize].to_vec(),
            rate: RATE,
        };
        let first = r.play(&[], 0.9, Some(&part(0.0, 0.9)));
        let mut r = r.with(FREEZE, 1.0);
        let s = r.play(&[], 3.0, Some(&part(0.9, 3.9)));
        let (a, b) = (first.cut(0.6, 0.88).rms(), s.cut(2.4, 2.9).rms());
        println!("kind {mode}: sung {a:.4}, three seconds later {b:.4}");
        assert!((b / a).log2().abs() < 0.6);
    }
}

#[test]
fn the_throat_moves_without_the_note() {
    let song = |size: f32| sing(RATE, 1.6, move |_| Now { note: 45.0, vowel: 0.4, level: 1.0, throat: size, ..Now::default() });
    for mode in [0.0, 1.0] {
        let made = |shift: f32, size: f32| {
            rig().with(MODE, mode).with(BANDS, 7.0).with(TUBES, 48.0).with(SHIFT, shift).with(HISS, 0.0).play(&[], 1.6, Some(&song(size)))
        };
        let base = made(0.0, 1.0);
        for shift in [-4.0f32, 4.0] {
            let (moved, real) = (made(shift, 1.0), made(0.0, 2f32.powf(shift / 12.0)));
            let o = |s: &Sound| outline(&s.l[28_000..70_000], RATE);
            let (near, far) = (apart(&o(&moved), &o(&real)), apart(&o(&moved), &o(&base)));
            println!(
                "kind {mode}, {shift}: {near:.2} dB from a robot that listens to a singer of that size, {far:.2} dB from no change; note {:.3}",
                hear(&moved.l, RATE, 1.2, 45.0)
            );
            assert!((hear(&moved.l, RATE, 1.2, 45.0) - 45.0).abs() < 0.02 && near < 0.6 * far);
        }
    }
}

#[test]
fn it_answers_at_once() {
    // Silence, then a loud vowel: how long until the robot has half of its loudness?
    let song = sing(RATE, 1.0, |t| if t > 0.5 { Now { note: 57.0, vowel: 0.4, level: 1.0, ..Now::default() } } else { Now::default() });
    for mode in [0.0, 1.0, 2.0] {
        let mut r = rig().with(MODE, mode);
        assert_eq!(r.run.latency(), 0);
        let s = r.play(&[], 1.0, Some(&song));
        let half = |x: &[f32]| {
            let e: Vec<f32> = x.chunks(48).map(|c| c.iter().map(|v| v * v).sum::<f32>()).collect();
            let smooth: Vec<f32> = e.windows(10).map(|w| w.iter().sum::<f32>()).collect();
            let top = smooth[600..900].iter().sum::<f32>() / 300.0;
            smooth.iter().position(|v| *v > top * 0.5).unwrap_or(0) as i32
        };
        let d = half(&s.l) - half(&song.l);
        println!("kind {mode}: {d} ms after the voice");
        assert!((-3..30).contains(&d));
    }
}
