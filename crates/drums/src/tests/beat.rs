use crate::beat::steps::{self, ACCENTS, Hit, LANE_LEN, LEN, PADS, SIZE, SONG, STEPS, Set, Step, Steps, TABLES};
use crate::beat::voice::{self, MODELS, Voice};
use crate::beat::{self, K, P, pad};
use wright_core::Event;
use wright_core::Shared;
use wright_core::harness::{Rig, Sound, check};

const RATE: f32 = 48_000.0;

fn on(key: u8, vel: f32) -> Event {
    Event::On { key, ch: 0, vel }
}

fn power(x: &[f64]) -> f64 {
    10.0 * (x.iter().map(|x| x * x).sum::<f64>() / x.len().max(1) as f64 + 1e-14).log10()
}

fn part(s: &Sound, from: f32, to: f32) -> Vec<f64> {
    let m = s.mono();
    let at = |t: f32| ((t * RATE) as usize).min(m.len());
    m[at(from)..at(to)].to_vec()
}

fn strongest(x: &[f64], lo: f64, hi: f64) -> f64 {
    let mut best = (0.0, f64::MIN);
    let mut f = lo;
    while f < hi {
        let l = wright_dsp::spectrum::tone_level(x, f, RATE as f64);
        if l > best.1 {
            best = (f, l);
        }
        f *= 1.003;
    }
    best.0
}

/// No drift, room, echo, press or heat: the bare pad.
fn bare() -> Rig {
    let mut r = Rig::new(&beat::SPEC, RATE).with(P::DRIFT, 0.0).with(P::PRESS, 0.0).with(P::HEAT, 0.0).with(P::DUCK, 0.0);
    for p in 0..PADS {
        r = r.with(pad(p, K::ECHO), 0.0).with(pad(p, K::ROOM), 0.0);
    }
    r
}

fn plain() -> Set {
    Set {
        pattern: 0,
        order: 0,
        chain: 2,
        step: 0.25,
        swing: 0.5,
        accent: 0.0,
        human: 0.0,
        fill: false,
        fill_every: 0,
        when: 0,
        same: false,
        tempo: 120.0,
    }
}

/// All hits of a stretch, asked for in small pieces as the sound does it.
fn hits(tables: &[(&str, Vec<f32>)], s: &Set, from: f64, to: f64) -> Vec<Hit> {
    let shared = Shared::new(1);
    for (name, t) in tables {
        shared.set_array(name, t.clone());
    }
    let mut m = Steps::new();
    m.learn(&shared);
    m.now = s.pattern;
    let mut all = Vec::new();
    let mut at = from;
    let mut jump = true;
    while at < to {
        let end = (at + 0.0013).min(to);
        let mut out = [Hit::default(); 40];
        let n = m.play(s, at, end, jump, &mut out);
        all.extend_from_slice(&out[..n]);
        at = end;
        jump = false;
    }
    all.sort_by(|a, b| a.beat.total_cmp(&b.beat));
    all
}

fn lane(pad: usize, text: &str) -> Vec<f32> {
    let mut t = vec![0.0; SIZE];
    steps::write(&mut t, pad, text);
    t
}

fn times(h: &[Hit]) -> Vec<f64> {
    h.iter().map(|h| (h.beat * 1000.0).round() / 1000.0).collect()
}

#[test]
fn passes_the_common_checks() {
    check(&beat::SPEC);
}

#[test]
fn a_step_keeps_everything() {
    for vel in [1u8, 64, 127] {
        for cond in 0..16 {
            for repeat in 1..=8 {
                for micro in -8..8 {
                    for pitch in [-24i8, -7, 0, 5, 24] {
                        let s = Step { vel, cond, repeat, micro, pitch };
                        assert_eq!(Step::read(s.pack()), s);
                    }
                }
            }
        }
    }
    for a in -16..16i8 {
        let s = [a, -a.max(-15), a / 2, 3];
        assert_eq!(steps::read_shift(steps::pack_shift(s)), s);
    }
    assert_eq!(Step::plain(100).pack(), 100.0);
}

#[test]
fn steps_sound_where_they_are_drawn() {
    let t = lane(0, "x...x...x...x...");
    let h = hits(&[(TABLES[0], t.clone())], &plain(), 0.0, 8.0);
    assert_eq!(times(&h), [0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0]);
    // The place comes from the beat: a start in the middle changes nothing.
    let h = hits(&[(TABLES[0], t)], &plain(), 5.5, 8.0);
    assert_eq!(times(&h), [6.0, 7.0]);
}

#[test]
fn swing_timing_and_repeats() {
    let t = lane(0, "xxxx............");
    let h = hits(&[(TABLES[0], t)], &Set { swing: 0.75, ..plain() }, 0.0, 4.0);
    assert_eq!(times(&h), [0.0, 0.375, 0.5, 0.875]);
    let mut t = lane(0, "....x...4.......");
    t[4] = Step { micro: -8, ..Step::plain(100) }.pack();
    let h = hits(&[(TABLES[0], t)], &plain(), 0.0, 4.0);
    assert_eq!(times(&h), [0.875, 2.0, 2.063, 2.125, 2.188]);
    assert!(h[1].vel > h[4].vel, "repeats get softer");
}

#[test]
fn conditions_and_chances() {
    let mut t = lane(0, "xxxxxx..........");
    for (i, cond) in [8, 9, 10, 13, 14, 15].into_iter().enumerate() {
        t[i] = Step { cond, ..Step::plain(100) }.pack();
    }
    let bars = |s: &Set| -> Vec<Vec<usize>> {
        let h = hits(&[(TABLES[0], t.clone())], s, 0.0, 16.0);
        (0..4)
            .map(|b| h.iter().filter(|h| (h.beat / 4.0) as usize == b).map(|h| ((h.beat % 4.0) * 4.0).round() as usize).collect())
            .collect()
    };
    assert_eq!(bars(&plain()), [vec![0, 2, 5], vec![1, 5], vec![0, 5], vec![1, 3, 5]]);
    assert_eq!(bars(&Set { fill_every: 4, ..plain() })[3], [1, 3, 4]);
    // Half of the steps, and always the same half if that is wanted.
    let mut t = lane(0, "xxxxxxxxxxxxxxxx");
    (0..16).for_each(|i| t[i] = Step { cond: 4, ..Step::plain(100) }.pack());
    let n = hits(&[(TABLES[0], t.clone())], &plain(), 0.0, 256.0).len();
    assert!((400..624).contains(&n), "{n} of 1024");
    let same = hits(&[(TABLES[0], t)], &Set { same: true, ..plain() }, 0.0, 8.0);
    let (a, b): (Vec<&Hit>, Vec<&Hit>) = same.iter().partition(|h| h.beat < 4.0);
    assert_eq!(a.iter().map(|h| h.beat).collect::<Vec<_>>(), b.iter().map(|h| h.beat - 4.0).collect::<Vec<_>>());
}

#[test]
fn lanes_have_their_own_length() {
    let mut t = lane(0, "x..............");
    steps::write(&mut t, 1, "x..");
    t[LANE_LEN + 1] = 3.0;
    let h = hits(&[(TABLES[0], t)], &plain(), 0.0, 4.0);
    let of = |p: usize| times(&h.iter().copied().filter(|h| h.pad == p).collect::<Vec<_>>());
    assert_eq!(of(0), [0.0]);
    assert_eq!(of(1), [0.0, 0.75, 1.5, 2.25, 3.0, 3.75]);
}

#[test]
fn chains_and_songs() {
    let (a, b) = (lane(0, "x..............."), lane(1, "x..............."));
    let order = |s: &Set, song: Vec<f32>| {
        hits(&[(TABLES[0], a.clone()), (TABLES[1], b.clone()), (SONG, song)], s, 0.0, 24.0).iter().map(|h| h.pad).collect::<Vec<_>>()
    };
    assert_eq!(order(&Set { order: 1, ..plain() }, vec![]), [0, 1, 0, 1, 0, 1]);
    // Three times A, once B, then from the start.
    assert_eq!(order(&Set { order: 2, ..plain() }, vec![1.0, 3.0, 2.0, 1.0]), [0, 0, 0, 1, 0, 0]);
    // An empty song plays the pattern.
    assert_eq!(order(&Set { order: 2, ..plain() }, vec![]), [0; 6]);
}

#[test]
fn hits_are_spread_evenly() {
    let text = |h, n, t| steps::euclid(h, n, t).iter().map(|x| if *x { 'x' } else { '.' }).collect::<String>();
    assert_eq!(text(3, 8, 0), "x..x..x.");
    assert_eq!(text(4, 16, 0), "x...x...x...x...");
    assert_eq!(text(4, 16, 1), ".x...x...x...x..");
    assert_eq!(steps::euclid(7, 16, 3).iter().filter(|x| **x).count(), 7);
    assert!(text(0, 8, 0).chars().all(|c| c == '.') && text(9, 8, 0) == "xxxxxxxx");
}

#[test]
fn inventions_keep_to_the_style() {
    for (k, s) in steps::STYLES.iter().enumerate() {
        let t = steps::invent(k, 0, 0.5, 11, 16);
        for (i, c) in s.1[0].bytes().enumerate() {
            assert!(c != b'9' || t[i] > 0.0, "{} must have its kick at {i}", s.0);
            assert!(c != b'0' || t[i] == 0.0, "{} must not have a kick at {i}", s.0);
        }
    }
    let mut t = lane(0, "x...x...x...x...");
    t[LEN] = 16.0;
    steps::write(&mut t, 6, "x.x.x.x.x.x.x.x.");
    let before = t.clone();
    steps::vary(&mut t, 1.0, 5);
    assert!(t != before && (0..4).all(|i| t[i * 4] > 0.0));
}

#[test]
fn every_model_sounds_and_ends() {
    let mut text = String::new();
    let mut bad = false;
    for (k, m) in MODELS.iter().enumerate() {
        let mut v = Voice::new(RATE, 3);
        v.start(&voice::Set { model: k, tune: 0.0, decay: 0.4, punch: 0.4, colour: 0.4, noise: 0.3, bend: 0.4, fade: 0.0, vel: 1.0 }, 0);
        let mut x = vec![0f32; (RATE * 8.0) as usize];
        for b in x.chunks_mut(32) {
            v.process(b);
        }
        let peak = x.iter().fold(0f32, |m, x| m.max(x.abs()));
        let sum = x.iter().map(|x| x * x).sum::<f32>() / RATE;
        // Time until a fall by 40 dB, measured on 5 ms pieces.
        let pieces: Vec<f32> = x.chunks(240).map(|c| c.iter().fold(0f32, |m, x| m.max(x.abs()))).collect();
        let last = pieces.iter().rposition(|p| *p > peak * 0.01).unwrap_or(0) as f32 * 0.005;
        let t60 = m.time.0 * (m.time.1 / m.time.0).powf(0.4);
        text += &format!(
            "{:14} peak {peak:.2}  energy {:6.1} dB  -40 dB after {:.0} ms, set {:.0} ms\n",
            m.name,
            10.0 * sum.log10(),
            last * 1000.0,
            t60 * 1000.0
        );
        bad |= !(0.3..=1.25).contains(&peak) || last > t60 * 1.3 + 0.12 || last < t60 * 0.2 || v.alive || x.iter().any(|x| !x.is_finite());
    }
    println!("{text}");
    assert!(!bad, "{text}");
}

#[test]
fn a_kick_stays_in_tune() {
    for tune in [-5.0, 0.0, 7.0] {
        let mut r =
            bare().with(pad(0, K::MODEL), voice::DEEP).with(pad(0, K::TUNE), tune).with(pad(0, K::DECAY), 0.8).with(pad(0, K::COLOR), 0.0);
        let want = MODELS[0].base as f64 * (tune as f64 / 12.0).exp2();
        let got = strongest(&part(&r.play(&[(0.0, on(36, 0.9))], 1.5, None), 0.3, 1.2), want * 0.8, want * 1.25);
        assert!((got / want - 1.0).abs() < 0.015, "tuned {tune}: {got} instead of {want}");
    }
    // One pad on the whole keyboard: an octave higher is twice the pitch.
    let play = |key| {
        let mut r = bare().with(P::KEYS, 1.0).with(P::PLAYED, 0.0).with(pad(0, K::DECAY), 0.8).with(pad(0, K::COLOR), 0.0);
        strongest(&part(&r.play(&[(0.0, on(key, 0.9))], 1.2, None), 0.3, 1.0), 40.0, 120.0)
    };
    assert!((play(72) / play(60) - 2.0).abs() < 0.03);
}

#[test]
fn a_closed_hat_ends_an_open_one() {
    let run = |choke: f32| {
        let mut r =
            bare().with(pad(6, K::CHOKE), choke).with(pad(10, K::CHOKE), choke).with(pad(10, K::DECAY), 0.9).with(pad(6, K::DECAY), 0.0);
        power(&part(&r.play(&[(0.0, on(46, 0.9)), (0.2, on(42, 0.9))], 0.8, None), 0.32, 0.5))
    };
    assert!(run(1.0) < run(0.0) - 30.0, "{} {}", run(1.0), run(0.0));
}

#[test]
fn the_kick_ducks_the_rest() {
    let run = |duck: f32| {
        let mut r = bare()
            .with(P::DUCK, duck)
            .with(P::DUCK_TIME, 0.3)
            .with(pad(0, K::LEVEL), -36.0)
            .with(pad(0, K::MODEL), voice::RIM)
            .with(pad(0, K::DECAY), 0.0)
            .with(pad(13, K::DECAY), 0.8);
        // The pad that ducks is short and over when the other one is measured.
        power(&part(&r.play(&[(0.0, on(49, 0.9)), (0.3, on(36, 1.0))], 1.0, None), 0.322, 0.352))
    };
    assert!(run(1.0) < run(0.0) - 12.0, "{} {}", run(1.0), run(0.0));
}

#[test]
fn the_second_kit_is_reached() {
    let mut r = bare().with(pad(0, K::MODEL), voice::DEEP).with(pad(0, K::DECAY), 0.8);
    let mut other: Vec<f32> = (beat::OWN..beat::ALL_DEFS.len()).map(|i| beat::ALL_DEFS[i].default()).collect();
    other[K::TUNE as usize] = 12.0;
    other[K::DECAY as usize] = 0.8;
    r.run.ctx.shared.set_array(beat::OTHER, other);
    let mut pitch = |m: f32| {
        r = std::mem::replace(&mut r, Rig::new(&beat::SPEC, RATE)).with(P::MORPH, m);
        strongest(&part(&r.play(&[(0.0, on(36, 0.9))], 1.2, None), 0.3, 1.0), 40.0, 120.0)
    };
    let (a, half, b) = (pitch(0.0), pitch(0.5), pitch(1.0));
    assert!((b / a - 2.0).abs() < 0.03 && (half / a - 1.414).abs() < 0.03, "{a} {half} {b}");
}

#[test]
fn the_machine_follows_the_host_and_sends_its_notes() {
    let mut r = bare().with(P::RUNS, 1.0).with(P::HUMAN, 0.0);
    let mut t = lane(0, "x...x...x...x...");
    steps::write(&mut t, 11, "..x.............");
    steps::melody(&mut t, 11, &[5]);
    r.run.ctx.shared.set_array(TABLES[0], t);
    r.run.ctx.tempo = 120.0;
    r.run.ctx.playing = false;
    assert!(r.play(&[], 0.5, None).peak() < 1e-4, "the host stands still");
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
    let of = |k: u8| notes.iter().filter(|n| n.0 == k).map(|n| n.1).collect::<Vec<_>>();
    let near = |a: &[f32], b: &[f32]| a.len() == b.len() && a.iter().zip(b).all(|(a, b)| (a - b).abs() < 0.002);
    assert!(near(&of(36), &[0.0, 0.5, 1.0, 1.5]), "{:?}", of(36));
    // The pitch of a step is in the note that is sent.
    assert!(near(&of(52), &[0.25]), "{notes:?}");
}

#[test]
fn accents_are_louder() {
    let mut t = lane(0, "x...x...........");
    t[ACCENTS * STEPS + 4] = Step::plain(100).pack();
    let h = hits(&[(TABLES[0], t)], &Set { accent: 1.0, ..plain() }, 0.0, 4.0);
    assert!(h[1].accent && !h[0].accent && h[1].vel > h[0].vel * 1.4);
}

#[test]
fn all_beats_have_a_kick_and_two_parts() {
    for p in (beat::SPEC.presets)() {
        let (a, b) = (&p.arrays[TABLES[0]], &p.arrays[TABLES[1]]);
        assert!(a != b, "{}", p.name);
        assert!(a[..STEPS].iter().any(|x| *x > 0.0), "{}", p.name);
    }
}
