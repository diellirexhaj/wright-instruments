use super::{answer, level};
use crate::kit::bs1770::{Meter, TruePeak};
use crate::kit::scope::{DOTS, dot_hz};
use crate::kit::targets::{TARGETS, smooth};
use crate::limit::TARGETS as GOALS;
use crate::master::{D, P, SPEC, T, assist, cell, latency, part, plan, reference, tone};
use wright_core::Shared;
use wright_core::harness::{Rig, Sound, check, music, sine};
use wright_dsp::db;

#[test]
fn passes_the_common_check() {
    check(&SPEC);
}

fn rig(rate: f32, set: &[(usize, f32)]) -> Rig {
    set.iter().fold(Rig::new(&SPEC, rate), |r, (i, v)| r.with(*i, *v))
}

fn heard(s: &Sound) -> (f32, f32) {
    let (mut m, mut p, mut top) = (Meter::new(s.rate), [TruePeak::default(); 2], 0f32);
    for (l, r) in s.l.iter().zip(&s.r) {
        m.push(*l as f64, *r as f64);
        top = top.max(p[0].push(*l)).max(p[1].push(*r));
    }
    (m.integrated(), 20.0 * top.log10())
}

#[test]
fn left_alone_it_only_delays() {
    for rate in [44_100.0, 48_000.0, 96_000.0] {
        for listen in [0.0, 1.0] {
            let mut r = rig(
                rate,
                &[(P::LISTEN as usize, listen), (P::MATCH as usize, 0.0), (P::TONE_ON as usize, 0.0), (P::PARTS_ON as usize, 0.0)],
            );
            assert_eq!(r.run.latency(), latency(rate));
            let [l, right] = answer(&mut r, 0.5, -0.25);
            let peak = latency(rate);
            assert!((l[peak] - 0.5).abs() < 1e-4 && (right[peak] + 0.25).abs() < 1e-4, "{} {}", l[peak], right[peak]);
            assert!(l.iter().enumerate().all(|(k, x)| k == peak || x.abs() < 1e-4));
        }
    }
}

#[test]
fn the_delay_never_changes() {
    let rate = 48_000.0;
    for set in [
        vec![(P::KIND as usize, 1.0), (P::HEAT as usize, 0.0)],
        vec![(part(1, D::ABOVE), 0.5)],
        vec![(P::LIMIT_ON as usize, 0.0)],
        vec![(P::KIND as usize, 4.0), (P::HEAT as usize, 0.0), (part(3, D::GAIN), 0.1)],
    ] {
        let mut r = rig(rate, &set);
        let [l, _] = answer(&mut r, 0.05, 0.05);
        // The crossovers turn the phase of the click, so its highest point may come a little later;
        // what counts is when it begins.
        let most = l.iter().fold(0f32, |m, x| m.max(x.abs()));
        let begin = l.iter().position(|x| x.abs() > 0.25 * most).unwrap_or(0);
        assert_eq!(begin, latency(rate), "{set:?}");
    }
}

#[test]
fn the_equaliser_is_as_drawn() {
    let mut worst = 0f64;
    for rate in [44_100.0, 48_000.0, 96_000.0] {
        let mut set = Vec::new();
        for (k, (shape, f, g, q)) in
            [(2.0, 35.0, 0.0, 0.707), (1.0, 90.0, 3.0, 0.707), (0.0, 300.0, -4.0, 1.2), (0.0, 2500.0, 5.0, 2.0), (3.0, 9000.0, 4.0, 0.707)]
                .into_iter()
                .enumerate()
        {
            set.extend([
                (tone(k, T::ON), 1.0),
                (tone(k, T::SHAPE), shape),
                (tone(k, T::FREQ), f),
                (tone(k, T::GAIN), g),
                (tone(k, T::Q), q),
            ]);
        }
        let mut r = rig(rate, &set);
        let [l, _] = answer(&mut r, 0.01, 0.01);
        let get = |i: usize| set.iter().find(|x| x.0 == i).map_or(SPEC.defs[i].default(), |x| x.1);
        let chains: Vec<_> = (0..5).map(|k| plan(k, get).chain(0.0)).collect();
        for f in [30.0, 60.0, 120.0, 300.0, 900.0, 2500.0, 6000.0, 12_000.0, 16_000.0] {
            let want: f64 = chains.iter().map(|c| 10.0 * c.power(f).log10()).sum();
            let got = level(&l, f, rate) + 40.0;
            worst = worst.max((got - want).abs());
            assert!((got - want).abs() < 0.2, "{rate} Hz: {got:.2} instead of {want:.2} dB at {f} Hz");
        }
    }
    println!("equaliser: at most {worst:.3} dB off");
}

#[test]
fn four_parts_add_up_and_do_what_the_lines_say() {
    let rate = 48_000.0;
    // One part is moved by nothing worth hearing, so that the crossovers run.
    let mut r = rig(rate, &[(part(3, D::GAIN), 0.001)]);
    let [l, _] = answer(&mut r, 0.01, 0.01);
    for f in [30.0, 120.0, 400.0, 1000.0, 3000.0, 5500.0, 15_000.0] {
        assert!((level(&l, f, rate) + 40.0).abs() < 0.03, "{f} Hz");
    }
    let out = rig(rate, &[(part(1, D::HIGH), -30.0), (part(1, D::ABOVE), 0.5)])
        .play(&[], 2.0, Some(&sine(rate, 350.0, db(-10.0), 2.0)))
        .cut(1.5, 2.0);
    // The neighbours overlap a little and keep their share of the tone.
    let bent = |f: f32| (std::f32::consts::PI * f / rate).tan();
    let own = 1.0 / (1.0 + (bent(120.0) / bent(350.0)).powi(4)) / (1.0 + (bent(350.0) / bent(1000.0)).powi(4));
    let less = 0.5 * (-10.0 + 20.0 * own.log10() + 30.0);
    let want = -10.0 + 20.0 * (1.0 - own + own * db(-less)).log10();
    assert!((out.tone(350.0) - want).abs() < 0.1, "{} instead of {want}", out.tone(350.0));
    let out = rig(rate, &[(part(1, D::HIGH), -30.0), (part(1, D::ABOVE), 0.5)])
        .play(&[], 2.0, Some(&sine(rate, 10_000.0, db(-10.0), 2.0)))
        .cut(1.5, 2.0);
    assert!((out.tone(10_000.0) + 10.0).abs() < 0.1);
}

#[test]
fn meters_show_the_values_of_the_standard() {
    // EBU Tech 3341, first cases: a sine at 1 kHz on both sides at -23 and -33 dBFS.
    let rate = 48_000.0;
    for want in [-23.0f32, -33.0] {
        let mut r = rig(rate, &[]);
        r.play(&[], 20.0, Some(&sine(rate, 1000.0, db(want), 20.0)));
        let p = |i: usize| r.shared.probe[i].get();
        for i in [cell::MOMENT, cell::SHORT, cell::WHOLE] {
            assert!((p(i) - want).abs() < 0.1, "{} instead of {want}", p(i));
        }
        assert!(p(cell::RANGE).abs() < 0.1);
        assert!((p(cell::TOP) - want).abs() < 0.2, "{}", p(cell::TOP));
        assert!((p(cell::TOGETHER) - 1.0).abs() < 1e-3);
    }
    // Two steps of 20 s, 10 dB apart: the first case of Tech 3342.
    let (a, b) = (sine(rate, 1000.0, db(-20.0), 20.0), sine(rate, 1000.0, db(-30.0), 20.0));
    let both = Sound { l: [a.l, b.l].concat(), r: [a.r, b.r].concat(), rate };
    let mut r = rig(rate, &[]);
    r.play(&[], 40.0, Some(&both));
    let range = r.shared.probe[cell::RANGE].get();
    assert!((range - 10.0).abs() < 1.0, "{range}");
}

#[test]
fn sides_are_seen_and_changed() {
    let rate = 48_000.0;
    let mut s = sine(rate, 1700.0, 0.2, 3.0);
    s.r.iter_mut().for_each(|x| *x = -*x);
    let mut r = rig(rate, &[]);
    r.play(&[], 3.0, Some(&s));
    assert!(r.shared.probe[cell::TOGETHER].get() < -0.99 && r.shared.probe[cell::TOGETHER + 3].get() < -0.99);
    let out = rig(rate, &[(part(2, D::WIDE), 0.0)]).play(&[], 2.0, Some(&s)).cut(1.0, 2.0);
    assert!(out.tone(1700.0) < -45.0, "{}", out.tone(1700.0));
}

/// A recording as the window loads it.
fn table(s: &Sound) -> Vec<f32> {
    let mut t = vec![s.rate];
    s.l.iter().zip(&s.r).for_each(|(l, r)| t.extend([*l, *r]));
    t
}

fn give(shared: &Shared, slot: usize, s: &Sound) {
    let (sound, facts) = reference::pack(&table(s)).expect("a recording");
    shared.set_array(reference::SOUND[slot], sound);
    shared.set_array(reference::FACTS[slot], facts);
}

#[test]
fn others_are_heard_equally_loud() {
    let rate = 48_000.0;
    let m = music(rate, 14.0);
    let mut other = sine(44_100.0, 700.0, 0.9, 20.0);
    other.l.iter_mut().zip(&mut other.r).for_each(|(l, r)| (*l, *r) = (*l * 0.8, *r * 0.8));
    let hear = |listen: f32, same: f32| {
        let mut r = rig(rate, &[(P::LISTEN as usize, listen), (P::MATCH as usize, same), (P::GAIN as usize, 6.0)]);
        give(&r.shared, 1, &other);
        r = r.with(P::SLOT as usize, 1.0);
        r.play(&[], 14.0, Some(&m)).cut(6.0, 14.0)
    };
    let master = heard(&hear(0.0, 1.0)).0;
    let before = heard(&hear(1.0, 1.0)).0;
    let loud = heard(&hear(1.0, 0.0)).0;
    let song = hear(2.0, 1.0);
    println!("master {master:.1}, before {before:.1} (as it came {loud:.1}), reference {:.1} LUFS", heard(&song).0);
    assert!((before - master).abs() < 1.0 && master - loud > 3.0);
    assert!((heard(&song).0 - master).abs() < 1.0);
    // It really is the other recording.
    assert!(song.cut(2.0, 4.0).tone(700.0) > song.cut(2.0, 4.0).tone(440.0) + 30.0);
}

/// Pink noise, pushed out of balance, with some hits in it.
fn rough(rate: f32, seconds: f32, bass: f32, air: f32) -> Sound {
    let mut s = music(rate, seconds);
    let n = wright_core::harness::noise(rate, 0.12, seconds);
    let k = |f: f32| wright_dsp::glide(1.0 / (std::f32::consts::TAU * f), rate);
    let mut low = [[0f32; 3]; 2];
    for i in 0..s.l.len() {
        for (c, (x, n)) in [(&mut s.l[i], n.l[i]), (&mut s.r[i], n.r[i])].into_iter().enumerate() {
            let l = &mut low[c];
            l[0] += (n - l[0]) * k(120.0);
            l[1] += (n - l[1]) * k(1500.0);
            l[2] += (*x - l[2]) * k(3000.0);
            *x = 0.25 * (l[2] + (*x - l[2]) * air + 4.0 * bass * l[0] + 0.8 * l[1] + 0.12 * n * air);
        }
    }
    s
}

/// Distance of a mean spectrum to a target, whatever the loudness.
fn distance(own: &[f32], want: &[f32]) -> f32 {
    let inside: Vec<usize> = (0..DOTS).filter(|k| (50.0..14_000.0).contains(&dot_hz(*k as f32))).collect();
    let own = smooth(own, 6);
    let d: Vec<f32> = inside.iter().map(|k| own[*k] - want[*k]).collect();
    let mean = d.iter().sum::<f32>() / d.len() as f32;
    (d.iter().map(|x| (x - mean).powi(2)).sum::<f32>() / d.len() as f32).sqrt()
}

#[test]
fn the_assistant_comes_closer_to_the_goal() {
    let rate = 48_000.0;
    let seconds = 16.0;
    for (name, bass, air, aim, goal) in
        [("boomy and dull", 2.0, 0.3, 0, 0), ("thin and sharp", 0.1, 2.0, 4, 2), ("quiet jazz", 0.6, 0.6, 8, 1)]
    {
        let s = rough(rate, seconds, bass, air);
        let listen = |set: &[(usize, f32)]| {
            let mut r = rig(rate, set);
            // The table of the probe is made new with the engine, so it is asked afterwards.
            r.shared.probe[cell::ASK].set(1.0);
            let out = r.play(&[], seconds, Some(&s));
            (assist::Heard::read(&r.shared), out)
        };
        let (h, _) = listen(&[]);
        assert!(h.seconds > seconds - 1.0, "it heard {} s", h.seconds);
        let (target, goal) = (&TARGETS[aim], GOALS[goal]);
        let mut set = assist::plan(&h, &assist::Wish::kind(target), (goal.1, goal.2), 1.0, |i| SPEC.defs[i].default());
        let gain = |set: &[(usize, f32)]| set.iter().find(|x| x.0 == P::GAIN as usize).map_or(0.0, |x| x.1);
        let first = heard(&listen(&set).1.cut(1.0, seconds)).0;
        let better = assist::correct(gain(&set), first, goal.1);
        set.retain(|x| x.0 != P::GAIN as usize);
        set.push((P::GAIN as usize, better));
        let out = listen(&set).1.cut(1.0, seconds);
        let (loud, top) = heard(&out);
        let mean = crate::kit::scope::spectrum_of(&table(&out)).expect("a spectrum");
        let want = target.curve();
        let (before, after) = (distance(&h.spectrum, &want), distance(&mean, &want));
        println!(
            "{name}: {before:.1} dB from {} before, {after:.1} after; {:.1} LUFS before, first {first:.1}, then {loud:.1} for {}; true peak {top:.2}",
            target.name, h.loudness, goal.1
        );
        println!("   {}", assist::words(&set).join(", "));
        assert!(after < 0.6 * before, "{name}: {before} {after}");
        assert!((loud - goal.1).abs() < 1.2, "{name}: {loud}");
        assert!(top < goal.2 + 0.1, "{name}: {top}");
    }
}

#[test]
fn the_assistant_follows_a_reference() {
    let rate = 48_000.0;
    let (own, other) = (rough(rate, 16.0, 0.2, 1.8), rough(rate, 16.0, 1.8, 0.4));
    let (_, facts) = reference::pack(&table(&other)).expect("a recording");
    let wish = assist::Wish::like(&facts).expect("facts");
    let mut r = rig(rate, &[]);
    r.shared.probe[cell::ASK].set(1.0);
    r.play(&[], 16.0, Some(&own));
    let h = assist::Heard::read(&r.shared);
    let set = assist::plan(&h, &wish, (-16.0, -1.0), 1.0, |i| SPEC.defs[i].default());
    let out = rig(rate, &set).play(&[], 16.0, Some(&own)).cut(1.0, 16.0);
    let mean = crate::kit::scope::spectrum_of(&table(&out)).expect("a spectrum");
    let (before, after) = (distance(&h.spectrum, &wish.curve), distance(&mean, &wish.curve));
    println!("like a reference: {before:.1} dB away before, {after:.1} after");
    assert!(after < 0.5 * before, "{before} {after}");
}
