use crate::pitch::*;
use crate::testing::*;
use wright_core::harness::check;

const RATE: f32 = 48_000.0;

#[test]
fn voicewright_passes_the_common_checks() {
    check(&crate::voicewright::SPEC);
}

#[test]
fn harmonywright_passes_the_common_checks() {
    check(&crate::harmonywright::SPEC);
}

#[test]
fn vocodewright_passes_the_common_checks() {
    check(&crate::vocodewright::SPEC);
}

#[test]
fn bendwright_passes_the_common_checks() {
    check(&crate::bendwright::SPEC);
}

/// How well the ear follows the test voice, over the range from bass to soprano.
#[test]
fn the_ear_follows_a_voice() {
    let mut faults = Vec::new();
    for low in [-19.0f32, -12.0, 0.0, 12.0, 19.0] {
        for quick in [false, true] {
            let s = take(RATE, low);
            let mut ear = Ear::new(RATE, 55.0, 1400.0);
            ear.quick = quick;
            let mut line = String::new();
            let (mut good, mut wild, mut missed, mut ghosts, mut sum) = (0, 0, 0, 0, 0f32);
            for (i, x) in s.l.iter().enumerate() {
                if !ear.push(*x) || i < 9600 {
                    continue;
                }
                let f = ear.older(1);
                let at = (f.at - (ear.calm.now - i as i64)) as f32 / RATE;
                let real = song(at, false, low);
                let around = [-0.03f32, 0.03].map(|d| song(at + d, false, low) > 0.0);
                match (real > 0.0, f.period > 0.0) {
                    (true, true) => {
                        let e = (ear.note(f.period) - real).abs() * 100.0;
                        // Another note, and not only a slide that is heard a little late.
                        if e > 250.0 {
                            wild += 1;
                            line += &format!(" {at:.3}:{:.1}/{real:.1}", ear.note(f.period))
                        } else {
                            good += 1;
                            sum += e
                        }
                    }
                    (true, false) if around == [true; 2] => missed += 1,
                    (false, true) if around == [false; 2] => ghosts += 1,
                    _ => {}
                }
            }
            println!(
                "low {low:>5} quick {quick:<5}: average {:.2} cents, wild {wild}, missed {missed}, ghosts {ghosts}, good {good}",
                sum / good as f32
            );
            println!("   wild:{}", line.chars().take(200).collect::<String>());
            if sum / (good as f32) > if quick { 16.0 } else { 11.0 } || wild > 15 || missed > 15 {
                faults.push(format!("{low} quick {quick}"));
            }
        }
    }
    assert!(faults.is_empty(), "{faults:?}");
}

fn shift(x: &[f32], semis: f32, throat: f32, loose: f32) -> Vec<f32> {
    let behind = 1392;
    let mut ear = Ear::new(RATE, 55.0, 1400.0);
    let (mut tape, sinc, mut cycles, mut singer) = (Tape::new(12_000), Sinc::default(), Cycles::new(RATE), Singer::new(RATE));
    let mut out = vec![0f32; x.len()];
    for (x, o) in x.chunks(32).zip(out.chunks_mut(32)) {
        for v in x {
            tape.push(*v);
            ear.push(*v);
        }
        let first = tape.now - behind - x.len() as i64 + 1;
        let p = ear.when(first + 240).period;
        cycles.follow(&ear, first + 400 + (p * 1.6) as i64);
        singer.run([&tape], &sinc, &cycles, first, &Sung { period: p / ratio(semis), throat, loose, ..Sung::default() }, (1.0, 1.0), [o]);
    }
    out.drain(..behind as usize);
    out
}

/// Shifts a steady voice and compares it with the same singer singing that note.
#[test]
fn a_shifted_voice_is_clean_and_keeps_its_throat() {
    for note in [45.0f32, 57.0, 69.0] {
        let steady = |n: f32| sing(RATE, 2.0, move |_| Now { note: n, vowel: 0.3, level: 1.0, ..Now::default() }).l;
        let x = steady(note);
        println!("note {note}: the voice itself {:.1} dB", dirt(&x[24_000..], RATE, wright_dsp::hz(note)));
        for semis in [-12.0f32, -5.0, -1.0, -0.3, 0.0, 0.3, 1.0, 4.0, 7.0, 12.0] {
            let (y, z) = (shift(&x, semis, 1.0, 0.0), shift(&x, semis, 1.0, 1.0));
            let real = outline(&steady(note + semis)[24_000..80_000], RATE);
            let f = wright_dsp::hz(note + semis);
            let heard = (hear(&y, RATE, 1.0, note + semis) - note - semis) * 100.0;
            let stray = dirt(&y[24_000..], RATE, f);
            let (kept, moved) = (apart(&outline(&y[24_000..80_000], RATE), &real), apart(&outline(&z[24_000..80_000], RATE), &real));
            println!(
                "  {semis:>5}: dirt {stray:>6.1} dB (throat along {:>6.1}), {heard:>6.2} cents, throat {kept:.2} dB off (moved along {moved:.2})",
                dirt(&z[24_000..], RATE, f)
            );
            assert!(heard.abs() < 0.5 && stray < -45.0);
            assert!(semis.abs() < 4.0 || kept < moved * 0.75);
        }
    }
    let mut faults = Vec::new();
    for hz in [110.0f32, 440.0, 880.0] {
        let x = wright_core::harness::sine(RATE, hz, 0.5, 2.0).l;
        for semis in [-7.0f32, -0.4, 0.4, 4.0, 12.0] {
            let y = shift(&x, semis, 1.0, 0.0);
            let f = hz * ratio(semis);
            // Everything that is not the new sine.
            let part: Vec<f64> = y[24_000..24_000 + 32_768].iter().map(|v| *v as f64).collect();
            let s = wright_dsp::spectrum::amplitude_spectrum(&part);
            let bin = f * 32_768.0 / RATE;
            let rest: f64 = s.iter().enumerate().filter(|(k, _)| (*k as f32 - bin).abs() > 5.0).map(|(_, a)| a * a / 1.5).sum();
            let level = wright_dsp::spectrum::tone_level(&part, f as f64, RATE as f64);
            println!("  sine {hz} {semis:>5}: tone {level:.2} dB, all the rest {:.1} dB below", level - 10.0 * rest.log10());
            if (level + 6.02).abs() > 0.8 || level - 10.0 * rest.log10() < 45.0 {
                faults.push(format!("{hz} by {semis}"));
            }
        }
    }
    assert!(faults.is_empty(), "{faults:?}");
}

/// Ear, singer and tuner by themselves, with simple tones first and the song last.
#[test]
fn each_part_by_itself() {
    use std::f32::consts::TAU;
    let sung: [(&str, fn(f32) -> f32); 5] = [
        ("steady", |_| 57.3),
        ("glide", |t| 55.0 + 2.0 * t),
        ("vibrato", |t| 57.0 + 0.5 * (TAU * 5.5 * t).sin()),
        ("steps", |t| {
            if t < 1.0 {
                57.0
            } else if t < 2.0 {
                60.0
            } else {
                58.0
            }
        }),
        ("song", |t| song(t, false, 0.0)),
    ];
    for (name, pitch) in sung {
        let x = sing(RATE, 3.4, |t| Now { note: pitch(t), vowel: 0.4, level: 1.0, breath: 0.3, ..Now::default() }).l;
        // The ear against the truth.
        let mut ear = Ear::new(RATE, 55.0, 1400.0);
        let (mut sum, mut worst, mut count, mut where_) = (0f32, 0f32, 0, 0.0);
        for (i, v) in x.iter().enumerate() {
            if ear.push(*v) && i > 9600 {
                let f = ear.older(1);
                let at = (f.at - (ear.calm.now - i as i64)) as f32 / RATE;
                if f.period > 0.0 && pitch(at) > 0.0 {
                    let e = (ear.note(f.period) - pitch(at)).abs() * 100.0;
                    sum += e;
                    count += 1;
                    if e > worst {
                        (worst, where_) = (e, at);
                    }
                }
            }
        }
        println!("{name:<8} ear: {:.2} cents, worst {worst:.1} at {where_:.3} s", sum / count.max(1) as f32);
        // The measuring itself, on what goes in.
        let off =
            (10..34).map(|k| k as f32 * 0.1 + 0.05).map(|t| (hear(&x, RATE, t, pitch(t)) - pitch(t)).abs() * 100.0).filter(|e| !e.is_nan());
        println!("         measuring: worst {:.1} cents", off.fold(0f32, f32::max));
        // The singer, told to sing one note whatever comes in.
        for (kind, moving) in [("one note", false), ("two up", true)] {
            let behind = 1392;
            let mut ear = Ear::new(RATE, 55.0, 1400.0);
            let (mut tape, sinc, mut cycles, mut singer) = (Tape::new(12_000), Sinc::default(), Cycles::new(RATE), Singer::new(RATE));
            let mut out = vec![0f32; x.len()];
            for (x, o) in x.chunks(32).zip(out.chunks_mut(32)) {
                for v in x {
                    tape.push(*v);
                    ear.push(*v);
                }
                let first = tape.now - behind - x.len() as i64 + 1;
                let p = ear.when(first + 240).period;
                cycles.follow(&ear, first + x.len() as i64 + (p.max(240.0) * 1.7) as i64);
                let period = if p <= 0.0 {
                    0.0
                } else if moving {
                    p / ratio(2.0)
                } else {
                    RATE / wright_dsp::hz(59.0)
                };
                singer.run([&tape], &sinc, &cycles, first, &Sung { period, ..Sung::default() }, (1.0, 1.0), [o]);
            }
            let (mut sum, mut worst, mut count, mut lost, mut where_) = (0f32, 0f32, 0, 0, 0.0);
            for k in 20..310 {
                let t = k as f32 * 0.01;
                // Away from the ends of notes.
                if [-0.03f32, 0.0, 0.03].iter().any(|d| pitch(t + d) <= 0.0) {
                    continue;
                }
                let want = if moving { pitch(t) + 2.0 } else { 59.0 };
                let h = hear(&out, RATE, t + behind as f32 / RATE, want);
                if h.is_nan() {
                    lost += 1;
                    continue;
                }
                let e = (h - want).abs() * 100.0;
                sum += e;
                count += 1;
                if e > worst {
                    (worst, where_) = (e, t);
                }
            }
            println!(
                "         singer, {kind}: {:.2} cents, worst {worst:.1} at {where_:.2} s, not heard {lost}",
                sum / count.max(1) as f32
            );
            assert!(sum / (count.max(1) as f32) < if moving { 5.0 } else { 1.0 }, "{name}, {kind}");
        }
        // The tuner with the true pitch.
        use crate::voicewright::tune::{Goals, Set, Tuner};
        let mut goals = Goals::default();
        goals.from_scale(1, 0, &[0; 12]);
        let set = Set {
            amount: 1.0,
            speed: 0.0,
            glide: 0.0,
            human: 0.0,
            flex: 0.0,
            slack: 0.0,
            own: 1.0,
            steady: true,
            hard: false,
            transpose: 0.0,
            in_key: false,
            shape: 0,
            rate: 5.0,
            depth: 0.0,
            delay: 0.0,
            rise: 0.0,
            wander: 0.0,
        };
        let mut tuner = Tuner::default();
        let mut line = String::new();
        let mut last = 0;
        for k in 0..5100 {
            let t = k as f32 * 32.0 / RATE;
            let p = pitch(t);
            let m = tuner.step((p > 0.0).then_some(p), &goals, None, 0.0, &set, 32.0 / RATE);
            let now = if p > 0.0 { ((p + m.shift) * 10.0).round() as i32 } else { 0 };
            if now != last {
                line += &format!(" {:.0}ms:{}", t * 1000.0, now as f32 / 10.0);
                last = now;
            }
        }
        println!("         tuner:{}", line.chars().take(260).collect::<String>());
    }
}

/// The marks must sit at the same point of every swing, whatever the pitch does.
#[test]
fn marks_stay_at_their_place() {
    use std::f32::consts::TAU;
    let sung: [(&str, fn(f32) -> f32); 3] =
        [("steady", |_| 57.3), ("glide", |t| 55.0 + 2.0 * t), ("vibrato", |t| 57.0 + 0.5 * (TAU * 5.5 * t).sin())];
    for (name, pitch) in sung {
        let x = sing(RATE, 3.0, |t| Now { note: pitch(t), vowel: 0.4, level: 1.0, breath: 0.3, ..Now::default() }).l;
        let mut phase = vec![0f64; x.len() + 1];
        for i in 0..x.len() {
            phase[i + 1] = phase[i] + (wright_dsp::hz(pitch(i as f32 / RATE)) / RATE) as f64;
        }
        let mut ear = Ear::new(RATE, 55.0, 1400.0);
        let mut cycles = Cycles::new(RATE);
        let base = ear.calm.now;
        let (mut last, mut count, mut low, mut high) = (0f64, 0, 1f64, 0f64);
        for (i, v) in x.iter().enumerate() {
            ear.push(*v);
            if i % 32 != 0 {
                continue;
            }
            cycles.follow(&ear, ear.calm.now - 600);
            let m = cycles.last();
            if m.at != last && m.period > 0.0 {
                let at = (m.at - base as f64 - 1.0).max(0.0);
                count += 1;
                if count > 20 {
                    let p = phase[at as usize].fract();
                    (low, high) = (low.min(p), high.max(p));
                }
                last = m.at;
            }
        }
        println!("{name}: marks between {low:.3} and {high:.3} of a swing");
        // Formants do not move with the pitch, so a glide of half an octave shifts them a little.
        assert!(high - low < 0.12);
    }
}
