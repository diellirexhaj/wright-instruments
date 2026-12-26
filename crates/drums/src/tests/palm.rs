use crate::palm::grooves::{self, GROOVES, LANES, LEN, STEPS, TABLES, UNIT};
use crate::palm::hands::{self, KINDS, STROKES};
use crate::palm::{self, K, P, at_key, key_of, place};
use wright_core::Event;
use wright_core::harness::{Rig, Sound, check};

const RATE: f32 = 48_000.0;
const FIRST: usize = 0;

fn part(s: &Sound, from: f32, to: f32) -> Vec<f64> {
    let m = s.mono();
    let at = |t: f32| ((t * RATE) as usize).min(m.len());
    m[at(from)..at(to)].to_vec()
}

fn power(x: &[f64]) -> f64 {
    10.0 * (x.iter().map(|x| x * x).sum::<f64>() / x.len().max(1) as f64 + 1e-14).log10()
}

fn strongest(x: &[f64], lo: f64, hi: f64) -> f64 {
    let mut best = (0.0, f64::MIN);
    let mut f = lo;
    while f < hi {
        let l = wright_dsp::spectrum::tone_level(x, f, RATE as f64);
        if l > best.1 {
            best = (f, l);
        }
        f *= 1.004;
    }
    best.0
}

/// Seconds until the sound has fallen by 60 dB, from its fall between two moments.
fn fall(s: &Sound, a: f32, b: f32) -> f64 {
    let (x, y) = (power(&part(s, a, a + 0.03)), power(&part(s, b, b + 0.03)));
    60.0 * (b - a) as f64 / (x - y).max(0.01)
}

/// One instrument alone, without anything behind it and without chance.
fn alone(kind: f32) -> Rig {
    Rig::new(&palm::SPEC, RATE)
        .with(P::RUNS, 0.0)
        .with(P::HANDS, 0.0)
        .with(P::PRESS, 0.0)
        .with(P::HEAT, 0.0)
        .with(P::HUMAN, 0.0)
        .with(P::GHOST, 0.0)
        .with(place(FIRST, K::KIND), kind)
        .with(place(FIRST, K::SIDE), 0.0)
        .with(place(FIRST, K::GAIN), 0.0)
}

fn stroke(kind: f32, stroke: usize) -> Sound {
    alone(kind).note(key_of(FIRST, stroke), 0.8, 0.1, 1.5)
}

#[test]
fn passes_the_common_checks() {
    check(&palm::SPEC);
}

#[test]
fn every_stroke_of_every_instrument_sounds_and_ends() {
    let mut bad = Vec::new();
    for (k, kind) in KINDS.iter().enumerate() {
        for s in 0..STROKES {
            let x = alone(k as f32).note(key_of(FIRST, s), 0.9, 0.1, 6.0);
            let (peak, end) = (x.peak(), power(&part(&x, 5.5, 6.0)));
            if !(0.02..1.25).contains(&peak) || end > -75.0 {
                bad.push(format!("{} {}: peak {peak:.3}, {end:.0} dB after 5.5 s", kind.name, kind.strokes[s].name));
            }
        }
    }
    assert!(bad.is_empty(), "\n{}", bad.join("\n"));
}

/// The open stroke sounds where the table of the instruments says, which are pitches that real
/// ones are tuned to, and rings about as long.
#[test]
fn drums_are_tuned_like_real_ones() {
    let mut bad = Vec::new();
    for (kind, lo, hi, short, long) in [
        (hands::CONGA, 175.0, 225.0, 0.4, 1.3),
        (hands::BONGO, 340.0, 450.0, 0.15, 0.6),
        (hands::DJEMBE, 280.0, 380.0, 0.2, 0.7),
        (hands::GOBLET, 350.0, 480.0, 0.15, 0.6),
        (hands::FRAME, 70.0, 100.0, 0.5, 2.0),
        (hands::LOW, 50.0, 75.0, 0.4, 1.6),
        (hands::BAYAN, 80.0, 120.0, 0.5, 2.0),
    ] {
        let s = stroke(kind, 0);
        let hz = strongest(&part(&s, 0.03, 0.35), 40.0, 700.0);
        let t = fall(&s, 0.05, 0.05 + 0.25 * short + 0.05);
        if !(lo..hi).contains(&hz) || !(short..long).contains(&(t as f32)) {
            bad.push(format!("{}: {hz:.0} Hz ({lo} to {hi}), {t:.2} s ({short} to {long})", KINDS[kind as usize].name));
        }
    }
    assert!(bad.is_empty(), "\n{}", bad.join("\n"));
}

/// What makes the five strokes of a hand drum: the slap is brighter than the open tone, the bass
/// is lower, the mute is shorter and the tip is softer.
#[test]
fn strokes_differ_as_hands_do() {
    let mut bad = Vec::new();
    for kind in [hands::CONGA, hands::DJEMBE, hands::GOBLET, hands::CAJON] {
        let name = KINDS[kind as usize].name;
        let [open, slap, bass, mute, tip] = std::array::from_fn(|s| stroke(kind, s));
        let bright = |s: &Sound| s.brightness();
        if bright(&slap) < 1.25 * bright(&open) {
            bad.push(format!("{name}: slap {:.0} Hz, open {:.0} Hz", bright(&slap), bright(&open)));
        }
        let (low, high) = (strongest(&part(&bass, 0.02, 0.3), 40.0, 700.0), strongest(&part(&open, 0.02, 0.3), 40.0, 700.0));
        if low > 0.65 * high {
            bad.push(format!("{name}: bass at {low:.0} Hz, open at {high:.0} Hz"));
        }
        let left = |s: &Sound| power(&part(s, 0.10, 0.2)) - power(&part(s, 0.0, 0.05));
        if kind != hands::CAJON && left(&mute) > left(&open) - 8.0 {
            bad.push(format!("{name}: mute {:.0} dB later, open {:.0} dB", left(&mute), left(&open)));
        }
        if tip.rms() > 0.6 * open.rms() {
            bad.push(format!("{name}: tip {:.4}, open {:.4}", tip.rms(), open.rms()));
        }
    }
    assert!(bad.is_empty(), "\n{}", bad.join("\n"));
}

/// The loaded skin of the small tabla has partials in whole steps, and the bass one bends upwards
/// when the hand presses.
#[test]
fn a_tabla_is_in_tune_and_its_bass_slides() {
    let s = stroke(hands::TABLA, 0);
    let x = part(&s, 0.03, 0.4);
    let hz = strongest(&x, 250.0, 340.0);
    for k in 2..5 {
        let h = strongest(&x, hz * (k as f64 - 0.2), hz * (k as f64 + 0.2));
        assert!((h / hz / k as f64 - 1.0).abs() < 0.02, "partial {k}: {h:.1} Hz over {hz:.1} Hz");
    }
    let s = stroke(hands::BAYAN, 1);
    let (early, late) = (strongest(&part(&s, 0.0, 0.08), 60.0, 220.0), strongest(&part(&s, 0.4, 0.6), 60.0, 220.0));
    assert!(late > 1.2 * early, "{early:.0} Hz, then {late:.0} Hz");
}

#[test]
fn seeds_and_metal_are_high() {
    for (kind, lo, hi) in [
        (hands::SHAKER, 4000.0, 10_000.0),
        (hands::TAMBOURINE, 5000.0, 12_000.0),
        (hands::CLAVES, 2000.0, 4500.0),
        (hands::TRIANGLE, 3000.0, 10_000.0),
    ] {
        let b = stroke(kind, 0).brightness();
        assert!((lo..hi).contains(&b), "{}: {b:.0} Hz", KINDS[kind as usize].name);
    }
    // The triangle rings, and the closed one does not.
    let (open, closed) = (stroke(hands::TRIANGLE, 0), stroke(hands::TRIANGLE, 3));
    assert!(power(&part(&open, 0.8, 1.0)) > power(&part(&closed, 0.8, 1.0)) + 30.0);
}

#[test]
fn keys_and_strokes_belong_together() {
    for lane in 0..LANES {
        for s in 0..STROKES {
            assert_eq!(at_key(key_of(lane, s)), (lane, s));
        }
    }
    // Every key plays something, also far from the forty.
    assert_eq!(at_key(76), (0, 0));
    assert_eq!(at_key(35), (LANES - 1, STROKES - 1));
}

#[test]
fn no_two_strokes_are_the_same_and_the_knob_decides() {
    let two = |x: f32| {
        let mut r = alone(hands::CONGA).with(P::HANDS, x);
        let a = r.note(key_of(FIRST, 0), 0.8, 0.1, 1.5);
        let b = r.note(key_of(FIRST, 0), 0.8, 0.1, 1.5);
        let d: Vec<f64> = part(&a, 0.0, 0.3).iter().zip(part(&b, 0.0, 0.3)).map(|(a, b)| a - b).collect();
        power(&d) - power(&part(&a, 0.0, 0.3))
    };
    assert!(two(1.0) > two(0.0) + 3.0, "{} {}", two(1.0), two(0.0));
}

/// Strings of the grooves are written by hand, so they are checked here.
#[test]
fn every_groove_is_well_written() {
    let mut names = std::collections::HashSet::new();
    let mut bad = Vec::new();
    for g in GROOVES {
        if !names.insert(g.name) {
            bad.push(format!("{} is there twice", g.name));
        }
        let [a, b] = grooves::tables(g);
        let len = a[LEN] as usize;
        for (lane, line) in g.main.iter().chain(g.turn) {
            if *lane >= LANES || len % line.len() != 0 || !line.chars().all(|c| "OSBMTosbmt.".contains(c)) {
                bad.push(format!("{}: {line} has {} steps of {len}", g.name, line.len()));
            }
        }
        if !(1..=8).contains(&g.unit) || !(40.0..320.0).contains(&g.tempo) || len > STEPS || a[UNIT] as usize != g.unit {
            bad.push(format!("{}: {len} steps, {} in a beat, tempo {}", g.name, g.unit, g.tempo));
        }
        let rows = |t: &[f32]| (0..LANES).filter(|l| (0..len).any(|k| grooves::read(t[l * STEPS + k]).is_some())).count();
        if rows(&a) < 3 {
            bad.push(format!("{}: only {} rows", g.name, rows(&a)));
        }
        if a[..LEN] == b[..LEN] {
            bad.push(format!("{}: the change is no change", g.name));
        }
    }
    assert!(bad.is_empty(), "\n{}", bad.join("\n"));
    assert!(GROOVES.len() >= 50);
}

/// Notes that the player sends within some seconds, with their moments.
fn sent(r: &mut Rig, seconds: f32) -> Vec<(u8, f32)> {
    r.run.ctx.playing = true;
    r.run.ctx.beat = 0.0;
    let mut notes = Vec::new();
    let (mut l, mut rr) = (vec![0f32; 480], vec![0f32; 480]);
    for block in 0..(seconds * RATE / 480.0) as usize {
        l.fill(0.0);
        rr.fill(0.0);
        r.run.process(&mut l, &mut rr, None, &mut Vec::new());
        for (at, e) in &r.run.ctx.out {
            if let Event::On { key, .. } = e {
                notes.push((*key, (block * 480 + *at as usize) as f32 / RATE));
            }
        }
    }
    notes
}

/// A line of four strokes in sixteen steps, alone in its table.
fn line(r: &Rig, text: &str, unit: f32) {
    let mut t = vec![0.0; grooves::SIZE];
    for (k, c) in text.chars().enumerate() {
        t[k] = if c == '.' { 0.0 } else { grooves::step(0, 1) };
    }
    t[LEN] = text.len() as f32;
    t[UNIT] = unit;
    let mut other = t.clone();
    other[..STEPS].iter_mut().filter(|x| **x > 0.0).for_each(|x| *x = grooves::step(1, 1));
    r.shared.set_array(TABLES[0], t);
    r.shared.set_array(TABLES[1], other);
}

#[test]
fn the_groove_follows_the_host_and_sends_its_notes() {
    let mut r =
        Rig::new(&palm::SPEC, RATE).with(P::RUNS, 1.0).with(P::HUMAN, 0.0).with(P::GHOST, 0.0).with(P::SENDS, 1.0).with(P::TURN, 2.0);
    line(&r, "x...x..xx...x...", 4.0);
    r.run.ctx.tempo = 120.0;
    r.run.ctx.playing = false;
    assert!(r.play(&[], 0.5, None).peak() < 1e-4, "it plays although the host stands still");
    // A sixteenth lasts 0.125 s. The fourth round is the change, with the slap.
    let notes = sent(&mut r, 8.0);
    let of = |k: u8| notes.iter().filter(|n| n.0 == k).map(|n| n.1).collect::<Vec<_>>();
    let want =
        |rounds: std::ops::Range<usize>| rounds.flat_map(|r| [0.0, 0.5, 0.875, 1.0, 1.5].map(|t| t + 2.0 * r as f32)).collect::<Vec<f32>>();
    let near = |a: &[f32], b: &[f32]| a.len() == b.len() && a.iter().zip(b).all(|(a, b)| (a - b).abs() < 0.002);
    assert!(near(&of(key_of(0, 0)), &want(0..3)), "{:?}", of(key_of(0, 0)));
    assert!(near(&of(key_of(0, 1)), &want(3..4)), "{:?}", of(key_of(0, 1)));
}

#[test]
fn swing_speed_and_loose_hands() {
    let rig = |human: f32, swing: f32, speed: f32| {
        let mut r = Rig::new(&palm::SPEC, RATE)
            .with(P::RUNS, 1.0)
            .with(P::HUMAN, human)
            .with(P::GHOST, 0.0)
            .with(P::SENDS, 1.0)
            .with(P::TURN, 0.0)
            .with(P::SWING, swing)
            .with(P::SPEED, speed);
        line(&r, "xxxxxxxxxxxxxxxx", 4.0);
        r.run.ctx.tempo = 120.0;
        sent(&mut r, 2.0).iter().map(|n| n.1).collect::<Vec<_>>()
    };
    let straight = rig(0.0, 0.5, 1.0);
    assert_eq!(straight.len(), 16);
    // At 66 % the second of two sixteenths comes a third of a sixteenth late.
    let swung = rig(0.0, 2.0 / 3.0, 1.0);
    let late: Vec<f32> = swung.iter().zip(&straight).map(|(a, b)| a - b).collect();
    assert!(late.iter().enumerate().all(|(k, l)| (l - if k % 2 == 1 { 0.0417 } else { 0.0 }).abs() < 0.003), "{late:?}");
    assert_eq!(rig(0.0, 0.5, 2.0).len(), 32);
    assert_eq!(rig(0.0, 0.5, 0.0).len(), 8);
}

/// Loose timing is heard: strokes do not fall on the grid, but never far from it.
#[test]
fn loose_timing_stays_close() {
    let mut r = alone(hands::CLAVES).with(P::RUNS, 1.0).with(P::HUMAN, 1.0).with(P::TURN, 0.0);
    line(&r, "x...x...x...x...", 4.0);
    r.run.ctx.tempo = 120.0;
    r.run.ctx.playing = true;
    r.run.ctx.beat = 0.0;
    let s = r.play(&[], 8.0, None);
    let m = s.mono();
    let mut off = Vec::new();
    for k in 1..16 {
        let at = (k as f32 * 0.5 * RATE) as usize - 200;
        let loud = m[at..at + 4000].iter().fold(0f64, |a, x| a.max(x.abs()));
        let hit = m[at..at + 4000].iter().position(|x| x.abs() > 0.2 * loud).unwrap_or(0);
        off.push((hit as f32 - 200.0) / RATE * 1000.0);
    }
    let (lo, hi) = off.iter().fold((f32::MAX, f32::MIN), |a, x| (a.0.min(*x), a.1.max(*x)));
    assert!(lo > -1.0 && hi < 25.0 && hi - lo > 5.0, "{off:?} ms");
}

#[test]
fn mute_solo_and_the_clave() {
    let mut r = alone(hands::CONGA).with(place(0, K::MUTE), 1.0);
    assert!(r.note(key_of(0, 0), 0.8, 0.1, 0.5).peak() < 1e-3);
    let mut r = alone(hands::CONGA).with(place(1, K::SOLO), 1.0);
    assert!(r.note(key_of(0, 0), 0.8, 0.1, 0.5).peak() < 1e-3);
    assert!(r.note(key_of(1, 0), 0.8, 0.1, 0.5).peak() > 0.02);
    // The clave alone, over an empty table: five strokes in two bars.
    let mut r = alone(hands::CONGA).with(P::RUNS, 1.0).with(P::CLAVE_KIND, 1.0).with(P::CLAVE_LEVEL, 0.0);
    line(&r, "................", 4.0);
    r.run.ctx.tempo = 120.0;
    r.run.ctx.playing = true;
    r.run.ctx.beat = 0.0;
    let s = r.play(&[], 4.0, None);
    let loud: Vec<bool> = (0..16).map(|k| power(&part(&s, 0.25 * k as f32, 0.25 * k as f32 + 0.04)) > -45.0).collect();
    let want: Vec<bool> = "x..x..x...x.x...".chars().map(|c| c == 'x').collect();
    assert_eq!(loud, want);
}

/// Every ensemble names a groove that is there, and no two share their name.
#[test]
fn ensembles_have_their_own_groove() {
    let all = (palm::SPEC.presets)();
    assert!(all.len() >= 50, "{}", all.len());
    for p in &all {
        let t = p.arrays.iter().find(|a| a.0 == TABLES[0]).unwrap_or_else(|| panic!("{} has no groove", p.name));
        assert!(t.1[..LEN].iter().any(|x| *x > 0.0), "{} is empty", p.name);
    }
}

/// The drums of the world that have a pitch ring at the one in their table, after the glide at
/// the beginning is over.
#[test]
fn new_drums_ring_at_their_pitch() {
    let mut bad = Vec::new();
    for (kind, stroke, hz) in [
        (hands::TUPAN, 0, 74.0),
        (hands::DHOL, 0, 78.0),
        (hands::TAIKO, 0, 66.0),
        (hands::TIMBALES, 0, 330.0),
        (hands::TIMBALES, 2, 247.0),
        (hands::TALKING, 0, 165.0),
        (hands::CUICA, 2, 311.13),
        (hands::CUICA, 0, 311.13 * 1.498_307),
        (hands::SURDO, 0, 55.0),
        (hands::BODHRAN, 2, 98.0),
        (hands::CYMBALS, 0, 2650.0),
        (hands::JANGGU, 0, 96.0),
        (hands::MRIDANGAM, 0, 523.26),
        (hands::MRIDANGAM, 2, 130.81),
        (hands::RIQ, 0, 210.0),
        (hands::SHIME, 0, 520.0),
    ] {
        let s = alone(kind).with(P::TENSION, 0.0).note(key_of(FIRST, stroke), 0.8, 0.1, 1.5);
        let glides = kind == hands::DHOL;
        let x = if kind == hands::CUICA { part(&s, 0.02, 0.15) } else { part(&s, if glides { 0.4 } else { 0.1 }, 1.0) };
        let mut best = (0.0, f64::MIN);
        for k in -120..=120 {
            let f = hz * (k as f64 * 0.25 / 1200.0).exp2();
            let l = wright_dsp::spectrum::tone_level(&x, f, RATE as f64);
            if l > best.1 {
                best = (k as f64 * 0.25, l);
            }
        }
        println!("{:14} {stroke} {:+.1} cents", KINDS[kind as usize].name, best.0);
        if best.0.abs() > 8.0 {
            bad.push(format!("{} {stroke}: {:.1} cents", KINDS[kind as usize].name, best.0));
        }
    }
    assert!(bad.is_empty(), "\n{}", bad.join("\n"));
}

/// Two skins on one shell, the wood of a trunk, a bell on a stand: each part has its own voice.
#[test]
fn parts_of_a_drum_differ() {
    for (kind, low, high, more) in [
        (hands::TUPAN, 0, 1, 3.0),
        (hands::DHOL, 0, 1, 4.0),
        (hands::TAIKO, 0, 1, 2.0),
        (hands::JANGGU, 0, 1, 3.0),
        (hands::TIMBALES, 2, 4, 1.4),
    ] {
        let (a, b) = (stroke(kind, low).brightness(), stroke(kind, high).brightness());
        assert!(b > more * a, "{}: {a:.0} and {b:.0} Hz", KINDS[kind as usize].name);
    }
    // A hard blow stretches the bass skin of a dhol, and its pitch falls back.
    let s = stroke(hands::DHOL, 0);
    let (early, late) = (strongest(&part(&s, 0.0, 0.05), 50.0, 150.0), strongest(&part(&s, 0.3, 0.6), 50.0, 150.0));
    assert!(early > 1.08 * late, "{early:.0} Hz, then {late:.0} Hz");
    // The rod on the light skin does not stop the heavy one, which rings on as if alone.
    let key = |s| Event::On { key: key_of(FIRST, s), ch: 0, vel: 0.8 };
    let heavy = |more: &[(f32, Event)]| {
        let mut all = vec![(0.0, key(0))];
        all.extend(more);
        let s = alone(hands::TUPAN).play(&all, 0.8, None);
        wright_dsp::spectrum::tone_level(&part(&s, 0.25, 0.4), 74.0, RATE as f64)
    };
    let (alone, both, pressed) = (heavy(&[]), heavy(&[(0.2, key(4))]), heavy(&[(0.2, key(3))]));
    assert!((alone - both).abs() < 2.0, "{alone} {both} {pressed}");
}

/// Pitch goes up and down under the arm of the player, and a rubbed skin sings.
#[test]
fn drums_that_speak() {
    for kind in [hands::TALKING, hands::CUICA] {
        // Below the second shape of the skin, which is as loud as the first one when that is low.
        let ends = |k, first, top| {
            let s = stroke(kind, k);
            let (a, b) = if kind == hands::CUICA { (0.05, 0.2) } else { (0.03, 0.3) };
            (strongest(&part(&s, 0.0, a), 90.0, first), strongest(&part(&s, b, b + 0.08), 90.0, top))
        };
        let (rise, fall) = if kind == hands::CUICA {
            (ends(1, 700.0, 700.0), ends(3, 700.0, 700.0))
        } else {
            (ends(1, 200.0, 700.0), ends(2, 700.0, 200.0))
        };
        assert!(rise.1 > 1.2 * rise.0, "{}: {rise:?}", KINDS[kind as usize].name);
        assert!(fall.1 < 0.85 * fall.0, "{}: {fall:?}", KINDS[kind as usize].name);
    }
}

/// Six sounds at least for each of the new instruments, all with their own name, none with a
/// constant part, none silent.
#[test]
fn sounds_of_the_new_drums() {
    let all = (palm::SPEC.presets)();
    let names: std::collections::HashSet<_> = all.iter().map(|p| &p.name).collect();
    assert_eq!(names.len(), all.len());
    for k in hands::TUPAN as usize..KINDS.len() {
        let with = all
            .iter()
            .filter(|p| (0..LANES).any(|l| p.values.iter().rev().find(|v| v.0 == place(l, K::KIND)).is_some_and(|v| v.1 == k as f32)));
        assert!(with.count() >= 6, "{}", KINDS[k].name);
    }
    for p in all.iter().skip(88) {
        let mut r = Rig::new(&palm::SPEC, RATE).load(p);
        r.run.ctx.playing = true;
        r.run.ctx.beat = 0.0;
        let s = r.play(&[], 3.0, None);
        let mean = s.mono().iter().sum::<f64>() / (3.0 * RATE as f64);
        assert!(s.rms() > 0.02 && s.rms().is_finite() && mean.abs() < 0.003, "{}: {} and {mean}", p.name, s.rms());
    }
}
