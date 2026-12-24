use super::*;
use crate::punch::{self, P, of_band};
use wright_core::Event;
use wright_dsp::db;

const WHOLE: [f32; 3] = [24.0, 8.0, 0.0];

fn empty(seconds: f32) -> Sound {
    let n = (seconds * RATE) as usize;
    Sound { l: vec![0.0; n], r: vec![0.0; n], rate: RATE }
}

/// A tone that starts at once and dies away, again and again.
fn hits(freq: f32, level: f32, fall: f32, every: f32, seconds: f32) -> Sound {
    let mut s = empty(seconds);
    for i in 0..s.l.len() {
        let t = i as f32 / RATE % every;
        let x = level * (-t / fall).exp() * (std::f32::consts::TAU * freq * t).sin();
        s.l[i] = x;
        s.r[i] = x;
    }
    s
}

/// How many dB louder a part has become.
fn more(x: &Sound, y: &Sound, late: usize, from: f32, to: f32) -> f32 {
    let d = late as f32 / RATE;
    to_db(y.cut(from + d, to + d).rms()) - to_db(x.cut(from, to).rms())
}

fn plain(way: usize) -> Rig {
    rig(&punch::SPEC, way).with(P::ATTACK, 0.0)
}

#[test]
fn passes_the_common_checks() {
    check(&punch::SPEC);
}

#[test]
fn set_to_nothing_it_only_delays() {
    let x = music(RATE, 1.5);
    for way in 0..3 {
        let mut r = plain(way);
        let late = r.run.latency();
        let ms = late as f32 / 48.0;
        println!("way {way}: {late} samples, {ms:.1} ms");
        assert!((ms - WHOLE[way]).abs() < 0.5);
        let y = r.play(&[], 1.5, Some(&x));
        let d = differs(&y, &x, late);
        assert!(d < -90.0, "way {way}: {d:.1} dB");
    }
}

#[test]
fn difference_and_result_add_up_to_the_input() {
    let x = music(RATE, 1.5);
    for way in 0..3 {
        let make = |listen: f32| {
            let mut r = rig(&punch::SPEC, way)
                .with(P::ATTACK, 9.0)
                .with(P::SUSTAIN, -9.0)
                .with(P::CLICK, -9.0)
                .with(P::GATE, 1.0)
                .with(P::CLIP, 1.0)
                .with(P::DRIVE, 6.0)
                .with(P::PLACE, 1.0)
                .with(P::LISTEN, listen);
            let late = r.run.latency();
            (r.play(&[], 1.5, Some(&x)), late)
        };
        let ((y, late), (gone, _)) = (make(0.0), make(1.0));
        assert!(gone.rms() > 0.003);
        let d = differs(&add(&y, &gone), &x, late);
        assert!(d < -90.0, "way {way}: {d:.1} dB are missing");
    }
}

#[test]
fn attack_and_sustain_move_their_part_however_loud_it_is() {
    for way in 0..3 {
        let run = |level: f32, attack: f32, sustain: f32| {
            let x = hits(1000.0, level, 0.12, 0.6, 1.8);
            let mut r = plain(way).with(P::ATTACK, attack).with(P::SUSTAIN, sustain).with(P::BANDS_USED, 0.0).with(P::LENGTH, 0.012);
            let late = r.run.latency();
            let y = r.play(&[], 1.8, Some(&x));
            (more(&x, &y, late, 1.2, 1.206), more(&x, &y, late, 1.35, 1.5))
        };
        let (start, tail) = run(0.3, 12.0, 0.0);
        let (quiet, _) = run(0.03, 12.0, 0.0);
        let (kept, long) = run(0.3, 0.0, 12.0);
        let (less, _) = run(0.3, -12.0, 0.0);
        println!(
            "way {way}: attack +12: start {start:.1} dB (20 dB quieter: {quiet:.1}), tail {tail:.2} dB; attack -12: {less:.1} dB; sustain +12: start {kept:.2} dB, tail {long:.1} dB"
        );
        assert!(start > 8.0 && tail.abs() < 0.3 && less < -7.0, "way {way}");
        assert!((start - quiet).abs() < 0.3, "way {way}: a quiet hit is shaped differently");
        // Without delay the lift of the last tail has to fade while the hit already sounds.
        assert!(kept < if way == 2 { 3.0 } else { 1.0 } && kept > -0.1 && long > 8.0, "way {way}");
    }
}

#[test]
fn a_steady_tone_does_not_pump() {
    for freq in [45.0, 100.0, 1000.0, 7000.0] {
        let x = sine(RATE, freq, 0.3, 3.0);
        let mut r = plain(0).with(P::ATTACK, 15.0).with(P::SUSTAIN, 15.0);
        let y = r.play(&[], 3.0, Some(&x)).cut(1.0, 3.0);
        let level = y.tone(freq) - x.cut(1.0, 3.0).tone(freq);
        let third = y.tone(3.0 * freq) - y.tone(freq);
        println!("{freq} Hz: {level:.3} dB, third harmonic {third:.0} dB");
        assert!(level.abs() < 0.1 && third < -60.0, "{freq} Hz: {level:.2} dB, {third:.0} dB");
    }
}

#[test]
fn bands_are_shaped_apart() {
    // Only the highs get more attack.
    let x = add(&hits(70.0, 0.3, 0.2, 0.6, 1.8), &hits(8000.0, 0.1, 0.05, 0.6, 1.8));
    let mut r = plain(0).with(of_band(2)[0], 12.0);
    let late = r.run.latency();
    let y = r.play(&[], 1.8, Some(&x));
    let part = |s: &Sound, late: usize, f: f32, to: f32| s.cut(1.2 + late as f32 / RATE, to + late as f32 / RATE).tone(f);
    let low = part(&y, late, 70.0, 1.3) - part(&x, 0, 70.0, 1.3);
    let high = part(&y, late, 8000.0, 1.206) - part(&x, 0, 8000.0, 1.206);
    println!("only the third band +12 dB: 70 Hz {low:.2} dB, 8 kHz {high:.1} dB");
    assert!(low.abs() < 0.2 && high > 7.0);
}

#[test]
fn the_gate_closes_on_bleed_and_leaves_hits_alone() {
    let x = add(&hits(200.0, 0.5, 0.05, 0.6, 1.8), &sine(RATE, 3000.0, db(-40.0), 1.8));
    for way in 0..3 {
        let mut r = plain(way).with(P::GATE, 1.0).with(P::GATE_RANGE, 30.0).with(P::GATE_RELEASE, 0.04).with(P::GATE_HOLD, 0.02);
        let late = r.run.latency();
        let y = r.play(&[], 1.8, Some(&x));
        let (hit, bleed) = (more(&x, &y, late, 1.2, 1.25), more(&x, &y, late, 1.65, 1.79));
        println!("way {way}: hit {hit:.2} dB, bleed {bleed:.1} dB");
        assert!(hit.abs() < if way == 2 { 0.5 } else { 0.1 } && (bleed + 30.0).abs() < 1.0);
    }
}

#[test]
fn every_hit_is_found_once_and_sent_in_time() {
    // Eight hits, some of them quiet, over a hum.
    let every = 0.17;
    let mut x = hits(180.0, 0.6, 0.03, every, 8.0 * every);
    for (i, (l, r)) in x.l.iter_mut().zip(&mut x.r).enumerate() {
        let k = (i as f32 / RATE / every) as usize;
        let g = [1.0, 0.25, 0.6, 0.2, 1.0, 0.3, 0.5, 0.25][k.min(7)];
        *l = *l * g + 0.002 * (i as f32 * 0.02).sin();
        *r = *l;
    }
    x.l.resize(x.l.len() + 4800, 0.0);
    x.r.resize(x.l.len(), 0.0);
    for way in 0..3 {
        let mut r = plain(way).with(P::NOTES, 1.0).with(P::TRIG_LEVEL, -30.0).with(P::NOTE, 38.0);
        let late = r.run.latency();
        let mut s = x.cut(0.0, 9.0);
        let mut notes: Vec<(usize, f32)> = Vec::new();
        let mut off = 0;
        for start in (0..s.l.len() - 256).step_by(256) {
            r.run.process(&mut s.l[start..start + 256], &mut s.r[start..start + 256], None, &mut Vec::new());
            for (at, e) in &r.run.ctx.out {
                match e {
                    Event::On { key, vel, .. } => {
                        assert_eq!(*key, 38);
                        notes.push((start + *at as usize, *vel));
                    }
                    Event::Off { .. } => off += 1,
                    _ => {}
                }
            }
        }
        let far: Vec<f32> = notes.iter().enumerate().map(|(k, n)| (n.0 as f32 - late as f32) / 48.0 - 1000.0 * every * k as f32).collect();
        println!("way {way}: {} hits, off by {far:.2?} ms, strength {:.2?}", notes.len(), notes.iter().map(|n| n.1).collect::<Vec<_>>());
        assert_eq!((notes.len(), off), (8, 8), "way {way}");
        assert!(far.iter().all(|x| x.abs() < 1.6), "way {way}: {far:?}");
        assert!(notes[0].1 > notes[1].1 && notes[2].1 > notes[3].1);
    }
}

#[test]
fn own_drums_sound_and_replace() {
    let x = hits(180.0, 0.6, 0.03, 0.4, 1.6);
    for hit in 1..punch::HITS.len() {
        let mut r = plain(0).with(P::HIT, hit as f32).with(P::KEEP, 0.0).with(P::HIT_LEVEL, 0.0);
        let y = r.play(&[], 1.6, Some(&x));
        println!(
            "{}: peak {:.1} dB, level {:.1} dB, brightness {:.0} Hz",
            punch::HITS[hit],
            to_db(y.peak()),
            to_db(y.rms()),
            y.brightness()
        );
        assert!(y.is_finite() && (0.2..1.8).contains(&y.peak()), "{}: {}", punch::HITS[hit], y.peak());
    }
}

#[test]
fn the_clipper_keeps_its_ceiling_and_does_not_fold_back() {
    let freq = 5000.0 * 48_000.0 / 48_128.0;
    for (soft, freq) in [(0.0, freq), (0.6, freq), (0.0, 997.0)] {
        let mut r = plain(0).with(P::CLIP, 1.0).with(P::DRIVE, 12.0).with(P::CEILING, -6.0).with(P::SOFT, soft);
        let y = r.play(&[], 2.0, Some(&sine(RATE, freq, 0.5, 2.0)));
        assert!(y.peak() <= db(-6.0) + 1e-4, "{}", y.peak());
        // Everything that is not a harmonic has been folded back. The filter of the oversampler
        // falls from 22 to 26 kHz, so that only what is below counts.
        let mono = y.cut(0.5, 1.9).mono();
        let n = 1 << 16;
        let s = wright_dsp::spectrum::amplitude_spectrum(&mono[..n]);
        let step = freq as f64 * n as f64 / RATE as f64;
        let (mut worst, mut at) = (0f64, 0);
        for (k, a) in s.iter().enumerate().take((22_000.0 * n as f32 / RATE) as usize).skip(20) {
            let near = (k as f64 / step).round().max(1.0) * step;
            // The window of the measurement needs 24 steps to fall by 90 dB.
            if (k as f64 - near).abs() > 24.0 {
                if *a > worst {
                    (worst, at) = (*a, k);
                }
            }
        }
        let main = s[step as usize - 2..step as usize + 3].iter().fold(0f64, |m, x| m.max(*x));
        let folded = 20.0 * (worst / main).log10();
        println!("clipper at {freq:.0} Hz, soft {soft}: folded back {folded:.0} dB at {:.0} Hz", at as f32 * RATE / n as f32);
        assert!(folded < -70.0, "{folded:.1} dB");
    }
}

#[test]
fn clicks_are_found_at_their_own_frequencies() {
    // A deep drum with a short click of 5 kHz on top.
    let x = add(&hits(60.0, 0.4, 0.2, 0.6, 1.8), &hits(5000.0, 0.15, 0.004, 0.6, 1.8));
    let run = |way: usize, amount: f32| {
        let mut r = plain(way).with(P::CLICK, amount).with(P::CLICK_LOW, 1500.0);
        let late = r.run.latency();
        let y = r.play(&[], 1.8, Some(&x));
        let part = |s: &Sound, d: usize, f: f32, to: f32| s.cut(1.195 + d as f32 / RATE, to + d as f32 / RATE).tone(f);
        (part(&y, late, 5000.0, 1.22) - part(&x, 0, 5000.0, 1.22), part(&y, late, 60.0, 1.4) - part(&x, 0, 60.0, 1.4))
    };
    for way in 0..3 {
        let ((down, body), (up, _)) = (run(way, -18.0), run(way, 9.0));
        println!("way {way}: click {down:.1} dB and {up:+.1} dB, body {body:.2} dB");
        assert!(down < -8.0 && up > 5.0 && body.abs() < 0.2, "way {way}");
    }
}
