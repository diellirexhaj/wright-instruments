//! What Basswright promises.

use crate::stack::{AMPS, P, SPEC};
use wright_core::harness::{Rig, Sound, check, music, sine};
use wright_dsp::to_db;

const RATE: f32 = 48_000.0;

/// Everything off: what goes in comes out.
fn bare() -> Rig {
    Rig::new(&SPEC, RATE).with(P::SPLIT, 0.0).with(P::AMP, 0.0).with(P::CAB, 0.0)
}

fn split() -> Rig {
    Rig::new(&SPEC, RATE).with(P::AMP, 0.0).with(P::CAB, 0.0).with(P::LOW_COMP, 0.0).with(P::LOW_WARM, 0.0)
}

fn run(mut rig: Rig, x: &Sound) -> Sound {
    rig.play(&[], x.l.len() as f32 / RATE, Some(x))
}

/// Share of the overtones in dB against the tone itself.
fn dirt(s: &Sound, f: f32) -> f32 {
    let t = s.cut(0.4, 0.9);
    let sum: f32 = (2..9).map(|n| 10f32.powf(t.tone(f * n as f32) / 10.0)).sum();
    10.0 * sum.max(1e-20).log10() - t.tone(f)
}

#[test]
fn passes_the_check() {
    check(&SPEC);
}

#[test]
fn with_everything_off_nothing_changes() {
    let x = music(RATE, 2.0);
    let y = run(bare(), &x);
    let late = (SPEC.engine)(RATE, &std::sync::Arc::new(wright_core::Shared::new(400))).latency();
    let mono: Vec<f32> = x.l.iter().zip(&x.r).map(|(a, b)| 0.5 * (a + b)).collect();
    let worst = (4000..mono.len() - 4000).map(|i| (y.l[i + late] - mono[i]).abs()).fold(0f32, f32::max);
    println!("latency {late} samples, furthest off {worst:.5}");
    assert!(worst < 2e-3);
}

#[test]
fn the_low_end_stays_clean_while_the_middle_is_distorted() {
    let rig = || split().with(P::MID_KIND, 3.0).with(P::MID_DRIVE, 0.8).with(P::TOP_KIND, 3.0).with(P::TOP_DRIVE, 0.8);
    let (low, mid) = (run(rig(), &sine(RATE, 55.0, 0.25, 1.0)), run(rig(), &sine(RATE, 500.0, 0.25, 1.0)));
    let (a, b) = (dirt(&low, 55.0), dirt(&mid, 500.0));
    println!("overtones: {a:.1} dB at 55 Hz, {b:.1} dB at 500 Hz");
    assert!(a < -28.0 && b > -16.0);
}

#[test]
fn the_three_bands_add_up_to_the_whole() {
    // Without distortion the bands together have a flat response.
    for f in [40.0f32, 110.0, 220.0, 440.0, 900.0, 1600.0, 3000.0, 7000.0] {
        let x = sine(RATE, f, 0.1, 0.6);
        let y = run(split().with(P::MID_BLEND, 0.0).with(P::TOP_BLEND, 0.0), &x);
        let g = y.cut(0.3, 0.55).tone(f) - x.cut(0.3, 0.55).tone(f);
        println!("{f} Hz: {g:+.2} dB");
        assert!(g.abs() < 0.6);
    }
}

#[test]
fn every_distortion_and_amp_distorts_when_asked() {
    let x = sine(RATE, 330.0, 0.25, 1.0);
    for k in 0..crate::parts::dirt::KINDS.len() {
        let at = |d: f32| dirt(&run(split().with(P::MID_KIND, k as f32).with(P::MID_DRIVE, d).with(P::TOP_BLEND, 0.0), &x), 330.0);
        let (soft, hard) = (at(0.05), at(0.95));
        println!("{:<12} {soft:>6.1} dB soft, {hard:>6.1} dB hard", crate::parts::dirt::KINDS[k]);
        assert!(hard > -16.0 && hard > soft - 1.0);
    }
    for k in 1..crate::stack::AMPS.len() {
        let at = |g: f32| dirt(&run(bare().with(P::AMP, k as f32).with(P::GAIN, g).with(P::MASTER, 0.3 + 0.5 * g), &x), 330.0);
        let (soft, hard) = (at(0.05), at(0.95));
        println!("{:<16} {soft:>6.1} dB turned down, {hard:>6.1} dB turned up", crate::stack::AMPS[k]);
        assert!(hard > soft + 6.0 && hard > -24.0);
    }
}

#[test]
fn the_octaver_goes_down_and_transposing_moves_the_note() {
    let x = sine(RATE, 110.0, 0.25, 1.2);
    let y = run(bare().with(P::OCT_ONE, 1.0).with(P::OCT_DRY, 0.0), &x).cut(0.5, 1.1);
    println!("an octave down: {:.1} dB at 55 Hz, {:.1} dB at 110 Hz", y.tone(55.0), y.tone(110.0));
    assert!(y.tone(55.0) > y.tone(110.0) + 10.0);
    for semis in [-5.0f32, 3.0, 7.0] {
        let y = run(bare().with(P::TRANSPOSE, semis), &x).cut(0.5, 1.1);
        let f = 110.0 * (semis / 12.0).exp2();
        let c = 1200.0 * (y.pitch_near(f) / f).log2();
        println!("{semis:+} semitones: {c:+.1} cents off");
        assert!(c.abs() < 8.0);
    }
}

#[test]
fn the_tuner_reads_low_strings() {
    for f in [30.87f32, 41.2, 55.0, 98.0] {
        let mut rig = bare();
        let mut x = sine(RATE, f, 0.2, 1.5);
        // A string has overtones.
        let y = sine(RATE, 2.0 * f, 0.15, 1.5);
        for (a, b) in [(&mut x.l, &y.l), (&mut x.r, &y.r)] {
            for (a, b) in a.iter_mut().zip(b) {
                *a += b;
            }
        }
        rig.play(&[], 1.5, Some(&x));
        let read = rig.run.ctx.shared.probe[1].get();
        println!("{f} Hz reads {read:.2} Hz");
        assert!((1200.0 * (read / f).log2()).abs() < 4.0);
    }
}

#[test]
fn compressor_gate_and_filter_do_their_work() {
    let level = |rig: Rig, a: f32| to_db(run(rig, &sine(RATE, 110.0, a, 1.0)).cut(0.6, 0.95).rms());
    let comp = || bare().with(P::COMP, 0.8);
    let range = level(comp(), 0.5) - level(comp(), 0.05);
    println!("20 dB of input become {range:.1} dB");
    assert!(range < 11.0);
    let gate = || bare().with(P::GATE, -45.0);
    let (open, closed) = (level(gate(), 0.1), level(gate(), 0.002));
    println!("gate: {open:.1} dB open, {closed:.1} dB closed");
    assert!(open > -26.0 && closed < -90.0);
    let filter = |a: f32| {
        let x = music(RATE, 1.0);
        let x = Sound { l: x.l.iter().map(|x| x * a).collect(), r: x.r.iter().map(|x| x * a).collect(), ..x };
        run(bare().with(P::FOLLOW, 1.0).with(P::FOLLOW_TOUCH, 0.6), &x).brightness()
    };
    let (soft, loud) = (filter(0.05), filter(1.0));
    println!("touch filter: {soft:.0} Hz played softly, {loud:.0} Hz loud");
    assert!(loud > 1.2 * soft);
}

#[test]
fn an_own_response_is_used() {
    // A response that is one echo after 10 ms.
    let mut own = vec![RATE];
    let mut ir = vec![0f32; 2000];
    ir[0] = 1.0;
    ir[480] = 0.8;
    ir.iter().for_each(|x| own.extend([*x, *x]));
    let mut rig = bare().with(P::CAB, crate::stack::CABS.len() as f32 - 1.0);
    rig.run.ctx.shared.set_array("own", own);
    let mut x = sine(RATE, 100.0, 0.0, 0.5);
    x.l[12_000] = 0.5;
    x.r[12_000] = 0.5;
    let y = rig.play(&[], 0.5, Some(&x));
    let first = y.l.iter().position(|v| v.abs() > 0.1).unwrap_or(0);
    let after =
        y.l[first + 400..first + 560].iter().enumerate().fold((0, 0f32), |a, (k, v)| if v.abs() > a.1 { (k + 400, v.abs()) } else { a });
    println!("first at {first}, echo {} samples later, {:.2} as loud", after.0, after.1 / y.l[first].abs());
    assert!(after.0.abs_diff(480) < 3 && (after.1 / y.l[first].abs() - 0.8).abs() < 0.1);
}

#[test]
fn amps_are_as_loud_as_what_goes_in() {
    let x = music(RATE, 2.0);
    let mut worst = 0f32;
    for amp in 1..AMPS.len() {
        let row: Vec<f32> = (0..6)
            .map(|k| {
                let y = Rig::new(&SPEC, RATE)
                    .with(P::SPLIT, 0.0)
                    .with(P::AMP, amp as f32)
                    .with(P::CAB, 0.0)
                    .with(P::GAIN, k as f32 / 5.0)
                    .play(&[], 2.0, Some(&x));
                wright_dsp::to_db(y.cut(0.3, 2.0).rms() / x.cut(0.3, 2.0).rms())
            })
            .collect();
        println!("{:<16} {row:.1?}", AMPS[amp]);
        worst = row[1..].iter().fold(worst, |a, d| a.max(d.abs()));
    }
    assert!(worst < 4.5, "{worst:.1} dB");
}

#[test]
fn the_metronome_keeps_its_tempo_and_marks_the_bar() {
    let quiet = Sound { l: vec![0.0; 4 * 48_000], r: vec![0.0; 4 * 48_000], rate: RATE };
    let y = run(bare().with(P::CLICK, 0.8).with(P::CLICK_TEMPO, 120.0).with(P::CLICK_BAR, 3.0), &quiet);
    let mut at = Vec::new();
    let mut last = usize::MAX / 2;
    for (i, x) in y.l.iter().enumerate() {
        if x.abs() > 0.05 {
            if i.abs_diff(last) > 4800 {
                at.push(i);
            }
            last = i;
        }
    }
    println!("clicks at {at:?}");
    assert!((7..=9).contains(&at.len()));
    assert!(at.windows(2).all(|w| (w[1] - w[0]).abs_diff(24_000) < 40));
    // How often it crosses zero in its first 5 ms tells how high it is.
    let high = |i: usize| y.l[i..i + 240].windows(2).filter(|w| w[0] * w[1] < 0.0).count();
    let all: Vec<_> = at.iter().take(7).map(|i| high(*i)).collect();
    println!("height {all:?}");
    assert!(all[0] > all[1] + 3 && all[1] == all[2] && all[3] > all[4] + 3);
}
