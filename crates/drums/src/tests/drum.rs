use crate::drum::{self, P, S, T, channel, map, piece, pieces::*};
use wright_core::Event;
use wright_core::harness::{Rig, Sound, check};

const RATE: f32 = 48_000.0;

/// The kit without room, bleed, press or tape: only the piece itself.
fn dry() -> Rig {
    let mut r =
        Rig::new(&drum::SPEC, RATE).with(P::BLEED, 0.0).with(P::PRESS, 0.0).with(P::HEAT, 0.0).with(P::BUZZ, 0.0).with(P::HUMAN, 0.0);
    r = r.with(channel(drum::FAR, S::MUTE), 1.0);
    r
}

fn part(s: &Sound, from: f32, to: f32) -> Vec<f32> {
    let m = s.mono();
    let at = |t: f32| ((t * RATE) as usize).min(m.len());
    m[at(from)..at(to)].iter().map(|x| *x as f32).collect()
}

fn power(x: &[f32]) -> f32 {
    10.0 * (x.iter().map(|x| x * x).sum::<f32>() / x.len().max(1) as f32 + 1e-14).log10()
}

/// Power of everything above some frequency, with a simple steep filter.
fn above(x: &[f32], hz: f32) -> f32 {
    let mut p = [wright_dsp::Pole::default(); 4];
    let c = wright_dsp::corner(hz, RATE);
    let y: Vec<f32> = x.iter().map(|x| p.iter_mut().fold(*x, |x, p| p.high(x, c))).collect();
    power(&y)
}

/// Strongest frequency between two limits.
fn strongest(x: &[f32], lo: f32, hi: f32) -> f32 {
    let data: Vec<f64> = x.iter().map(|x| *x as f64).collect();
    let mut best = (0.0, f64::MIN);
    let mut f = lo;
    while f < hi {
        let l = wright_dsp::spectrum::tone_level(&data, f as f64, RATE as f64);
        if l > best.1 {
            best = (f, l);
        }
        f *= 1.004;
    }
    best.0
}

#[test]
fn passes_the_common_checks() {
    check(&drum::SPEC);
}

#[test]
fn heads_sound_as_high_as_the_window_says() {
    for (p, key) in [(KICK, 36), (TOM, 48), (TOM + 1, 47), (TOM + 2, 43), (TOM + 3, 41)] {
        for tune in [-5.0, 0.0, 5.0] {
            let mut r = dry().with(piece(p, T::TUNE), tune).with(piece(p, T::BEND), 0.0);
            let s = r.note(key, 0.7, 0.1, 1.0);
            let build: Build = std::array::from_fn(|k| if k == 1 { tune } else { drum::ALL_DEFS[piece(p, T::LEVEL) + k].default() });
            let want = Drum::pitch(p, &build);
            let got = strongest(&part(&s, 0.08, 0.6), want * 0.8, want * 1.25);
            assert!((got / want - 1.0).abs() < 0.03, "piece {p} tuned {tune}: {got} instead of {want}");
        }
    }
}

#[test]
fn a_hard_blow_starts_higher() {
    let mut r = dry().with(piece(TOM + 3, T::BEND), 1.0);
    let s = r.note(41, 1.0, 0.1, 1.5);
    let early = strongest(&part(&s, 0.01, 0.09), 55.0, 120.0);
    let late = strongest(&part(&s, 0.7, 1.3), 55.0, 120.0);
    assert!(early > late * 1.04, "{early} {late}");
}

#[test]
fn a_crash_opens_up_after_the_blow() {
    // The energy climbs from the slow modes to the fast ones, so the top has to come later than
    // the blow, and it must be gone long before the low part.
    let mut r = dry();
    let s = r.note(49, 1.0, 0.1, 4.0);
    let first = above(&part(&s, 0.0, 0.004), 3000.0);
    let then = above(&part(&s, 0.015, 0.060), 3000.0);
    assert!(then > first - 6.0, "the top does not build up: {first} {then}");
    let top = above(&part(&s, 0.02, 0.1), 5000.0) - above(&part(&s, 1.5, 2.0), 5000.0);
    let all = power(&part(&s, 0.02, 0.1)) - power(&part(&s, 1.5, 2.0));
    assert!(top > all + 6.0, "the top must fall faster: {top} {all}");
}

#[test]
fn the_pedal_opens_and_closes_the_hats() {
    let mut last = f32::MIN;
    for closed in [1.0, 0.6, 0.3, 0.0] {
        let mut r = dry();
        let s = r.play(&[(0.0, Event::Cc { ch: 0, cc: 4, value: closed }), (0.05, Event::On { key: 42, ch: 0, vel: 0.8 })], 1.5, None);
        let tail = power(&part(&s, 0.45, 0.8));
        assert!(tail > last + 1.0, "pedal at {closed}: {tail} after {last}");
        last = tail;
    }
    // Stepping on it ends an open one.
    let ring = |shut: bool| {
        let mut e = vec![(0.0, Event::On { key: 46, ch: 0, vel: 0.9 })];
        if shut {
            e.push((0.3, Event::On { key: 44, ch: 0, vel: 0.5 }));
        }
        power(&part(&dry().play(&e, 1.5, None), 0.9, 1.3))
    };
    assert!(ring(true) < ring(false) - 20.0);
}

#[test]
fn a_hand_stops_a_cymbal() {
    let hit = (0.0, Event::On { key: 49, ch: 0, vel: 0.9 });
    let free = dry().play(&[hit], 2.0, None);
    let held = dry().play(&[hit, (0.4, Event::KeyPressure { key: 49, ch: 0, value: 1.0 })], 2.0, None);
    let (a, b) = (power(&part(&free, 1.2, 1.6)), power(&part(&held, 1.2, 1.6)));
    assert!(b < a - 25.0, "{a} {b}");
}

#[test]
fn toms_shake_the_snare_wires() {
    let run = |buzz: f32| {
        let mut r = dry().with(P::BUZZ, buzz).with(channel(2, S::SOLO), 1.0);
        power(&part(&r.note(41, 1.0, 0.1, 0.6), 0.0, 0.4))
    };
    let (off, on) = (run(0.0), run(1.0));
    assert!(on > off + 20.0 && on > -75.0, "{off} {on}");
}

#[test]
fn two_blows_are_never_the_same() {
    let s = Rig::new(&drum::SPEC, RATE).play(
        &[(0.0, Event::On { key: 38, ch: 0, vel: 0.7 }), (1.0, Event::On { key: 38, ch: 0, vel: 0.7 })],
        2.0,
        None,
    );
    let (a, b) = (part(&s, 0.0, 0.2), part(&s, 1.0, 1.2));
    let apart: Vec<f32> = a.iter().zip(&b).map(|(a, b)| a - b).collect();
    assert!(power(&apart) > power(&a) - 25.0);
    assert!((power(&a) - power(&b)).abs() < 3.0, "but they are about as loud: {} {}", power(&a), power(&b));
}

#[test]
fn every_key_plays_something() {
    for electronic in [false, true] {
        for key in 0..=127u8 {
            assert!(map(key, electronic).piece < PIECES);
        }
        for (key, p) in [(36, KICK), (38, SNARE), (42, HAT), (46, HAT), (49, CRASH), (51, RIDE), (48, TOM), (41, TOM + 3), (43, TOM + 2)] {
            assert_eq!(map(key, electronic).piece, p, "{key}");
        }
    }
}

#[test]
fn the_groove_follows_the_host_and_sends_its_notes() {
    let mut r = Rig::new(&drum::SPEC, RATE).with(P::RUNS, 1.0).with(P::GROOVE, 0.0).with(P::LOOSE, 0.0);
    r.run.ctx.tempo = 120.0;
    // The host stands still: nothing sounds.
    r.run.ctx.playing = false;
    assert!(r.play(&[], 0.5, None).peak() < 1e-4);
    r.run.ctx.playing = true;
    r.run.ctx.beat = 0.0;
    let mut notes = Vec::new();
    let (mut l, mut rr) = (vec![0f32; 480], vec![0f32; 480]);
    for block in 0..200 {
        l.fill(0.0);
        rr.fill(0.0);
        r.run.process(&mut l, &mut rr, None, &mut Vec::new());
        for (at, e) in &r.run.ctx.out {
            if let Event::On { key, .. } = e {
                notes.push((*key, (block * 480 + *at as usize) as f32 / RATE));
            }
        }
    }
    // Two seconds are one bar at 120: kick on one and three, snare on two and four.
    let of = |k: u8| notes.iter().filter(|n| n.0 == k).map(|n| n.1).collect::<Vec<_>>();
    let near = |a: &[f32], b: &[f32]| a.len() == b.len() && a.iter().zip(b).all(|(a, b)| (a - b).abs() < 0.002);
    assert!(near(&of(36), &[0.0, 1.0]), "{:?}", of(36));
    assert!(near(&of(38), &[0.5, 1.5]), "{:?}", of(38));
    assert_eq!(of(42).len(), 8);
}

#[test]
fn an_own_groove_is_played() {
    let mut r = Rig::new(&drum::SPEC, RATE).with(P::RUNS, 2.0).with(P::GROOVE, drum::grooves::OWN as f32);
    let mut t = vec![0.0; drum::grooves::ROWS.len() * drum::grooves::STEPS];
    t[4] = 1.0;
    r.run.ctx.shared.set_array("groove", t);
    r.run.ctx.tempo = 120.0;
    let s = r.play(&[], 1.0, None);
    assert!(power(&part(&s, 0.0, 0.4)) < -90.0 && power(&part(&s, 0.5, 0.7)) > -50.0);
}
