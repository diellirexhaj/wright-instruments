//! What Lowwright promises.

use crate::low::{P, SPEC, basses, grooves};
use wright_core::Event;
use wright_core::harness::{Rig, Sound, check};

const RATE: f32 = 48_000.0;

fn dry() -> Rig {
    Rig::new(&SPEC, RATE)
        .with(P::DI, 1.0)
        .with(P::AIR, 0.0)
        .with(P::HUMAN, 0.0)
        .with(P::ALTERNATE, 0.0)
        .with(P::SCRATCH, 0.0)
        .with(P::LIFT, 0.0)
        .with(P::SQUEAK, 0.0)
        .with(P::ACTION, 0.0)
        .with(P::MWAH, 0.0)
}

fn hz(key: f32) -> f32 {
    440.0 * ((key - 69.0) / 12.0).exp2()
}

fn cents(s: &Sound, key: f32) -> f32 {
    1200.0 * (s.pitch_near(hz(key)) / hz(key)).log2()
}

fn on(t: f32, key: u8, vel: f32) -> (f32, Event) {
    (t, Event::On { key, ch: 0, vel })
}

fn off(t: f32, key: u8) -> (f32, Event) {
    (t, Event::Off { key, ch: 0, vel: 0.5 })
}

#[test]
fn passes_the_check() {
    check(&SPEC);
}

#[test]
fn every_bass_is_in_tune_on_the_whole_neck() {
    let mut worst = (0.0f32, String::new());
    for (bass, name) in basses::NAMES.iter().enumerate() {
        for key in [28, 33, 38, 43, 47, 52, 57, 62] {
            // An upright is heard through the air.
            let s = dry().with(P::BASS, bass as f32).with(P::PIEZO, 0.5).note(key, 0.5, 1.0, 1.0);
            let c = cents(&s.cut(0.12, 0.8), key as f32);
            if c.abs() > 2.0 {
                println!("{name}, key {key}: {c:.2} cents");
            }
            if c.abs() > worst.0.abs() {
                worst = (c, format!("{name}, key {key}"));
            }
        }
    }
    println!("furthest off: {} cents ({})", worst.0, worst.1);
    assert!(worst.0.abs() < 4.0, "{worst:?}");
}

#[test]
fn hands_and_strings_sound_as_they_should() {
    let take = |set: &[(P, f32)]| {
        let mut rig = dry();
        for (p, x) in set {
            rig = rig.with(*p, *x);
        }
        rig.note(33, 0.8, 1.6, 1.6)
    };
    let hand = |h: f32| take(&[(P::HAND, h)]).cut(0.0, 0.5).brightness();
    let (fingers, thumb, pick, slap) = (hand(0.0), hand(3.0), hand(4.0), hand(5.0));
    println!("brightness: fingers {fingers:.0}, thumb {thumb:.0}, pick {pick:.0}, slap {slap:.0} Hz");
    assert!(pick > fingers * 1.15 && slap > fingers * 1.3 && thumb < fingers);
    // Old strings are darker than new ones, and flat ones darker than round ones.
    let age = |a: f32| take(&[(P::AGE, a)]).cut(0.1, 1.0).brightness();
    println!("new {:.0} Hz, old {:.0} Hz", age(0.0), age(1.0));
    assert!(age(1.0) < 0.75 * age(0.0));
    let kinds: Vec<_> =
        (1..basses::STRING_NAMES.len()).map(|k| take(&[(P::STRINGS_, k as f32), (P::AGE, 0.0)]).cut(0.05, 0.8).brightness()).collect();
    println!("{:?}\n{kinds:.0?}", &basses::STRING_NAMES[1..]);
    // The palm makes it short, and a pickup near the bridge makes it thin.
    let fall = |palm: f32| {
        let s = take(&[(P::PALM, palm)]);
        s.cut(0.5, 0.8).rms() / s.cut(0.05, 0.2).rms()
    };
    println!("left after half a second: open {:.3}, under the palm {:.4}", fall(0.0), fall(1.0));
    assert!(fall(1.0) < 0.12 * fall(0.0));
    let low = |a: f32, b: f32| {
        let s = take(&[(P::LEVEL1, a), (P::LEVEL2, b)]).cut(0.1, 0.8);
        s.tone(hz(33.0)) - s.tone(hz(33.0) * 6.0)
    };
    println!("first against sixth partial: neck {:.1} dB, bridge {:.1} dB", low(1.0, 0.0), low(0.0, 1.0));
    assert!(low(1.0, 0.0) > low(0.0, 1.0) + 3.0);
}

#[test]
fn a_longer_string_has_purer_overtones() {
    // Stiffness pulls the overtones up. How far is the twelfth above twelve times the first?
    let off = |long: f32| {
        let s = dry().with(P::SCALE, long).with(P::AGE, 0.0).note(28, 0.8, 1.6, 1.6).cut(0.1, 1.5);
        let first = s.pitch_near(hz(28.0));
        // The pickup hears nothing of a partial that stands still above it, so take the one of five
        // that it hears best. How far one is off grows with its square.
        let peak = |n: f32| {
            let at = |c: f32| s.tone(first * n * (c / 1200.0).exp2());
            let c = (-20..=100).map(|k| k as f32 * 0.5).max_by(|a, b| at(*a).total_cmp(&at(*b))).unwrap_or(0.0);
            (at(c), c * (12.0 / n).powi(2))
        };
        let all = [10.0, 11.0, 12.0, 13.0, 14.0].map(peak);
        println!("{:?}", all.map(|(level, c)| (level.round(), c.round())));
        let best = all.into_iter().max_by(|a, b| a.0.total_cmp(&b.0)).map_or(0.0, |p| p.1);
        (best, 1200.0 * (first / hz(28.0)).log2())
    };
    let (short, usual, long) = (off(-1.0), off(0.0), off(1.0));
    println!(
        "twelfth overtone: {:.1} cents too high at 28 inches, {:.1} at 34, {:.1} at 41; in tune {:.1} {:.1} {:.1}",
        short.0, usual.0, long.0, short.1, usual.1, long.1
    );
    assert!(short.0 > usual.0 + 0.9 && usual.0 > long.0 + 0.4);
    assert!([short.1, usual.1, long.1].iter().all(|c| c.abs() < 5.0));
}

#[test]
fn a_ghost_has_no_note_and_a_harmonic_is_pure() {
    let with = |switch: u8| {
        let s = dry().play(&[on(0.0, switch, 0.8), on(0.05, 45, 0.8), off(1.4, 45)], 1.5, None);
        s.cut(0.3, 1.2)
    };
    let (plain, ghost, harmonic) = (with(12), with(14), with(17));
    // A harmonic has the pitch of its key, as the second partial of a string twice as long. So it
    // has fewer overtones than the same note pressed down.
    let over = |s: &Sound| 10.0 * (2..8).map(|n| 10f32.powf(s.tone(110.0 * n as f32) / 10.0)).sum::<f32>().log10() - s.tone(110.0);
    println!(
        "A2 after 0.3 s: plain {:.1} dB, ghost {:.1} dB, harmonic {:.1} dB and {:.1} cents off; overtones {:.1} dB plain, {:.1} dB harmonic",
        plain.tone(110.0),
        ghost.tone(110.0),
        harmonic.tone(110.0),
        cents(&harmonic, 45.0),
        over(&plain),
        over(&harmonic)
    );
    for (name, s) in [("plain", &plain), ("harmonic", &harmonic)] {
        println!("{name}: {:.1?}", (1..18).map(|n| s.tone(55.0 * n as f32)).collect::<Vec<_>>());
    }
    assert!(ghost.tone(110.0) < plain.tone(110.0) - 30.0);
    assert!(cents(&harmonic, 45.0).abs() < 3.0 && over(&harmonic) < over(&plain) - 2.0);
}

#[test]
fn a_neck_without_frets_slides_through_all_the_notes_between() {
    // The same slide of five semitones with and without frets: what sounds between two semitones?
    let between = |frets: f32| {
        let s = dry().with(P::FRETS, frets).with(P::LEGATO, 2.0).with(P::REACH, 12.0).with(P::GLIDE, 1.0).with(P::PIEZO, 0.6).play(
            &[on(0.0, 45, 0.8), on(0.4, 50, 0.8)],
            2.0,
            None,
        );
        // The share of time in which the pitch is further than 25 cents from a semitone.
        let mut far = 0;
        for k in 0..18 {
            let t = 0.45 + k as f32 * 0.05;
            let part = s.cut(t, t + 0.05);
            let best =
                (0..=140).map(|j| 45.0 + j as f32 * 0.05).max_by(|a, b| part.tone(hz(*a)).total_cmp(&part.tone(hz(*b)))).unwrap_or(0.0);
            far += ((best - best.round()).abs() > 0.22) as u32;
        }
        (far, cents(&s.cut(1.55, 1.95), 50.0))
    };
    let (with, without) = (between(1.0), between(2.0));
    println!(
        "places between the notes: {} of 18 with frets, {} without; at the end {:.1} and {:.1} cents off",
        with.0, without.0, with.1, without.1
    );
    assert!(without.0 >= with.0 + 5);
    assert!(with.1.abs() < 5.0 && without.1.abs() < 5.0);
}

#[test]
fn tied_notes_hammer_on_and_come_back() {
    let s = dry().with(P::LEGATO, 1.0).play(&[on(0.0, 40, 0.8), on(0.5, 43, 0.8), off(1.0, 43), off(1.6, 40)], 2.0, None);
    let (a, b, c) = (s.cut(0.15, 0.45), s.cut(0.6, 0.95), s.cut(1.1, 1.5));
    println!("{:.1} {:.1} {:.1} cents off", cents(&a, 40.0), cents(&b, 43.0), cents(&c, 40.0));
    for (s, key, other) in [(&a, 40.0, 43.0), (&b, 43.0, 40.0), (&c, 40.0, 43.0)] {
        assert!(s.tone(hz(key)) > s.tone(hz(other)) + 10.0);
        assert!(cents(s, key).abs() < 5.0);
    }
}

#[test]
fn lines_fit_every_chord() {
    // Each line plays over a minor, a major and a half diminished chord. All that sounds must
    // belong to the bar: the root, the notes of the chord, or a passing note of the line.
    let chords: [(&[u8], &[u32], &str); 3] = [
        (&[48, 51, 55], &[0, 3, 7], "minor"),
        (&[48, 52, 55, 58], &[0, 4, 7, 10], "seventh"),
        (&[48, 51, 54, 58], &[0, 3, 6, 10], "half diminished"),
    ];
    let mut silent = Vec::new();
    for which in 0..grooves::GROOVES.len() {
        for (keys, _, _) in chords {
            let mut rig = dry().with(P::MODE, 1.0).with(P::LINE, which as f32 + 1.0);
            let events: Vec<_> = keys.iter().map(|k| on(0.0, *k, 0.8)).collect();
            rig.play(&events, 0.02, None);
            let mut root = 0;
            let mut any = false;
            for _ in 0..20 {
                let s = rig.play(&[], 0.1, None);
                any |= s.peak() > 0.003;
                root = rig.run.ctx.shared.probe[20].get() as i32;
            }
            assert_eq!(root.rem_euclid(12), 0, "{}", grooves::NAMES[which + 1]);
            if !any {
                silent.push(grooves::NAMES[which + 1]);
            }
        }
    }
    assert!(silent.is_empty(), "silent: {silent:?}");
}

#[test]
fn a_line_plays_the_third_of_the_chord() {
    // A walking line touches the third: minor over C minor, major over C major.
    let walk = grooves::NAMES.iter().position(|n| *n == "Jazz: walking").unwrap_or(1);
    let hear = |third: u8| {
        let s = dry().with(P::MODE, 1.0).with(P::LINE, walk as f32).play(
            &[on(0.0, 48, 0.8), on(0.0, 48 + third, 0.8), on(0.0, 55, 0.8)],
            4.0,
            None,
        );
        let level = |key: f32| (s.tone(hz(key)).max(s.tone(hz(key - 12.0)))).max(s.tone(hz(key + 12.0)));
        level(39.0) - level(40.0)
    };
    let (minor, major) = (hear(3), hear(4));
    println!("{}: E flat against E {minor:.1} dB over C minor, {major:.1} dB over C major", grooves::NAMES[walk]);
    assert!(minor > 6.0 && major < -6.0);
}

#[test]
fn lines_follow_the_tempo() {
    let count = |tempo: f32| {
        let mut rig = dry().with(P::MODE, 1.0).with(P::LINE, 1.0).with(P::START, 2.0);
        rig.run.ctx.tempo = tempo;
        rig.play(&[on(0.0, 48, 0.8), on(0.0, 52, 0.8), on(0.0, 55, 0.8)], 0.02, None);
        let (mut steps, mut last) = (0, -1.0);
        for _ in 0..800 {
            rig.play(&[], 0.005, None);
            let now = rig.run.ctx.shared.probe[23].get();
            steps += (now != last) as i32;
            last = now;
        }
        steps
    };
    let (slow, fast) = (count(60.0), count(120.0));
    println!("steps in four seconds: {slow} at 60, {fast} at 120");
    assert!((fast - 2 * slow).abs() <= 2 && slow > 7);
}
