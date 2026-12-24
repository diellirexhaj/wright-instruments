use super::answer;
use crate::kit::bs1770::{Meter, TruePeak};
use crate::limit::{P, SPEC, STYLES, cell};
use wright_core::harness::{Rig, Sound, check, music, noise, sine};
use wright_dsp::db;

#[test]
fn passes_the_common_check() {
    check(&SPEC);
}

/// Highest level between the samples in dB, as the standard measures it.
fn true_peak(s: &Sound) -> f32 {
    let mut t = [TruePeak::default(); 2];
    20.0 * s.l.iter().zip(&s.r).fold(0f32, |m, (l, r)| m.max(t[0].push(*l)).max(t[1].push(*r))).log10()
}

fn loudness(s: &Sound) -> f32 {
    let mut m = Meter::new(s.rate);
    for (l, r) in s.l.iter().zip(&s.r) {
        m.push(*l as f64, *r as f64);
    }
    m.integrated()
}

/// Sounds that are hard to hold: music, noise, and a tone whose peaks lie between the samples.
fn hard(rate: f32) -> Vec<(&'static str, Sound)> {
    let mut quarter = sine(rate, rate / 4.0, 0.0, 2.0);
    for (k, (l, r)) in quarter.l.iter_mut().zip(&mut quarter.r).enumerate() {
        let x = (std::f32::consts::FRAC_PI_2 * k as f32 + std::f32::consts::FRAC_PI_4).sin() * if k / 4800 % 2 == 0 { 0.9 } else { 0.1 };
        (*l, *r) = (x, -x);
    }
    let mut clicks = noise(rate, 0.02, 2.0);
    for k in (3000..clicks.l.len()).step_by(5077) {
        clicks.l[k] = 0.95;
        clicks.r[k] = -0.9;
        clicks.r[k + 1] = 0.9;
    }
    vec![("music", music(rate, 2.0)), ("noise", noise(rate, 0.9, 2.0)), ("quarter", quarter), ("clicks", clicks)]
}

#[test]
fn the_ceiling_holds_between_the_samples() {
    let mut worst = -99f32;
    for rate in [44_100.0, 48_000.0, 96_000.0] {
        for (name, s) in hard(rate) {
            for style in 0..8 {
                for (gain, look) in [(6.0, 0.0015), (18.0, 0.0001), (18.0, 0.005)] {
                    let out = Rig::new(&SPEC, rate)
                        .with(P::STYLE, style as f32)
                        .with(P::GAIN, gain)
                        .with(P::LOOK, look)
                        .with(P::CEILING, -1.0)
                        .play(&[], 2.0, Some(&s));
                    let t = true_peak(&out) + 1.0;
                    worst = worst.max(t);
                    assert!(t < 0.1, "{name} at {rate} Hz, {}, gain {gain}, {look} s: {t:.3} dB above the ceiling", STYLES[style]);
                }
            }
        }
    }
    println!("at most {worst:.3} dB above the ceiling");
}

#[test]
fn below_the_ceiling_nothing_changes() {
    let rate = 48_000.0;
    let m = music(rate, 1.0);
    let mut r = Rig::new(&SPEC, rate).with(P::CEILING, 0.0).with(P::OVER, 0.0);
    let late = r.run.latency();
    let out = r.play(&[], 1.0, Some(&m));
    let late = late.max(r.run.latency());
    assert!(true_peak(&m) < 0.0);
    for k in late..m.l.len() {
        assert!((out.l[k] - m.l[k - late]).abs() < 1e-6, "{k}");
    }
}

#[test]
fn the_delay_is_as_reported() {
    for rate in [44_100.0, 48_000.0, 96_000.0] {
        for (over, clipper) in (0..12).map(|k| (k / 2, k % 2)) {
            let mut r = Rig::new(&SPEC, rate)
                .with(P::OVER, over as f32)
                .with(P::CLIP, clipper as f32)
                .with(P::CLIP_AT, 12.0)
                .with(P::CLIP_SOFT, 0.0);
            let [l, _] = answer(&mut r, 0.5, 0.5);
            let peak = (0..l.len()).max_by(|a, b| l[*a].abs().total_cmp(&l[*b].abs())).unwrap_or(0);
            assert_eq!(peak, r.run.latency(), "{rate} Hz, {over}");
        }
    }
}

#[test]
fn louder_by_the_gain_and_styles_differ() {
    let rate = 48_000.0;
    let m = music(rate, 4.0);
    let all: Vec<Sound> =
        (0..8).map(|s| Rig::new(&SPEC, rate).with(P::STYLE, s as f32).with(P::GAIN, 12.0).play(&[], 4.0, Some(&m))).collect();
    for (k, s) in all.iter().enumerate() {
        println!("{:<6} {:.1} LUFS from {:.1}, crest {:.1} dB", STYLES[k], loudness(s), loudness(&m), 20.0 * (s.peak() / s.rms()).log10());
        // The calm styles hardly touch single peaks but turn down as a whole, so a fixed number
        // would ask of them what they are not for. Every style has to win at least 1.5 dB over
        // simply turning the sound up until its highest peak meets the ceiling.
        assert!(loudness(s) > loudness(&m) - 1.0 - true_peak(&m) + 1.5, "{}", STYLES[k]);
        for (j, t) in all.iter().enumerate().take(k) {
            let d = (s.l.iter().zip(&t.l).map(|(x, y)| (x - y).powi(2)).sum::<f32>() / s.l.len() as f32).sqrt();
            assert!(d > 0.0008, "{} and {} are the same", STYLES[k], STYLES[j]);
        }
    }
    // The dense one is louder than the calm ones.
    assert!(loudness(&all[5]) > loudness(&all[6]) + 0.5);
}

#[test]
fn a_steady_tone_is_turned_down_without_dirt() {
    let rate = 48_000.0;
    let s = sine(rate, 100.0, 0.5, 4.0);
    let out = Rig::new(&SPEC, rate).with(P::GAIN, 12.0).with(P::LOOK, 0.005).with(P::STYLE, 6.0).play(&[], 4.0, Some(&s)).cut(2.0, 4.0);
    let dirt: f32 = (2..8).map(|h| 10f32.powf(out.tone(100.0 * h as f32) / 10.0)).sum::<f32>();
    let share = 10.0 * dirt.log10() - out.tone(100.0);
    println!("100 Hz at 7 dB reduction: overtones {share:.0} dB");
    assert!(share < -50.0, "{share}");
    assert!((out.tone(100.0) + 1.0).abs() < 0.2, "{}", out.tone(100.0));
}

#[test]
fn listening_modes() {
    let rate = 48_000.0;
    let m = music(rate, 2.0);
    let play = |p: Option<P>| {
        let r = Rig::new(&SPEC, rate).with(P::GAIN, 12.0);
        let mut r = if let Some(p) = p { r.with(p, 1.0) } else { r };
        r.play(&[], 2.0, Some(&m))
    };
    let (out, unity, delta) = (play(None), play(Some(P::UNITY)), play(Some(P::DELTA)));
    let late = {
        let r = Rig::new(&SPEC, rate);
        r.run.latency()
    };
    for k in (5000..m.l.len()).step_by(113) {
        assert!((unity.l[k] * db(12.0) - out.l[k]).abs() < 1e-4);
        // What is left and what was taken are the whole.
        assert!(
            (out.l[k] + delta.l[k] - m.l[k - late] * db(12.0)).abs() < 2e-3,
            "{k}: {} {} {}",
            out.l[k],
            delta.l[k],
            m.l[k - late] * db(12.0)
        );
    }
}

#[test]
fn few_bits_with_hidden_noise() {
    let rate = 44_100.0;
    // A tone below the last bit of 8 bits is still there, because of the noise.
    let quiet = sine(rate, 1000.0, db(-54.0), 4.0);
    let mut noises = Vec::new();
    for shape in 0..4 {
        let out = Rig::new(&SPEC, rate).with(P::BITS, 6.0).with(P::SHAPE, shape as f32).play(&[], 4.0, Some(&quiet)).cut(0.5, 4.0);
        assert!(out.l.iter().all(|x| (x * 128.0 - (x * 128.0).round()).abs() < 1e-5), "not eight bits");
        let tone = out.tone(1000.0);
        assert!((tone + 54.0).abs() < 1.0, "{tone}");
        // Noise between 2 and 5 kHz, where the ear is best.
        let x = wright_dsp::spectrum::amplitude_spectrum(&out.mono()[..65_536]);
        let power: f64 = (2972..7430).map(|k| x[k] * x[k]).sum();
        noises.push(10.0 * power.log10());
    }
    println!("noise from 2 to 5 kHz: {noises:.1?} dB");
    assert!(noises[1] < noises[0] - 4.0 && noises[2] < noises[0] - 12.0 && noises[3] < noises[0] - 14.0, "{noises:?}");
}

#[test]
fn the_clipper_bends_at_the_right_place() {
    use crate::limit::clip;
    for soft in [0.0, 0.5, 1.0] {
        let (mut last, mut slope) = (0.0, 1.0f32);
        for k in 1..400 {
            let y = clip(k as f32 * 0.01, 1.0, soft);
            assert!(y >= last - 1e-6 && y <= 1.0);
            let s = (y - last) / 0.01;
            assert!(s <= slope + 1e-3);
            (last, slope) = (y, s);
        }
        assert!((clip(0.2, 1.0, soft) - 0.2).abs() < 1e-6 && (clip(3.0, 1.0, soft) - 1.0).abs() < 1e-6);
    }
}

#[test]
fn the_window_tells_the_loudness() {
    let rate = 48_000.0;
    let mut r = Rig::new(&SPEC, rate).with(P::CEILING, 0.0);
    r.play(&[], 5.0, Some(&sine(rate, 1000.0, db(-23.0), 5.0)));
    let got = r.shared.probe[cell::WHOLE].get();
    assert!((got + 23.0).abs() < 0.1, "{got}");
    assert!((r.shared.probe[cell::TOP].get() + 23.0).abs() < 0.1);
}
