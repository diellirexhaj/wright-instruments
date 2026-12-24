//! What Pipewright promises.

use super::P::*;
use super::ranks::{RANKS, row};
use super::{BOXES, EXTRAS, MEMORIES, MEMORIES_AT, MEMORY, PLACED, PLACES, SPEC, STOPS, USUAL, WIND_AT, sounds};
use wright_core::Event;
use wright_core::harness::{Rig, check};

/// One stop on the Great, nothing around it: no church, no wind noise, no wrong tuning.
fn dry(rank: usize) -> Rig {
    let quiet = [SPACE, OFF_TUNE, TRACKER, BLOWER, CHIFF, BREATH, SAG, FAR, S3, C1, P3];
    let rig = quiet.iter().fold(Rig::new(&SPEC, 48_000.0), |r, p| r.with(*p, 0.0)).with(WARM, 18.0);
    let mut placed: Vec<f32> = USUAL.iter().map(|x| *x as f32).collect();
    placed[1] = rank as f32;
    rig.shared.set_array(PLACED, placed);
    rig
}

fn on(key: u8, ch: u8) -> Event {
    Event::On { key, ch, vel: 0.8 }
}

fn named(name: &str, feet: &str) -> usize {
    RANKS.iter().position(|r| r.name == name && r.feet == feet).expect("a rank of the list")
}

#[test]
fn passes_the_common_checks() {
    check(&SPEC);
    assert!(sounds::all().len() >= 60);
}

#[test]
fn every_rank_speaks_at_its_pitch() {
    for (k, rank) in RANKS.iter().enumerate().filter(|r| r.1.rows.len() == 1) {
        for key in [48u8, 72] {
            let f = wright_dsp::hz(key as f32 + rank.rows[0]);
            if f > 9000.0 {
                continue;
            }
            // A large pipe needs its time, and so does measuring it.
            let got = dry(k).note(key, 0.8, 2.0, 2.0).cut(0.7, 1.9).pitch_near(f);
            let cents = 1200.0 * (got / f).log2() - rank.cents * (1.0 + 0.4 * (60.0 - key as f32) / 48.0);
            assert!(cents.abs() < 6.0, "{} {}' at key {key}: {cents:.1} cents", rank.name, rank.feet);
        }
    }
}

#[test]
fn mixtures_have_their_rows() {
    let k = named("Mixture IV", "2");
    let s = dry(k).note(48, 0.8, 1.5, 1.5).cut(0.5, 1.4);
    let own: Vec<f32> = (0..4).map(|n| s.tone(wright_dsp::hz(48.0 + row(&RANKS[k], n, 12)))).collect();
    let between = s.tone(wright_dsp::hz(48.0 + 28.5));
    assert!(own.iter().all(|x| *x > between + 20.0), "{own:?} against {between}");
}

#[test]
fn couplers_take_the_other_manual_along() {
    // Only the swell has a stop, and only the coupler can make it sound from the great.
    let rig = || dry(3).with(G2, 0.0).with(S3, 1.0);
    let silent = rig().note(60, 0.8, 0.8, 0.8).rms();
    let coupled = rig().with(S_G, 1.0).note(60, 0.8, 0.8, 0.8);
    assert!(silent < 1e-4 && coupled.rms() > 0.003, "{silent} {}", coupled.rms());
    // An octave higher with the 4 foot coupler.
    let f = wright_dsp::hz(60.0);
    let high = rig().with(S_G4, 1.0).note(60, 0.8, 1.0, 1.0).cut(0.3, 0.9);
    assert!(high.tone(2.0 * f) > high.tone(f) + 25.0);
}

#[test]
fn midi_channels_play_the_manuals() {
    // Different stops on great and pedal: principal and sub bass, an octave apart.
    let rig = || dry(3).with(P3, 1.0).with(PLAY, 3.0);
    let f = wright_dsp::hz(60.0);
    let hand = rig().play(&[(0.0, on(60, 0))], 1.0, None).cut(0.4, 0.9);
    let foot = rig().play(&[(0.0, on(60, 3))], 1.0, None).cut(0.4, 0.9);
    assert!(hand.tone(f) > hand.tone(0.5 * f) + 25.0);
    assert!(foot.tone(0.5 * f) > foot.tone(f) + 10.0);
}

#[test]
fn many_pipes_make_the_wind_sag_and_the_pitch_with_it() {
    let chord = |sag: f32| {
        let mut rig = dry(3).with(SAG, sag);
        for p in [G1, G3, G6, G7, G9, G10, G11, G13, G14] {
            rig = rig.with(p, 1.0);
        }
        let keys: Vec<(f32, Event)> = [36u8, 43, 48, 52, 55, 60, 64, 67, 72].iter().map(|k| (0.0, on(*k, 0))).collect();
        rig.play(&keys, 1.5, None);
        rig.shared.probe[WIND_AT].get()
    };
    let (firm, weak) = (chord(0.0), chord(1.0));
    assert!((firm - 1.0).abs() < 0.01 && weak < 0.93, "{firm} {weak}");
}

#[test]
fn closed_shutters_make_the_swell_soft_and_dull() {
    let rig = |open: f32| dry(3).with(G2, 0.0).with(S14, 1.0).with(PLAY, 1.0).with(BOX_S, open).with(BOX_THICK, 1.0);
    let (open, shut) = (rig(1.0).note(60, 0.8, 1.0, 1.0).cut(0.4, 0.9), rig(0.0).note(60, 0.8, 1.0, 1.0).cut(0.4, 0.9));
    assert!(
        open.rms() > 6.0 * shut.rms() && open.brightness() > 1.5 * shut.brightness(),
        "{} {} {} {}",
        open.rms(),
        shut.rms(),
        open.brightness(),
        shut.brightness()
    );
    // The foot does the same as the knob.
    let mut foot = rig(1.0);
    foot.play(&[(0.0, Event::Cc { ch: 0, cc: 11, value: 0.0 }), (0.0, on(60, 0))], 1.0, None);
    assert!(foot.shared.probe[BOXES].get() < 0.05);
}

#[test]
fn a_memory_brings_its_stops_back() {
    let mut keep = vec![0.0; MEMORIES * MEMORY];
    // Memory 3: only the third stop of the swell, and the swell coupled to the great.
    keep[2 * MEMORY + PLACES + 2] = 1.0;
    keep[2 * MEMORY + STOPS] = 1.0;
    assert!(MEMORY == STOPS + EXTRAS);
    let rig = |m: f32| {
        let r = dry(3).with(G2, 0.0).with(MEMORY_NOW, m);
        r.shared.set_array(MEMORIES_AT, keep.clone());
        r
    };
    assert!(rig(2.0).note(60, 0.8, 0.6, 0.6).rms() < 1e-4);
    assert!(rig(3.0).note(60, 0.8, 0.6, 0.6).rms() > 0.003);
}

#[test]
fn single_pipes_can_be_voiced() {
    // Middle C of the second place of the great, one tone lower and softer. Its neighbour stays.
    let rig = || {
        let r = dry(3);
        let mut table = vec![0.0; 61];
        table[24] = -40.0;
        r.shared.set_array("pipe tune 1", table.clone());
        table[24] = -12.0;
        r.shared.set_array("pipe level 1", table);
        r
    };
    let (own, next) = (rig().note(60, 0.8, 1.5, 1.5).cut(0.5, 1.4), rig().note(61, 0.8, 1.5, 1.5).cut(0.5, 1.4));
    let cents = |s: &wright_core::harness::Sound, f: f32| 1200.0 * (s.pitch_near(f) / f).log2();
    let off = cents(&own, wright_dsp::hz(60.0));
    assert!((off + 40.0).abs() < 4.0 && cents(&next, wright_dsp::hz(61.0)).abs() < 4.0, "{off}");
    assert!(next.rms() > 3.0 * own.rms());
}

#[test]
fn the_crescendo_adds_stops_from_soft_to_loud() {
    let level = |c: f32| dry(3).with(G2, 0.0).with(CRESC, c).chord(&[48, 60, 64, 67], 0.8, 1.0, 1.0).cut(0.4, 0.9).rms();
    let steps: Vec<f32> = [0.0, 0.25, 0.5, 0.75, 1.0].into_iter().map(level).collect();
    assert!(steps.windows(2).all(|w| w[1] > w[0] * 1.1), "{steps:?}");
}

#[test]
fn warm_air_makes_flues_sharp_and_leaves_the_reeds() {
    let f = wright_dsp::hz(60.0);
    let cents = |rank: usize| 1200.0 * (dry(rank).with(WARM, 30.0).note(60, 0.8, 1.5, 1.5).cut(0.5, 1.4).pitch_near(f) / f).log2();
    let (flue, reed) = (cents(3), cents(named("Trumpet", "8")));
    assert!((30.0..42.0).contains(&flue) && reed < 8.0, "{flue} {reed}");
}

#[test]
fn the_tremulant_shakes_the_wind() {
    let s = dry(3).with(TREM_G, 1.0).with(TREM_DEEP, 0.8).note(60, 0.8, 1.6, 1.6);
    let parts: Vec<f32> = (0..50).map(|k| s.cut(0.5 + 0.02 * k as f32, 0.52 + 0.02 * k as f32).rms()).collect();
    let (low, high) = parts.iter().fold((9f32, 0f32), |(l, h), x| (l.min(*x), h.max(*x)));
    assert!(high > 1.12 * low, "{low} {high}");
}

#[test]
#[ignore = "prints numbers"]
fn print_the_load_of_everything() {
    let mut rig = Rig::new(&SPEC, 48_000.0).with(TUTTI, 1.0).with(SPACE, 5.0);
    let keys: Vec<(f32, Event)> = [36u8, 43, 48, 52, 55, 60, 64, 67, 72, 76].iter().map(|k| (0.0, on(*k, 0))).collect();
    rig.play(&keys, 0.5, None);
    let from = std::time::Instant::now();
    rig.play(&[], 4.0, None);
    println!("ten keys, tutti: {:.1} % of real time", from.elapsed().as_secs_f32() / 4.0 * 100.0);
}
