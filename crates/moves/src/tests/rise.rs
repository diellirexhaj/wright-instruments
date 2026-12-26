use super::*;
use crate::kit::time;
use crate::rise::P::{self, *};
use crate::rise::{Move, SPEC, length_of, library};
use wright_core::common::C;
use wright_core::harness::check;

const RATE: f32 = 48_000.0;

/// Nothing sounds but what is asked for, and no rack behind it.
fn bare(all: &[(P, f32)]) -> Rig {
    let mut rig = Rig::new(&SPEC, RATE);
    for (p, x) in [(TONE, -60.0), (AIR, -60.0), (FILTER, 0.0), (TOUCH, 0.0), (WIDE, 0.0)].iter().chain(all) {
        rig = rig.with(*p, *x);
    }
    rig
}

#[test]
fn passes_the_common_checks() {
    check(&SPEC);
}

#[test]
fn lands_exactly_on_the_bar() {
    for tempo in [87.0, 120.0, 174.3] {
        for from in [0.0, 1.37, 5.9, 3.98] {
            for (climb, bar) in [(3.0, 4.0), (4.0, 4.0), (5.0, 3.0), (5.0, 7.0)] {
                let mut rig = bare(&[(HIT, 0.0), (HIT_KIND, 2.0), (CLIMB, climb), (LANDS, 2.0), (BAR, bar)]);
                song(&mut rig, from, tempo);
                let s = rig.play(&[on(0.0, 60)], 12.0, None);
                let long = time::beats(climb as usize, bar as f64);
                let land = time::plan(from, long, bar as f64).land;
                assert!((land / bar as f64).fract() < 1e-9);
                let wanted = ((land - from) * 60.0 / tempo as f64) as f32;
                let found = first_over(&s, 0.004);
                assert!(
                    (found - wanted).abs() < 0.0008,
                    "tempo {tempo}, from beat {from}, {climb}: lands at {found} s instead of {wanted} s"
                );
            }
        }
    }
}

#[test]
fn a_change_of_the_tempo_is_followed() {
    let mut rig = bare(&[(HIT, 0.0), (HIT_KIND, 2.0), (CLIMB, 5.0), (LANDS, 2.0)]);
    song(&mut rig, 0.0, 120.0);
    // Four beats at 120 and four at 75.
    let a = rig.play(&[on(0.0, 60)], 2.0, None);
    assert!(a.peak() < 1e-4);
    rig.run.ctx.tempo = 75.0;
    let found = first_over(&rig.play(&[], 5.0, None), 0.004);
    assert!((found - 3.2).abs() < 0.0008, "{found}");
}

#[test]
fn a_loop_of_the_song_takes_the_move_along() {
    let mut rig = bare(&[(HIT, 0.0), (HIT_KIND, 2.0), (CLIMB, 4.0), (LANDS, 2.0)]);
    song(&mut rig, 6.0, 120.0);
    // It wants to land on beat 12; on beat 8 the song goes back to 0.
    rig.play(&[on(0.0, 60)], 1.0, None);
    rig.run.ctx.beat = 0.0;
    let found = first_over(&rig.play(&[], 4.0, None), 0.004);
    let land = time::plan(6.0, 4.0, 4.0).land;
    assert!((found - (land - 8.0) as f32 * 0.5).abs() < 0.0008, "{found}, lands on {land}");
}

#[test]
fn the_silence_before_the_landing_is_silent() {
    let mut rig = bare(&[(TONE, 0.0), (AIR, 0.0), (BACK, 0.0), (HIT, 0.0), (HIT_KIND, 2.0), (GAP_LEN, 4.0), (CLIMB, 4.0), (GROW, 6.0)]);
    song(&mut rig, 0.0, 120.0);
    let s = rig.play(&[on(0.0, 60)], 3.0, None);
    assert!(decibels(s.cut(1.0, 1.45).rms()) > -30.0);
    assert!(decibels(s.cut(1.52, 1.998).peak()) < -60.0, "{}", decibels(s.cut(1.52, 1.998).peak()));
    assert!(decibels(s.cut(2.0, 2.2).rms()) > -30.0);
}

#[test]
fn the_roll_strikes_on_the_grid() {
    // Rims from eighths to sixteenths: ten strokes before a landing without a hit.
    let mut rig = bare(&[(ROLL, 0.0), (DRUM, 5.0), (ROLL_FROM, 3.0), (ROLL_TO, 5.0), (ROLL_RING, 0.0), (GROW, 0.0), (CLIMB, 4.0)]);
    song(&mut rig, 0.0, 100.0);
    let s = rig.play(&[on(0.0, 60)], 3.0, None);
    let beat = 0.6;
    let mut wanted: Vec<f32> = (0..4).map(|k| k as f32 * 0.5).collect();
    wanted.extend((0..8).map(|k| 2.0 + k as f32 * 0.25));
    for t in &wanted {
        let at = t * beat;
        let before = if at > 0.02 { s.cut(at - 0.012, at - 0.001).rms() } else { 0.0 };
        let after = s.cut(at, at + 0.011).rms();
        assert!(after > 6.0 * before.max(1e-4), "no stroke on beat {t}: {after} after {before}");
    }
    assert!(s.cut(2.4 + 0.05, 3.0).rms() < 0.02);
}

#[test]
fn pitch_and_low_end_are_in_tune() {
    let mut rig = bare(&[(TONE, 0.0), (WAVE, 2.0), (COPIES, 1.0), (SPREAD, 0.0), (FROM, 0.0), (TO, 0.0), (GROW, 0.0), (CLIMB, 5.0)]);
    let s = rig.play(&[on(0.0, 69)], 3.0, None).cut(0.5, 2.5);
    let cents = 1200.0 * (s.pitch_near(440.0) / 440.0).log2();
    assert!(cents.abs() < 2.5, "{cents} cents");
    let mut rig = bare(&[(SUB, 0.0), (SUB_TIME, 0.1), (SUB_LEN, 4.0), (SUB_HEAT, 0.0), (CLIMB, 0.0), (LANDS, 0.0)]);
    let s = rig.play(&[on(0.0, 60)], 2.5, None).cut(0.8, 2.4);
    let cents = 1200.0 * (s.pitch_near(65.406) / 65.406).log2();
    assert!(cents.abs() < 6.0, "{cents} cents");
}

#[test]
fn half_tones_are_steps() {
    // One octave in one bar at 60: twelve steps in four seconds.
    let mut rig =
        bare(&[(TONE, 0.0), (WAVE, 2.0), (COPIES, 1.0), (SPREAD, 0.0), (FROM, 0.0), (TO, 12.0), (STEP, 1.0), (GROW, 0.0), (CLIMB, 4.0)]);
    song(&mut rig, 0.0, 60.0);
    let s = rig.play(&[on(0.0, 57)], 4.0, None);
    for k in 1..12 {
        // The middle of a step.
        let t = k as f32 / 3.0;
        let f = 220.0 * (k as f32 / 12.0).exp2();
        let cents = 1200.0 * (s.cut(t - 0.09, t + 0.13).pitch_near(f) / f).log2();
        assert!(cents.abs() < 12.0, "step {k}: {cents} cents");
    }
}

#[test]
fn the_stairs_never_end() {
    // Two octaves up, and it is as bright as before.
    let mut rig = bare(&[(TONE, 0.0), (WAVE, 4.0), (FROM, 0.0), (TO, 24.0), (GROW, 0.0), (CLIMB, 6.0)]);
    let s = rig.play(&[on(0.0, 60)], 8.0, None);
    let parts: Vec<f32> = [0.5, 2.5, 4.5, 6.5].iter().map(|t| s.cut(*t, t + 1.0).brightness()).collect();
    let (lo, hi) = parts.iter().fold((f32::MAX, 0f32), |a, x| (a.0.min(*x), a.1.max(*x)));
    assert!(hi / lo < 1.6, "{parts:?}");
}

#[test]
fn backwards_grows_and_stops() {
    for kind in 0..6 {
        let mut rig = bare(&[(BACK, 0.0), (BACK_KIND, kind as f32), (BACK_LEN, 5.0), (CLIMB, 4.0)]);
        song(&mut rig, 0.0, 120.0);
        let s = rig.play(&[on(0.0, 60)], 2.5, None);
        let (early, late) = (s.cut(0.2, 0.6).rms(), s.cut(1.7, 1.99).rms());
        assert!(late > 3.0 * early, "kind {kind}: {early} and then {late}");
        assert!(decibels(s.cut(2.02, 2.5).peak()) < -60.0, "kind {kind} goes on after the landing");
    }
}

#[test]
fn a_chord_has_one_landing() {
    let play = |keys: &[u8]| {
        let mut rig = bare(&[(HIT, 0.0), (SUB, 0.0), (AIR, 0.0), (CLIMB, 3.0)]);
        song(&mut rig, 0.0, 120.0);
        rig.play(&keys.iter().map(|k| on(0.0, *k)).collect::<Vec<_>>(), 2.5, None).rms()
    };
    let (one, four) = (play(&[60]), play(&[60, 64, 67, 71]));
    assert!((decibels(four) - decibels(one)).abs() < 0.2, "{one} and {four}");
}

#[test]
fn keys_choose_the_length() {
    for (key, beats) in [(60, 1.0), (62, 2.0), (64, 4.0), (66, 12.0)] {
        assert_eq!(length_of(key, 4.0), beats);
        let mut rig = bare(&[(HIT, 0.0), (HIT_KIND, 2.0), (KEY_MODE, 1.0), (LANDS, 0.0)]);
        let found = first_over(&rig.play(&[on(0.0, key)], 7.0, None), 0.004);
        assert!((found - 0.5 * beats as f32).abs() < 0.0008, "key {key}: {found}");
    }
}

#[test]
fn twelve_keys_play_twelve_moves() {
    let mut rig = Rig::new(&SPEC, RATE).preset("House, twelve keys").common(C::REVERB, 0.0);
    // C gets the deep hit, D the glass.
    let names: Vec<String> = (SPEC.presets)().into_iter().map(|p| p.name).collect();
    let place = |n: &str| names.iter().position(|x| x == n).unwrap() as f32;
    rig.shared.edit("set", 0, place("Deep hit"), || vec![0.0; 12]);
    rig.shared.edit("set", 2, place("Glass and sub"), || vec![0.0; 12]);
    let a = rig.play(&[on(0.05, 60)], 2.0, None);
    let b = rig.play(&[on(3.0, 74)], 5.0, None).cut(3.0, 5.0);
    assert!(b.brightness() > 2.0 * a.brightness(), "{} and {}", a.brightness(), b.brightness());
}

#[test]
fn it_lands_when_the_key_is_let_go() {
    let mut rig = bare(&[(HIT, 0.0), (HIT_KIND, 2.0), (ENDS_LIKE, 2.0), (CLIMB, 3.0), (LANDS, 1.0), (TONE, -12.0)]);
    song(&mut rig, 0.0, 120.0);
    // The climb ends after one second, the hand holds on until 1.7: the next beat is at 2.0.
    let s = rig.play(&[on(0.0, 60), off(1.7, 60)], 4.0, None);
    let quiet = s.cut(1.1, 1.99).peak();
    assert!(s.cut(2.0, 2.05).peak() > 1.5 * quiet, "{} after {quiet}", s.cut(2.0, 2.05).peak());
}

#[test]
fn the_sound_never_asks_for_memory() {
    library();
    for name in ["The whole ride", "Main stage, sixteen bars", "Foundry", "House, twelve keys", "The wheel is the lift"] {
        let mut rig = Rig::new(&SPEC, RATE).preset(name);
        let (mut l, mut r) = (vec![0f32; 256], vec![0f32; 256]);
        let mut events = Vec::with_capacity(64);
        // The frame around every plugin keeps the last 64 strengths of the keys in a list that grows
        // while they are played. It is filled first, so that only Risewright is counted here.
        for _ in 0..70 {
            events.push((0, Event::On { key: 60, ch: 0, vel: 0.8 }));
            events.push((1, Event::Off { key: 60, ch: 0, vel: 0.5 }));
            rig.run.process(&mut l, &mut r, None, &mut events);
            events.clear();
        }
        let (_, times, _) = asked(|| {
            for k in 0..900u32 {
                if k % 60 == 5 {
                    events.push((k % 200, Event::On { key: 48 + (k / 60) as u8, ch: 0, vel: 0.8 }));
                } else if k % 60 == 50 {
                    events.push((3, Event::Off { key: 48 + (k / 60) as u8, ch: 0, vel: 0.5 }));
                }
                l.fill(0.0);
                r.fill(0.0);
                rig.run.process(&mut l, &mut r, None, &mut events);
                events.clear();
            }
        });
        assert_eq!(times, 0, "{name}");
    }
}

#[test]
fn one_instance_is_small() {
    library();
    let shared = std::sync::Arc::new(wright_core::Shared::new(SPEC.all_defs().len()));
    let (_engine, _, bytes) = asked(|| (SPEC.engine)(RATE, &shared));
    println!("one engine: {} KB, all moves for everybody: {} KB", bytes / 1024, library().len() * size_of::<Move>() / 1024);
    assert!(bytes < 200 * 1024, "{bytes} bytes");
}

#[test]
#[ignore = "measures time: run it alone"]
fn normal_playing_is_light() {
    // The heaviest sounds with a chord of three keys. Other programs can only make it slower.
    for name in ["Passing train", "Endless stairs"] {
        let best = (0..12)
            .map(|_| {
                let mut rig = Rig::new(&SPEC, RATE).preset(name);
                rig.play(&[on(0.0, 48), on(0.0, 55), on(0.0, 60)], 0.2, None);
                let t = std::time::Instant::now();
                rig.play(&[], 1.0, None);
                t.elapsed().as_secs_f32()
            })
            .fold(f32::MAX, f32::min);
        println!("three keys of {name}: {:.1} % of one core", 100.0 * best);
        assert!(best < 0.05, "{best}");
    }
}

/// How a sound is played for measuring: in a song at 120, one key, until it has landed and rung.
fn listen(name: &str) -> Sound {
    let mut rig = Rig::new(&SPEC, RATE).preset(name);
    let defs = rig.run.defs.clone();
    let v = |p: P| {
        let (_, value) = (SPEC.presets)()
            .into_iter()
            .find(|q| q.name == name)
            .unwrap()
            .values
            .into_iter()
            .find(|v| v.0 == p as usize)
            .unwrap_or((0, defs[p as usize].default()));
        value
    };
    // A set is heard with its D, which climbs for two or four bars in all of them.
    let climb = match v(KEY_MODE) as usize {
        1 => 4.0,
        2 => 16.0,
        _ => time::beats(v(CLIMB) as usize, 4.0),
    };
    let key = if v(KEY_MODE) == 2.0 { 62 } else { 60 };
    let fall = time::beats(v(FALL) as usize, 4.0);
    let long = 0.5 * (climb + fall) as f32 + 2.5;
    let mut all = vec![on(0.0, key)];
    if v(ENDS_LIKE) == 3.0 {
        all.extend((0..100).map(|k| (k as f32 * long / 160.0, Event::Cc { cc: 1, ch: 0, value: k as f32 / 100.0 })));
        all.push(off(long * 0.63, 60));
    } else if v(ENDS_LIKE) == 2.0 {
        all.push(off(0.5 * climb as f32 - 0.1, 60));
    }
    song(&mut rig, 0.0, 120.0);
    rig.play(&all, long, None)
}

#[test]
fn every_sound_has_its_level_and_its_own_face() {
    let names: Vec<String> = (SPEC.presets)().into_iter().map(|p| p.name).collect();
    assert!(names.len() >= 60, "{}", names.len());
    let results: Vec<(String, f32, f32, f32, Vec<f32>)> = std::thread::scope(|s| {
        let all: Vec<_> = (0..6)
            .map(|t| {
                let names = &names;
                s.spawn(move || {
                    names
                        .iter()
                        .enumerate()
                        .filter(|(i, _)| i % 6 == t)
                        .map(|(i, n)| {
                            let s = listen(n);
                            let (level, at) = loudest(&s, 0.4);
                            (i, (n.clone(), level, at, decibels(s.peak()), look(&s)))
                        })
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        let mut out: Vec<_> = all.into_iter().flat_map(|h| h.join().unwrap()).collect();
        out.sort_by_key(|x| x.0);
        out.into_iter().map(|x| x.1).collect()
    });
    let mut faults = Vec::new();
    for (name, level, at, peak, _) in &results {
        println!("{level:6.1} dB at {at:5.2} s, peak {peak:5.1}  {name}");
        // The loudest 0.4 seconds; what is only low is measured higher, because it is heard softer.
        if !(-18.5..=-8.5).contains(level) || *peak > 0.0 {
            faults.push(format!("{name}: {level:.1} dB, peak {peak:.1}"));
        }
    }
    for i in 0..results.len() {
        for j in 0..i {
            let d = apart(&results[i].4, &results[j].4);
            // The sets begin with the sound of their first key.
            if d < 1.5 && !results[i].0.contains("twelve keys") {
                faults.push(format!("{} and {} differ by {d:.2} dB only", results[i].0, results[j].0));
            }
        }
    }
    assert!(faults.is_empty(), "\n  {}", faults.join("\n  "));
}
