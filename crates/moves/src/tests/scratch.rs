use super::*;
use crate::scratch::P::{self, *};
use crate::scratch::{SPEC, cell};
use wright_core::harness::check;

const RATE: f32 = 48_000.0;

/// A tone of 440 Hz on the record, nothing around it, and a hand that never misses.
fn bare(all: &[(P, f32)]) -> Rig {
    let mut rig = Rig::new(&SPEC, RATE);
    for (p, x) in
        [(RECORD, 24.0), (NOISE, -60.0), (WEAR, 0.0), (DIRT, 0.0), (WOW, 0.0), (TIGHT, 1.0), (TOUCH, 0.0), (SLIP, 0.0), (TURNS, 0.0)]
            .iter()
            .chain(all)
    {
        rig = rig.with(*p, *x);
    }
    rig
}

#[test]
fn passes_the_common_checks() {
    check(&SPEC);
}

#[test]
fn the_record_itself_is_in_tune() {
    for (key, wanted) in [(60, 440.0), (72, 880.0), (55, 329.63)] {
        let s = bare(&[(KEY_MODE, 2.0)]).play(&[on(0.0, key)], 1.2, None).cut(0.2, 1.1);
        let cents = 1200.0 * (s.pitch_near(wanted) / wanted).log2();
        assert!(cents.abs() < 2.0, "key {key}: {cents} cents");
    }
}

#[test]
fn a_hand_twice_as_fast_sounds_an_octave_higher() {
    // A baby in one second: half of it forwards. 0.25 seconds of record in 0.5 seconds are 220 Hz.
    for (reach, wanted) in [(0.25, 220.0), (0.5, 440.0), (1.0, 880.0)] {
        let mut rig = bare(&[(SCRATCH, 0.0), (ROUND, 6.0), (REACH, reach)]);
        song(&mut rig, 0.0, 120.0);
        let s = rig.play(&[on(0.0, 60)], 1.0, None);
        for part in [s.cut(0.1, 0.4), s.cut(0.6, 0.9)] {
            let cents = 1200.0 * (part.pitch_near(wanted) / wanted).log2();
            assert!(cents.abs() < 12.0, "reach {reach}: {cents} cents");
        }
    }
}

#[test]
fn rounds_begin_on_the_grid_of_the_song() {
    for tempo in [83.0, 120.0, 171.0] {
        for from in [0.0, 2.3, 5.87] {
            // A stab is open for the first fifth of its beat only.
            let mut rig = bare(&[(SCRATCH, 3.0), (ROUND, 5.0), (REACH, 0.3), (SHARP, 1.0)]);
            song(&mut rig, from, tempo);
            let s = rig.play(&[on(0.0, 60)], 4.0, None);
            let beat = 60.0 / tempo;
            // From the second full round on.
            let mut line = (from as f32).ceil() + 1.0;
            while (line + 1.0 - from as f32) * beat < 3.9 {
                let at = (line - from as f32) * beat;
                let (before, after) = (s.cut(at - 0.03, at - 0.002).rms(), s.cut(at + 0.004, at + 0.05).rms());
                assert!(after > 0.05 && before < 0.003, "tempo {tempo}, beat {line}: {before} and {after}");
                line += 1.0;
            }
        }
    }
}

#[test]
fn the_fader_cuts_as_often_as_it_says() {
    use crate::scratch::cuts_of;
    // Chirp, transformer, flares and crab: silences in one round of a second.
    for scratch in [4, 7, 8, 9, 10, 11, 12] {
        let mut rig = bare(&[(SCRATCH, scratch as f32), (ROUND, 6.0), (REACH, 0.5), (SHARP, 1.0)]);
        song(&mut rig, 0.0, 120.0);
        let s = rig.play(&[on(0.0, 60)], 3.0, None).cut(1.0, 2.0);
        for (a, b) in cuts_of(scratch) {
            let mid = 0.5 * (a + b);
            let quiet = s.cut((mid - 0.004f32).max(0.0), mid + 0.004).rms();
            assert!(quiet < 0.02, "scratch {scratch} is open at {mid}: {quiet}");
        }
        assert!(s.rms() > 0.08);
    }
}

#[test]
fn a_brake_stops_and_a_backspin_goes_back() {
    let mut rig = bare(&[(KEY_MODE, 2.0), (END, 2.0), (STOP, 1.0), (AROUND, 1.0)]);
    let s = rig.play(&[on(0.0, 60), off(0.5, 60)], 2.0, None);
    let half = s.cut(0.9, 1.0).pitch_near(440.0 * 0.5);
    assert!(half < 260.0, "{half}");
    assert!(s.cut(1.52, 2.0).peak() < 0.002);
    let mut rig = bare(&[(SCRATCH, 23.0), (ROUND, 6.0)]);
    song(&mut rig, 0.0, 120.0);
    rig.play(&[on(0.0, 60)], 0.3, None);
    assert!(rig.shared.probe[cell::SPEED].get() < -1.5);
    let rest = rig.play(&[], 1.5, None);
    assert!(rest.cut(0.75, 1.5).peak() < 0.003, "{}", rest.cut(0.75, 1.5).peak());
}

#[test]
fn how_often_it_is_played() {
    for (times, rounds) in [(1.0, 1.0f32), (2.0, 2.0), (3.0, 4.0)] {
        let mut rig = bare(&[(SCRATCH, 0.0), (ROUND, 5.0), (REPEAT, times)]);
        song(&mut rig, 0.0, 120.0);
        let s = rig.play(&[on(0.0, 60), off(0.1, 60)], 3.0, None);
        assert!(s.cut(rounds * 0.5 - 0.2, rounds * 0.5 - 0.05).rms() > 0.05);
        assert!(s.cut(rounds * 0.5 + 0.03, 3.0).peak() < 0.003, "{rounds}");
    }
}

#[test]
fn mouse_wheel_and_bender_are_hands() {
    // The mouse takes the record a quarter of a second further in half a second.
    let mut rig = bare(&[]);
    rig.shared.probe[cell::HELD].set(1.0);
    rig.block = 64;
    rig.play(&[], 0.05, None);
    let mut all = Vec::new();
    for k in 0..375 {
        rig.shared.probe[cell::TAKEN].set(0.5 * (k as f32 + 1.0) / 750.0);
        all.extend(rig.play(&[], 64.0 / RATE, None).l);
    }
    let s = Sound { r: all.clone(), l: all, rate: RATE };
    let f = s.cut(0.15, 0.45).pitch_near(220.0);
    assert!((1200.0 * (f / 220.0).log2()).abs() < 25.0, "{f}");
    rig.shared.probe[cell::HELD].set(0.0);
    rig.play(&[], 0.5, None);
    assert!(rig.play(&[], 0.2, None).peak() < 0.001);
    let bend = |t: f32, semis: f32| (t, Event::Bend { ch: 0, semis });
    let steps: Vec<_> = (0..60).map(|k| bend(0.01 * k as f32, k as f32 / 30.0)).collect();
    assert!(bare(&[]).play(&steps, 0.6, None).cut(0.2, 0.6).rms() > 0.03, "the bender moves nothing");
    // The wheel closes the fader.
    let cc = |t: f32, value: f32| (t, Event::Cc { ch: 0, cc: 1, value });
    let s = bare(&[(KEY_MODE, 2.0)]).play(&[on(0.0, 60), cc(0.5, 1.0)], 1.0, None);
    assert!(s.cut(0.2, 0.45).rms() > 0.1 && s.cut(0.7, 1.0).peak() < 0.004);
}

#[test]
fn drawn_lines_are_played() {
    let mut rig = bare(&[(SCRATCH, 27.0), (ROUND, 6.0), (REACH, 0.5), (SHARP, 1.0)]);
    song(&mut rig, 0.0, 120.0);
    // Straight on, and the fader is closed in the second half.
    rig.shared.set_array("hand", (0..33).map(|k| k as f32 / 32.0).collect());
    rig.shared.set_array("fader", (0..32).map(|k| (k < 16) as u8 as f32).collect());
    let s = rig.play(&[on(0.0, 60)], 1.0, None);
    let f = s.cut(0.1, 0.45).pitch_near(220.0);
    assert!((1200.0 * (f / 220.0).log2()).abs() < 12.0, "{f}");
    assert!(s.cut(0.52, 0.98).peak() < 0.01);
}

#[test]
fn an_own_sound_can_be_scratched() {
    let mut rig = bare(&[(RECORD, 29.0), (KEY_MODE, 2.0)]);
    let mut table = vec![44_100.0];
    for i in 0..44_100 {
        let x = (i as f32 / 44_100.0 * 300.0 * std::f32::consts::TAU).sin() * 0.5;
        table.extend([x, x]);
    }
    // As a file, and as the project keeps it.
    for table in [table.clone(), crate::scratch::slim(&table)] {
        rig.shared.set_array("own", table);
        rig.play(&[], 0.5, None);
        let f = rig.play(&[on(0.0, 60), off(0.9, 60)], 0.9, None).cut(0.2, 0.8).pitch_near(300.0);
        assert!((1200.0 * (f / 300.0).log2()).abs() < 3.0, "{f}");
    }
}

#[test]
fn the_sound_never_asks_for_memory() {
    for name in ["Ahh, every key another scratch", "Fast hands", "Piano on an old record", "Needle drop"] {
        let mut rig = Rig::new(&SPEC, RATE).preset(name);
        let (mut l, mut r) = (vec![0f32; 256], vec![0f32; 256]);
        let mut events = Vec::with_capacity(64);
        // Record, effects and the list of the last keys come first.
        for _ in 0..70 {
            events.push((0, Event::On { key: 60, ch: 0, vel: 0.8 }));
            events.push((1, Event::Off { key: 60, ch: 0, vel: 0.5 }));
            rig.run.process(&mut l, &mut r, None, &mut events);
            events.clear();
        }
        let (_, times, _) = asked(|| {
            for k in 0..900u32 {
                if k % 30 == 5 {
                    events.push((k % 200, Event::On { key: 36 + (k / 30) as u8, ch: 0, vel: 0.8 }));
                } else if k % 30 == 28 {
                    events.push((3, Event::Off { key: 36 + (k / 30) as u8, ch: 0, vel: 0.5 }));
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
fn records_are_small_and_shared() {
    let shared = std::sync::Arc::new(wright_core::Shared::new(SPEC.all_defs().len()));
    let heavy = SPEC.heavy.expect("records are made beside the sound");
    let mut most = 0;
    for kind in 0..29 {
        let mut what = [0.0; 12];
        what[0] = kind as f32;
        let ((_engine, _record), _, first) = asked(|| ((SPEC.engine)(RATE, &shared), heavy(&what, &shared, RATE)));
        let (_again, _, second) = asked(|| heavy(&what, &shared, RATE));
        assert!(second < 200, "a second one of record {kind} takes {second} bytes");
        most = most.max(first);
    }
    println!("the largest record with its engine: {} KB", most / 1024);
    assert!(most < 512 * 1024, "{most}");
    // The longest sound of one's own, with what the project keeps of it.
    let mut what = [0.0; 12];
    what[0] = 29.0;
    let file: Vec<f32> = std::iter::once(48_000.0).chain((0..400_000).map(|i| (i as f32 * 0.03).sin())).collect();
    let (_kept, _, bytes) = asked(|| {
        let engine = (SPEC.engine)(RATE, &shared);
        shared.set_array("own", crate::scratch::slim(&file));
        (engine, heavy(&what, &shared, RATE))
    });
    println!("an own sound of three seconds with its engine: {} KB", bytes / 1024);
    assert!(bytes < 1024 * 1024, "{bytes}");
}

#[test]
#[ignore = "measures time: run it alone"]
fn eight_keys_are_light() {
    let mut worst = (0.0, String::new());
    for p in (SPEC.presets)() {
        let best = (0..4)
            .map(|_| {
                let mut rig = Rig::new(&SPEC, RATE).load(&p).with(DECK, 1.0);
                song(&mut rig, 0.0, 120.0);
                rig.play(&(0..8).map(|k| on(0.0, 48 + 3 * k)).collect::<Vec<_>>(), 0.1, None);
                let t = std::time::Instant::now();
                rig.play(&[], 0.5, None);
                t.elapsed().as_secs_f32() * 2.0
            })
            .fold(f32::MAX, f32::min);
        if best > worst.0 {
            worst = (best, p.name.clone());
        }
    }
    println!("eight keys, eight decks, {}: {:.1} % of one core", worst.1, 100.0 * worst.0);
    assert!(worst.0 < 0.08);
}

fn listen(p: &wright_core::Preset) -> Sound {
    let mut rig = Rig::new(&SPEC, RATE).load(p);
    song(&mut rig, 0.0, 120.0);
    // Two bars: in a kit eight scratches one after the other, else one key and later a lower one.
    let kit = p.name.contains("every key");
    let mut all = Vec::new();
    if kit {
        for (k, key) in [36, 40, 43, 44, 47, 49, 50, 80].into_iter().enumerate() {
            all.extend([on(0.5 * k as f32, key), off(0.5 * k as f32 + 0.45, key)]);
        }
    } else if p.name.contains("hands") && p.name.contains("Wheel") {
        all.extend([on(0.0, 60), off(1.0, 60)]);
        all.extend((0..200).map(|k| (1.2 + 0.01 * k as f32, Event::Cc { ch: 0, cc: 1, value: 0.5 - 0.5 * (k as f32 * 0.126).cos() })));
    } else {
        all.extend([on(0.0, 60), off(2.9, 60), on(3.0, 55), off(3.6, 55)]);
    }
    rig.play(&all, 4.0, None)
}

#[test]
fn every_sound_has_its_level_and_its_own_face() {
    let presets = (SPEC.presets)();
    assert!(presets.len() >= 50, "{}", presets.len());
    let results: Vec<_> = std::thread::scope(|s| {
        let all: Vec<_> = (0..6)
            .map(|t| {
                let presets = &presets;
                s.spawn(move || {
                    let mine = presets.iter().enumerate().filter(|(i, _)| i % 6 == t);
                    mine.map(|(i, p)| {
                        let s = listen(p);
                        let (level, at) = loudest(&s, 0.4);
                        (i, p.name.clone(), level, at, decibels(s.peak()), look(&s))
                    })
                    .collect::<Vec<_>>()
                })
            })
            .collect();
        let mut out: Vec<_> = all.into_iter().flat_map(|h| h.join().unwrap()).collect();
        out.sort_by_key(|x| x.0);
        out
    });
    let mut faults = Vec::new();
    for (_, name, level, at, peak, _) in &results {
        println!("{level:6.1} dB at {at:5.2} s, peak {peak:5.1}  {name}");
        if !(-18.5..=-8.5).contains(level) || *peak > 0.0 {
            faults.push(format!("{name}: {level:.1} dB, peak {peak:.1}"));
        }
    }
    for i in 0..results.len() {
        for j in 0..i {
            let d = apart(&results[i].5, &results[j].5);
            if d < 1.5 {
                faults.push(format!("{} and {} differ by {d:.2} dB only", results[i].1, results[j].1));
            }
        }
    }
    assert!(faults.is_empty(), "\n  {}", faults.join("\n  "));
}

#[test]
#[ignore = "writes files for a listener"]
fn writes_the_words() {
    let Ok(to) = std::env::var("WORDS") else { return };
    let mut l = vec![0f32; RATE as usize / 2];
    for kind in 0..9 {
        let mut rig = bare(&[(RECORD, kind as f32), (KEY_MODE, 2.0)]);
        rig.play(&[], 0.05, None);
        l.extend(rig.play(&[on(0.0, 60)], 1.5, None).l);
    }
    let mut out = Vec::new();
    let n = l.len() as u32 * 2;
    out.extend(b"RIFF");
    out.extend((36 + n).to_le_bytes());
    out.extend(b"WAVEfmt ");
    out.extend(16u32.to_le_bytes());
    out.extend([1u16, 1].iter().flat_map(|x| x.to_le_bytes()));
    out.extend([48_000u32, 96_000].iter().flat_map(|x| x.to_le_bytes()));
    out.extend([2u16, 16].iter().flat_map(|x| x.to_le_bytes()));
    out.extend(b"data");
    out.extend(n.to_le_bytes());
    out.extend(l.iter().flat_map(|x| ((x * 28_000.0) as i16).to_le_bytes()));
    std::fs::write(to, out).unwrap();
}

/// The hand on the mouse, without a window on the screen.
#[test]
fn the_platter_and_the_strip_follow_the_mouse() {
    use wright_core::face::Pos2;
    use wright_core::harness::Loose;
    use wright_core::offscreen::Offscreen;
    use wright_core::ui::{HEAD, Window, fonts};
    let mut r = bare(&[]);
    r.play(&[], 0.05, None);
    let defs = r.run.defs.clone();
    let mut link = Loose::new(&defs);
    link.0[SCRATCH as usize] = 1.0;
    let mut window = Window::new(&SPEC, r.shared.clone(), defs);
    let mut off = Offscreen::new(Window::size(&SPEC), 1.0);
    off.ctx.set_fonts(fonts());
    let probe = |k: usize| r.shared.probe[k].get();
    let mut drag = |points: &[(f32, f32)]| {
        let at = |p: (f32, f32)| Pos2::new(p.0, HEAD + p.1);
        let button = |p, pressed| egui::Event::PointerButton {
            pos: at(p),
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::default(),
        };
        let mut frame = |events: Vec<egui::Event>| {
            off.frame(0.02, events, |ui| window.show(ui, &mut link));
        };
        frame(vec![egui::Event::PointerMoved(at(points[0]))]);
        frame(vec![button(points[0], true)]);
        for p in points {
            frame(vec![egui::Event::PointerMoved(at(*p))]);
        }
        let seen = (probe(cell::HELD), probe(cell::TAKEN));
        frame(vec![button(points[points.len() - 1], false)]);
        frame(Vec::new());
        assert_eq!(probe(cell::HELD), 0.0);
        seen
    };
    // Half a turn clockwise is half a turn of a record that needs 1.8 seconds, and back again.
    let round = |way: f32| -> Vec<(f32, f32)> {
        let place = |k: i32| (way * k as f32 / 40.0 * std::f32::consts::PI).sin_cos();
        (0..=40).map(place).map(|(s, c)| (325.0 + 120.0 * c, 186.0 + 98.0 * s)).collect()
    };
    let (held, taken) = drag(&round(1.0));
    assert!(held == 1.0 && (0.75..1.05).contains(&taken), "clockwise: {held}, {taken}");
    let (_, taken) = drag(&round(-1.0));
    assert!((-1.05..-0.75).contains(&taken), "back: {taken}");
    // A line and a cut into the own scratch.
    drag(&[(192.0, 430.0), (260.0, 450.0), (345.0, 484.0)]);
    let hand = r.shared.array("hand").expect("a line was drawn");
    assert!(hand[8] > 0.85 && hand[16] < 0.15, "{hand:?}");
    drag(&[(60.0, 500.0), (150.0, 500.0)]);
    let cuts = r.shared.array("fader").expect("a cut was drawn");
    assert!(cuts[2] < 0.5 && cuts[4] < 0.5, "{cuts:?}");
}
