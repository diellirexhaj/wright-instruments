//! Tests of the whole plugins, played as a host would.

use wright_core::harness::Sound;

/// How far a pitch is off, in cents.
pub fn cents(got: f32, wanted: f32) -> f32 {
    1200.0 * (got / wanted).log2()
}

/// The strongest thing in dB below the strongest partial that is not a multiple of `f`.
pub fn dirt(s: &Sound, f: f32) -> f32 {
    let y = s.mono();
    let n = 1 << 16;
    let w: Vec<f64> = y[..n]
        .iter()
        .enumerate()
        .map(|(k, x)| {
            // Four-term window: its own sides are 92 dB down.
            let t = std::f64::consts::TAU * k as f64 / n as f64;
            x * (0.35875 - 0.48829 * t.cos() + 0.14128 * (2.0 * t).cos() - 0.01168 * (3.0 * t).cos())
        })
        .collect();
    let spectrum = wright_dsp::spectrum::amplitude_spectrum(&w);
    let bin = s.rate as f64 / n as f64;
    let (mut tone, mut rest) = (0f64, 1e-12f64);
    for (k, a) in spectrum.iter().enumerate() {
        let hz = k as f64 * bin;
        if !(30.0..18_000.0).contains(&hz) {
            continue;
        }
        let away = (hz / f as f64 - (hz / f as f64).round()).abs() * f as f64;
        if away < 8.0 * bin { tone = tone.max(*a) } else { rest = rest.max(*a) }
    }
    (20.0 * (rest / tone).log10()) as f32
}

mod wave {
    use super::dirt;
    use crate::kit::arp::A;
    use crate::kit::filter::kind;
    use crate::kit::matrix::X;
    use crate::wave::osc::warp;
    use crate::wave::table::number;
    use crate::wave::{ARP, F, FILTER, MATRIX, O, OSC, P, SPEC, src};
    use wright_core::Event;
    use wright_core::harness::{Rig, Sound, check};

    /// One saw without filter.
    fn bare() -> Rig {
        Rig::new(&SPEC, 48_000.0)
            .with(FILTER + F::ON as usize, 0.0)
            .with(OSC + O::TABLE as usize, number("Basic shapes"))
            .with(OSC + O::PLACE as usize, 0.5)
            .with(P::DRIFT, 0.0)
    }

    fn a(o: O) -> usize {
        OSC + o as usize
    }

    #[test]
    fn passes_the_common_checks() {
        check(&SPEC);
        assert!((SPEC.presets)().len() >= 60);
    }

    #[test]
    fn it_is_in_tune_everywhere() {
        for key in [24u8, 36, 48, 60, 72, 84, 96, 105] {
            let f = wright_dsp::hz(key as f32);
            let got = bare().note(key, 0.8, 1.2, 1.2).cut(0.2, 1.1).pitch_near(f);
            let cents = 1200.0 * (got / f).log2();
            assert!(cents.abs() < 1.0, "key {key}: {cents:.2} cents");
        }
    }

    #[test]
    fn high_notes_stay_clean() {
        // 3520 Hz: everything above the seventh partial must be gone, not folded back.
        let f = wright_dsp::hz(105.0);
        let plain = dirt(&bare().note(105, 0.8, 2.0, 2.0).cut(0.3, 1.8), f);
        assert!(plain < -75.0, "a saw has dirt at {plain:.1} dB");
        for (name, kind, most) in
            [("sync", warp::SYNC, -34.0), ("bend", warp::BOTH, -50.0), ("squeeze", warp::SQUEEZE, -45.0), ("drive", warp::DRIVE, -40.0)]
        {
            let got =
                dirt(&bare().with(a(O::BEND1), kind).with(a(O::BY1), 0.4).note(93, 0.8, 2.0, 2.0).cut(0.3, 1.8), wright_dsp::hz(93.0));
            assert!(got < most, "{name} has dirt at {got:.1} dB");
        }
    }

    #[test]
    fn copies_beat_and_widen() {
        let s = bare().with(a(O::COPIES), 7.0).with(a(O::DETUNE), 0.5).with(a(O::WIDTH), 1.0).note(60, 0.8, 1.5, 1.5);
        let side: f32 = s.l.iter().zip(&s.r).map(|(l, r)| (l - r).powi(2)).sum::<f32>();
        let mid: f32 = s.l.iter().zip(&s.r).map(|(l, r)| (l + r).powi(2)).sum::<f32>();
        assert!(side > 0.08 * mid, "{side} of {mid}");
        let one = bare().note(60, 0.8, 1.5, 1.5);
        assert!((20.0 * (s.rms() / one.rms()).log10()).abs() < 4.0, "seven copies are as loud as one: {} {}", s.rms(), one.rms());
    }

    #[test]
    fn connections_move_what_they_should() {
        let link = |r: Rig, from: usize, to: usize, amount: f32| {
            r.with(MATRIX + X::FROM as usize, from as f32)
                .with(MATRIX + X::TO as usize, to as f32 + 1.0)
                .with(MATRIX + X::AMOUNT as usize, amount)
        };
        // The wheel turns the sine into a saw.
        let rig = || link(bare().with(a(O::TABLE), number("Sine to saw")).with(a(O::PLACE), 0.0), src::WHEEL, a(O::PLACE), 1.0);
        let f = wright_dsp::hz(57.0);
        let on = Event::On { key: 57, ch: 0, vel: 0.8 };
        let play = |wheel: f32| rig().play(&[(0.0, Event::Cc { ch: 0, cc: 1, value: wheel }), (0.01, on)], 1.0, None).cut(0.3, 0.9);
        let (low, high) = (play(0.0), play(1.0));
        assert!(low.tone(3.0 * f) < low.tone(f) - 60.0, "{}", low.tone(3.0 * f) - low.tone(f));
        assert!(high.tone(3.0 * f) > high.tone(f) - 13.0);
        // Velocity reaches each voice by itself: two notes at once, only the hard one is bright.
        let rig =
            link(bare().with(a(O::TABLE), number("Sine to saw")).with(a(O::PLACE), 0.0).with(P::TOUCH, 0.0), src::VEL, a(O::PLACE), 1.0);
        let mut rig = rig;
        let s = rig
            .play(&[(0.0, Event::On { key: 57, ch: 0, vel: 0.05 }), (0.0, Event::On { key: 64, ch: 0, vel: 1.0 })], 1.0, None)
            .cut(0.3, 0.9);
        let g = wright_dsp::hz(64.0);
        assert!(s.tone(5.0 * g) - s.tone(g) > s.tone(5.0 * f) - s.tone(f) + 12.0);
    }

    #[test]
    fn the_filter_follows_the_keys_and_the_envelope() {
        let on = FILTER + F::ON as usize;
        let i = |f: F| FILTER + f as usize;
        let rig = |keys: f32| {
            bare().with(on, 1.0).with(i(F::KIND), kind::LOW24 as f32).with(i(F::HZ), 262.0).with(i(F::KEYS), keys).with(i(F::RES), 0.0)
        };
        let shape = |s: &Sound, key: f32| s.tone(4.0 * wright_dsp::hz(key)) - s.tone(wright_dsp::hz(key));
        let (low, high) = (rig(1.0).note(48, 0.8, 1.0, 1.0).cut(0.3, 0.9), rig(1.0).note(72, 0.8, 1.0, 1.0).cut(0.3, 0.9));
        assert!((shape(&low, 48.0) - shape(&high, 72.0)).abs() < 1.5, "{} {}", shape(&low, 48.0), shape(&high, 72.0));
        let swept = rig(0.0).with(i(F::BY_ENV), 0.6).note(48, 0.8, 1.5, 1.5);
        assert!(swept.cut(0.02, 0.1).brightness() > 1.5 * swept.cut(1.2, 1.45).brightness());
    }

    #[test]
    fn the_arpeggiator_plays_on_the_beat() {
        // Sixteenths at 120 beats are 125 ms apart; every second step is a rest.
        let mut rig = bare()
            .with(ARP + A::ON as usize, 1.0)
            .with(ARP + A::GATE as usize, 0.5)
            .with(ARP + A::STEPS as usize, 2.0)
            .with(crate::wave::ENV + crate::kit::env::E::RELEASE as usize, 0.005);
        rig.shared.set_array("arp level", [0.8, 0.0].repeat(16));
        let s = rig.play(&[(0.0, Event::On { key: 60, ch: 0, vel: 0.9 })], 2.0, None);
        let loud: Vec<bool> = (0..400).map(|k| s.cut(k as f32 * 0.005, (k + 1) as f32 * 0.005).rms() > 0.01).collect();
        let starts: Vec<usize> = (1..400).filter(|k| loud[*k] && !loud[k - 1]).collect();
        assert!((6..=8).contains(&starts.len()), "{starts:?}");
        for w in starts.windows(2) {
            assert!((49..=51).contains(&(w[1] - w[0])), "{starts:?}");
        }
    }

    #[test]
    fn an_own_table_is_heard() {
        // The fourth overtone alone, drawn by the player.
        let mut data = vec![1024.0, 1.0];
        data.extend((0..1024).map(|i| (std::f32::consts::TAU * 4.0 * i as f32 / 1024.0).sin()));
        let mut rig = bare().with(a(O::TABLE), 0.0);
        rig.shared.set_array("wave 1", data);
        let s = rig.note(45, 0.8, 1.2, 1.2).cut(0.4, 1.1);
        assert!(s.tone(440.0) > s.tone(110.0) + 60.0, "{} {}", s.tone(440.0), s.tone(110.0));
    }
}

mod analog {
    use super::{cents, dirt};
    use crate::analog::{ARP, ENV, MATRIX, O, OSC, P, SPEC, TRIM, TRIMS};
    use crate::kit::arp::A;
    use crate::kit::env::E;
    use crate::kit::matrix::X;
    use crate::kit::synth::src;
    use wright_core::Event;
    use wright_core::harness::{Rig, Sound, check};
    use wright_dsp::hz;

    fn o(k: usize, o: O) -> usize {
        OSC + (k - 1) * O::N + o as usize
    }

    /// One saw, an open filter and parts without tolerances.
    fn bare() -> Rig {
        Rig::new(&SPEC, 48_000.0)
            .with(P::AGE, 0.0)
            .with(P::HZ, 20_000.0)
            .with(P::RES, 0.0)
            .with(P::DRIVE, 0.0)
            .with(P::BY_ENV, 0.0)
            .with(P::BY_KEY, 0.0)
            .with(P::PUSH, 0.0)
            .with(o(1, O::WAVE), 2.0)
    }

    #[test]
    fn passes_the_common_checks() {
        check(&SPEC);
        assert!((SPEC.presets)().len() >= 60);
    }

    #[test]
    fn it_is_in_tune_with_every_build() {
        for model in [0.0, 1.0, 2.0] {
            for key in [28u8, 48, 69, 93] {
                let f = hz(key as f32);
                let got = cents(bare().with(P::MODEL, model).note(key, 0.8, 1.2, 1.2).cut(0.2, 1.1).pitch_near(f), f);
                // The clock counts whole ticks, which is off by up to a few cents high up.
                let most = if model == 2.0 { 2.0 } else { 0.6 };
                assert!(got.abs() < most, "build {model}, key {key}: {got:.2} cents");
            }
        }
    }

    #[test]
    fn high_notes_stay_clean() {
        let s = |r: Rig, key: u8| {
            let mut r = r;
            dirt(&r.note(key, 0.8, 2.0, 2.0).cut(0.3, 1.8), hz(key as f32))
        };
        let mut bad = Vec::new();
        for (name, wave) in [("triangle", 0.0), ("shark", 1.0), ("saw", 2.0), ("pulse", 3.0)] {
            let got = s(bare().with(o(1, O::WAVE), wave).with(o(1, O::WIDTH), 0.3), 105);
            if got > -60.0 {
                bad.push(format!("{name} {got:.1} dB"));
            }
        }
        let sync = s(bare().with(o(1, O::LEVEL), 0.0).with(o(2, O::LEVEL), 0.8).with(o(2, O::SYNC), 1.0).with(o(2, O::SEMI), 7.0), 93);
        if sync > -60.0 {
            bad.push(format!("sync {sync:.1} dB"));
        }
        assert!(bad.is_empty(), "{bad:?}");
    }

    #[test]
    fn sync_takes_the_pitch_of_the_first() {
        let s = bare()
            .with(o(1, O::LEVEL), 0.0)
            .with(o(2, O::LEVEL), 0.8)
            .with(o(2, O::SYNC), 1.0)
            .with(o(2, O::SEMI), 7.0)
            .note(57, 0.8, 1.0, 1.0)
            .cut(0.2, 0.9);
        assert!(s.tone(220.0) > s.tone(hz(64.0)) + 30.0, "{} {}", s.tone(220.0), s.tone(hz(64.0)));
    }

    #[test]
    fn every_circuit_sings_in_tune() {
        // Almost no input, full resonance and the corner on the key: the filter is the oscillator.
        for (kind, name) in [(0.0, "ladder"), (4.0, "cascade"), (8.0, "diodes")] {
            let s = bare()
                .with(P::KIND, kind)
                .with(P::HZ, 440.0)
                .with(P::RES, 1.0)
                .with(P::COLOUR, 0.0)
                .with(o(1, O::LEVEL), 0.0)
                .with(P::NOISE, 0.02)
                .note(60, 0.8, 1.5, 1.5)
                .cut(0.6, 1.4);
            let got = cents(s.pitch_near(440.0), 440.0);
            assert!(got.abs() < 30.0, "{name}: {got:.1} cents");
            assert!(s.rms() > 0.003, "{name} is silent: {}", s.rms());
        }
    }

    #[test]
    fn filters_fall_as_steeply_as_they_say() {
        // Two octaves apart, well above the corner: the slope in dB for an octave.
        let slope = |kind: f32| {
            let s = bare().with(P::KIND, kind).with(P::HZ, 200.0).with(o(1, O::LEVEL), 0.25).note(57, 0.8, 1.5, 1.5).cut(0.3, 1.4);
            // The saw itself falls by 6 dB for an octave.
            (s.tone(880.0) - s.tone(3520.0)) / 2.0 - 6.0
        };
        for (kind, name, wanted) in
            [(0.0, "ladder 24", 22.0), (2.0, "ladder 12", 11.5), (4.0, "cascade 24", 22.0), (13.0, "ring low", 11.5)]
        {
            let got = slope(kind);
            assert!((got - wanted).abs() < 2.5, "{name}: {got:.1} dB for an octave");
        }
    }

    #[test]
    fn voices_differ_by_their_trimmers() {
        // Two voices take turns; the second one has its pitch trimmer turned right up.
        let mut rig =
            bare().with(P::AGE, 1.0).with(P::OFF_TUNE, 0.0).with(P::WANDER, 0.0).with(P::COUNT, 2.0).with(ENV + E::RELEASE as usize, 0.01);
        let mut trim = vec![0.0; TRIMS];
        trim[1] = 1.0;
        rig.shared.set_array(TRIM[0], trim);
        let on = |t: f32| (t, Event::On { key: 69, ch: 0, vel: 0.8 });
        let off = |t: f32| (t, Event::Off { key: 69, ch: 0, vel: 0.0 });
        let s = rig.play(&[on(0.0), off(0.9), on(1.0), off(1.9)], 2.0, None);
        let pitch = [s.cut(0.2, 0.85).pitch_near(440.0), s.cut(1.2, 1.85).pitch_near(440.0)].map(|f| cents(f, 440.0));
        let apart = (pitch[1] - pitch[0]).abs();
        assert!((apart - 25.0).abs() < 1.5, "{pitch:?}");
    }

    #[test]
    fn oscillator_three_reaches_the_filter_and_the_matrix() {
        let beat = |s: &Sound| {
            // How much the brightness moves within the note.
            let list: Vec<f32> = (0..20).map(|k| s.cut(0.3 + k as f32 * 0.03, 0.33 + k as f32 * 0.03).brightness()).collect();
            list.iter().cloned().fold(0.0, f32::max) / list.iter().cloned().fold(f32::MAX, f32::min)
        };
        let slow = || {
            bare()
                .with(P::HZ, 600.0)
                .with(o(3, O::OCTAVE), -3.0)
                .with(o(3, O::KEYS), 0.0)
                .with(o(3, O::SEMI), -12.0)
                .with(o(3, O::WAVE), 6.0)
        };
        let still = beat(&slow().note(60, 0.8, 1.0, 1.0));
        let moved = beat(&slow().with(P::BY_OSC, 0.8).note(60, 0.8, 1.0, 1.0));
        assert!(moved > still * 1.4, "{still} {moved}");
        let link = slow()
            .with(MATRIX + X::FROM as usize, (src::OWN + 6) as f32)
            .with(MATRIX + X::TO as usize, P::HZ as usize as f32 + 1.0)
            .with(MATRIX + X::AMOUNT as usize, 0.4);
        let mut link = link.with(o(3, O::LEVEL), 0.02);
        let by_matrix = beat(&link.note(60, 0.8, 1.0, 1.0));
        assert!(by_matrix > still * 1.3, "{still} {by_matrix}");
    }

    #[test]
    fn the_arpeggiator_goes_up() {
        let mut rig = bare().with(ARP + A::ON as usize, 1.0).with(ENV + E::RELEASE as usize, 0.005);
        let on = |key| (0.0, Event::On { key, ch: 0, vel: 0.9 });
        let s = rig.play(&[on(57), on(60), on(64)], 1.0, None);
        for (k, key) in [57.0, 60.0, 64.0, 57.0].into_iter().enumerate() {
            let t = 0.125 * k as f32;
            let part = s.cut(t + 0.012, t + 0.06);
            let best = [57.0, 60.0, 64.0].into_iter().max_by(|a: &f32, b| part.tone(hz(*a)).total_cmp(&part.tone(hz(*b)))).unwrap_or(0.0);
            assert_eq!(best, key, "step {k}");
        }
    }
}

mod fm {
    use super::{cents, dirt};
    use crate::fm::{ALL, M, O, OPS, P, SPEC, bank, lfo_at, morph, op_at};
    use crate::kit::lfo::L;
    use wright_core::harness::{Rig, check};
    use wright_dsp::hz;

    fn o(k: usize, o: O) -> usize {
        op_at(k - 1) + o as usize
    }

    /// Operator 1 as a steady sine.
    fn bare() -> Rig {
        [(O::LEVEL, 99.0), (O::TOUCH, 0.0), (O::R1, 99.0), (O::L2, 99.0), (O::L3, 99.0)]
            .into_iter()
            .fold(Rig::new(&SPEC, 48_000.0), |r, (p, v)| r.with(o(1, p), v).with(o(2, p), v))
    }

    #[test]
    fn a_voice_can_be_between_two_sounds() {
        // The left corner is a sine at the pitch of the key, the right one the same with an
        // operator behind it that bends it: the overtones grow from left to right.
        let left: Vec<f32> = (0..morph::N)
            .map(|i| {
                let set = [
                    (o(1, O::LEVEL), 99.0),
                    (o(1, O::TOUCH), 0.0),
                    (o(1, O::R1), 99.0),
                    (o(1, O::L2), 99.0),
                    (o(1, O::L3), 99.0),
                    (o(2, O::ON), 1.0),
                    (o(2, O::R1), 99.0),
                    (o(2, O::L2), 99.0),
                    (o(2, O::L3), 99.0),
                    (o(2, O::TOUCH), 0.0),
                    (o(2, O::LEVEL), 80.0),
                ];
                set.iter().find(|s| s.0 == i).map_or(ALL[i].default(), |s| s.1)
            })
            .collect();
        let mut right = left.clone();
        right[M + OPS] = 1.0;
        let second = |x: f32| {
            let rig = Rig::new(&SPEC, 48_000.0).with(P::MORPH, 1.0).with(P::MX, x);
            rig.shared.set_array(morph::CORNERS[0], left.clone());
            rig.shared.set_array(morph::CORNERS[1], right.clone());
            let mut rig = rig;
            let s = rig.note(57, 0.8, 0.6, 0.6).cut(0.2, 0.5);
            s.tone(440.0) - s.tone(220.0)
        };
        let (a, b, c) = (second(0.0), second(0.3), second(1.0));
        assert!(a < -60.0 && b > a + 20.0 && c > b + 3.0, "{a:.1} {b:.1} {c:.1}");
    }

    /// Operator 2 bends operator 1.
    fn two(ratio: f32, level: f32) -> Rig {
        bare().with(o(2, O::ON), 1.0).with(o(2, O::COARSE), ratio).with(o(2, O::LEVEL), level).with(M + OPS, 1.0)
    }

    #[test]
    fn passes_the_common_checks() {
        check(&SPEC);
        assert!((SPEC.presets)().len() >= 60);
    }

    #[test]
    fn it_is_in_tune() {
        for key in [28u8, 57, 81, 100] {
            let f = hz(key as f32);
            let got = cents(bare().note(key, 0.8, 1.2, 1.2).cut(0.2, 1.1).pitch_near(f), f);
            assert!(got.abs() < 0.5, "key {key}: {got:.2} cents");
        }
    }

    #[test]
    fn sidebands_are_as_the_theory_says() {
        // Level 83 bends by half a turn, so the overtones follow the Bessel functions of pi.
        let f = hz(48.0);
        let s = two(4.0, 83.0).note(48, 0.8, 1.2, 1.2).cut(0.2, 1.1);
        let (j0, j1, j2, j3) = (0.304_24f32, 0.284_62f32, 0.485_43f32, 0.333_46f32);
        for (n, j) in [(5.0, j1), (3.0, j1), (9.0, j2), (13.0, j3)] {
            let (got, wanted) = (s.tone(n * f) - s.tone(f), 20.0 * (j / j0).log10());
            assert!((got - wanted).abs() < 0.3, "overtone {n}: {got:.2} dB instead of {wanted:.2} dB");
        }
    }

    #[test]
    fn levels_and_rates_keep_the_old_numbers() {
        let loud = |level: f32| bare().with(o(1, O::LEVEL), level).note(60, 0.8, 1.0, 1.0).cut(0.2, 0.9).rms();
        let step = 20.0 * (loud(99.0) / loud(91.0)).log10();
        assert!((step - 6.02).abs() < 0.1, "eight steps are {step:.2} dB");
        // Rate 50 falls by 64.8 dB in a second.
        let s = bare().with(o(1, O::R2), 50.0).with(o(1, O::L2), 0.0).with(o(1, O::L3), 0.0).note(60, 0.8, 1.0, 1.0);
        let fall = 20.0 * (s.cut(0.10, 0.14).rms() / s.cut(0.60, 0.64).rms()).log10() / 0.5;
        assert!((fall - 64.8).abs() < 1.5, "{fall:.1} dB in a second");
    }

    #[test]
    fn a_circle_sounds_like_the_straight_way() {
        // A trace of a way back forces the slower way of working things out.
        let f = hz(57.0);
        let play = |back: f32| two(3.0, 80.0).with(M + 1, back).note(57, 0.8, 1.0, 1.0).cut(0.2, 0.9);
        let (a, b) = (play(0.0), play(0.02));
        for n in [1.0, 2.0, 4.0, 5.0, 7.0] {
            assert!((a.tone(n * f) - b.tone(n * f)).abs() < 0.4, "overtone {n}: {} {}", a.tone(n * f), b.tone(n * f));
        }
    }

    #[test]
    fn high_notes_stay_clean() {
        let f = hz(93.0);
        let got = dirt(&two(1.0, 78.0).note(93, 0.8, 2.0, 2.0).cut(0.3, 1.8), f);
        assert!(got < -70.0, "{got:.1} dB");
        let fed = dirt(&bare().with(M, bank::feedback(5.0)).note(93, 0.8, 2.0, 2.0).cut(0.3, 1.8), f);
        assert!(fed < -45.0, "feedback {fed:.1} dB");
    }

    #[test]
    fn every_algorithm_ends_in_the_air() {
        for k in 0..bank::ALGORITHMS.len() {
            let used = if k < 32 { 6 } else { 8 };
            // From every operator there is a way to one that is heard.
            for start in 0..used {
                let (mut at, mut seen) = (vec![start], vec![start]);
                while let Some(a) = at.pop() {
                    for (x, y) in bank::links(k).filter(|l| l.0 == a) {
                        if !seen.contains(&y) {
                            seen.push(y);
                            at.push(y);
                        }
                        let _ = x;
                    }
                }
                assert!(seen.iter().any(|a| bank::heard(k, *a)), "algorithm {}: operator {} is lost", k + 1, start + 1);
            }
            assert_eq!(bank::which(|a, b| bank::links(k).any(|l| l == (a, b))), Some(k), "algorithm {}", k + 1);
        }
    }

    /// A bank as a file, with one sound at place 3.
    fn file() -> Vec<u8> {
        let mut b = vec![0u8; 32 * 128];
        let s = &mut b[2 * 128..3 * 128];
        // The first in the file is operator 6, the last operator 1.
        for k in 0..6 {
            let d = &mut s[k * 17..];
            d[..8].copy_from_slice(&[95, 50, 35, 60 + k as u8, 99, 90, 80, 0]);
            (d[8], d[9], d[10]) = (39, 10, 20);
            d[11] = 3 << 2 | 1;
            d[12] = (7 + 2) << 3 | 4;
            d[13] = 5 << 2 | 2;
            d[14] = 90 - k as u8;
            d[15] = (3 + k as u8) << 1;
            d[16] = 50;
        }
        s[102..110].copy_from_slice(&[99, 98, 97, 96, 50, 50, 50, 50]);
        s[110] = 4;
        s[111] = 1 << 3 | 6;
        s[112..118].copy_from_slice(&[35, 0, 99, 0, 7 << 4 | 4 << 1 | 1, 36]);
        s[118..128].copy_from_slice(b"TEST  BELL");
        let sum = b.iter().fold(0u8, |a, x| a.wrapping_add(*x));
        let mut all = vec![0xf0, 0x43, 0x00, 0x09, 0x20, 0x00];
        all.extend(b);
        all.push(sum.wrapping_neg() & 0x7f);
        all.push(0xf7);
        all
    }

    #[test]
    fn the_old_banks_can_be_read() {
        let file = file();
        assert_eq!(file.len(), 4104);
        let bank = bank::read(&file).expect("a good file");
        assert_eq!(bank::name(&bank, 2), "TEST  BELL");
        let s = bank::sound(&bank, 2, lfo_at(0)).expect("a sound");
        let v = |p: usize| s.values.iter().rev().find(|x| x.0 == p).map(|x| x.1).unwrap_or(f32::NAN);
        // Operator 1 is the sixth in the file.
        assert_eq!([v(o(1, O::R4)), v(o(1, O::LEVEL)), v(o(1, O::COARSE)), v(o(1, O::FINE))], [65.0, 85.0, 8.0, 50.0]);
        assert_eq!([v(o(6, O::R4)), v(o(6, O::LEVEL)), v(o(6, O::COARSE))], [60.0, 90.0, 3.0]);
        assert_eq!(
            [v(o(2, O::BREAK)), v(o(2, O::LEFT_CURVE)), v(o(2, O::RIGHT_CURVE)), v(o(2, O::QUICK)), v(o(2, O::TOUCH)), v(o(2, O::TREMOLO))],
            [60.0, 1.0, 3.0, 4.0, 5.0, 0.43]
        );
        // Algorithm 5 with feedback 6; a full vibrato is an octave; transposed by an octave.
        assert_eq!([v(M + OPS), v(M + 3 * OPS + 2), v(M + 5 * OPS + 4), v(M + 5)], [1.0, 1.0, 1.0, 0.0]);
        assert!((v(M + 5 * OPS + 5) - bank::feedback(6.0)).abs() < 1e-6);
        assert_eq!(
            [v(P::VIBRATO as usize), v(P::TUNE as usize), v(P::RESTART as usize), v(lfo_at(0) + L::MODE as usize)],
            [1.0, 12.0, 1.0, 1.0]
        );
        // And it plays: every setting fits its parameter.
        for (p, x) in &s.values {
            let d = &crate::fm::ALL[*p];
            assert!((d.plain(d.norm(*x, 0), 0) - x).abs() < 0.02 * x.abs().max(1.0), "{} is {x}", d.id);
        }
        let rig = s.values.iter().fold(Rig::new(&SPEC, 48_000.0), |r, (p, x)| r.with(*p, *x));
        let mut rig = rig;
        assert!(rig.note(60, 0.8, 0.5, 0.5).rms() > 0.003);
        assert!(bank::read(&file[..2000]).is_err() && bank::read(b"RIFF").is_err());
    }
}

mod chip {
    use super::{cents, dirt};
    use crate::chip::sound::{DRUMS, chip};
    use crate::chip::{LIST_TABLES, P, SPEC, T, track, track_at};
    use crate::kit::sound::sync;
    use wright_core::harness::{Rig, Sound, check};
    use wright_dsp::hz;

    fn t(k: usize, x: T) -> usize {
        track_at(k - 1) + x as usize
    }

    /// One chip as a steady tone, without the bent mixer.
    fn bare(kind: usize) -> Rig {
        Rig::new(&SPEC, 48_000.0)
            .with(t(1, T::CHIP), kind as f32)
            .with(t(1, T::SUSTAIN), 1.0)
            .with(P::SQUASH, 0.0)
            .with(t(1, T::LEVEL), 0.8)
    }

    fn list(rig: &Rig, which: usize, steps: &[f32], back: f32) {
        let mut data = vec![steps.len() as f32, back];
        data.extend(steps);
        rig.shared.set_array(LIST_TABLES[0][which], data);
    }

    #[test]
    fn passes_the_common_checks() {
        check(&SPEC);
        assert!((SPEC.presets)().len() >= 60);
    }

    #[test]
    fn every_chip_is_in_tune() {
        for kind in [chip::PULSE, chip::STAIRS, chip::WAVE, chip::SAW, chip::TRIANGLE, chip::WIDE, chip::ARCADE, chip::FM2] {
            for key in [33u8, 57, 81] {
                let f = hz(key as f32);
                let got = cents(bare(kind).note(key, 0.8, 1.2, 1.2).cut(0.2, 1.1).pitch_near(f), f);
                assert!(got.abs() < 0.6, "chip {kind}, key {key}: {got:.2} cents");
            }
        }
    }

    #[test]
    fn high_notes_stay_clean() {
        let mut bad = Vec::new();
        for kind in [chip::PULSE, chip::STAIRS, chip::WAVE, chip::SAW, chip::TRIANGLE, chip::WIDE, chip::ARCADE] {
            let got = dirt(&bare(kind).note(100, 0.8, 2.0, 2.0).cut(0.3, 1.8), hz(100.0));
            if got > -55.0 {
                bad.push(format!("chip {kind}: {got:.1} dB"));
            }
        }
        assert!(bad.is_empty(), "{bad:?}");
    }

    #[test]
    fn the_pulse_knows_four_widths() {
        // The overtone at one over the width is missing.
        for (duty, gone) in [(0.1, 8.0), (0.3, 4.0), (0.5, 2.0), (0.9, 4.0)] {
            let s = bare(chip::PULSE).with(t(1, T::DUTY), duty).note(45, 0.8, 1.2, 1.2).cut(0.2, 1.1);
            assert!(s.tone(110.0 * gone) < s.tone(110.0) - 45.0, "width {duty}: {} dB", s.tone(110.0 * gone) - s.tone(110.0));
        }
    }

    /// How often the loudness comes back in a second.
    fn beats(s: &Sound) -> usize {
        let y = s.mono();
        let n = 48;
        let loud: Vec<bool> = y.chunks(n).map(|c| c.iter().fold(0f64, |m, x| m.max(x.abs())) > 0.01).collect();
        loud.windows(2).filter(|w| !w[0] && w[1]).count()
    }

    #[test]
    fn lists_run_with_the_clock() {
        for (tick, wanted) in [(0.0, 25), (1.0, 30), (2.0, 50)] {
            let mut rig = bare(chip::PULSE).with(P::TICK, tick);
            list(&rig, 0, &[15.0, 0.0], 0.0);
            let got = beats(&rig.note(81, 0.8, 1.0, 1.0));
            assert!(got.abs_diff(wanted) <= 1, "clock {tick}: {got} instead of {wanted}");
        }
    }

    #[test]
    fn a_list_of_notes_stays_at_its_end() {
        let mut rig = bare(chip::PULSE).with(t(1, T::SPEED), 6.0);
        list(&rig, 1, &[12.0, 0.0], -1.0);
        let s = rig.note(57, 0.8, 1.0, 1.0);
        let (a, b) = (s.cut(0.01, 0.09), s.cut(0.12, 0.9));
        assert!(a.tone(440.0) > a.tone(220.0) + 20.0 && b.tone(220.0) > b.tone(1.0 + 440.0) + 20.0);
    }

    #[test]
    fn sync_and_ring_listen_to_the_track_before() {
        // The first track is silent but still turns.
        let two = || {
            bare(chip::SAW)
                .with(t(1, T::LEVEL), 0.0)
                .with(t(2, T::ON), 1.0)
                .with(t(2, T::CHIP), chip::SAW as f32)
                .with(t(2, T::SUSTAIN), 1.0)
                .with(t(2, T::SEMI), 7.0)
        };
        let s = two().with(t(2, T::SYNC), 1.0).note(57, 0.8, 1.0, 1.0).cut(0.2, 0.9);
        assert!(s.tone(220.0) > s.tone(hz(64.0)) + 30.0, "sync: {} {}", s.tone(220.0), s.tone(hz(64.0)));
        // A third and not a fifth: with a fifth the third partial of the first track minus the
        // second track falls back onto the note that is to be gone.
        let s = two()
            .with(t(2, T::CHIP), chip::TRIANGLE as f32)
            .with(t(2, T::RING), 1.0)
            .with(t(2, T::SEMI), 4.0)
            .note(57, 0.8, 1.0, 1.0)
            .cut(0.2, 0.9);
        let sum = 220.0 + hz(61.0);
        assert!(s.tone(sum) > s.tone(hz(61.0)) + 30.0, "ring: {} {}", s.tone(sum), s.tone(hz(61.0)));
    }

    #[test]
    fn the_pattern_plays_and_follows_the_key() {
        let mut data = track::empty();
        track::write(&mut data, 0, "A4 . . . E4 . = .");
        for (key, up) in [(60u8, 1.0), (65, 2f32.powf(5.0 / 12.0))] {
            let mut rig = bare(chip::PULSE).with(P::RUN, 2.0).with(P::ROW, sync("1/16")).with(P::LENGTH, 8.0).with(t(1, T::RELEASE), 0.0);
            rig.shared.set_array(track::TABLES[0], data.clone());
            let s = rig.note(key, 0.8, 1.0, 1.4);
            let (a, b) = (s.cut(0.05, 0.45), s.cut(0.55, 0.72));
            assert!(cents(a.pitch_near(440.0 * up), 440.0 * up).abs() < 2.0, "first note, key {key}");
            assert!(b.tone(hz(64.0) * up) > b.tone(440.0 * up) + 20.0, "second note, key {key}");
            assert!(s.cut(0.82, 0.98).peak() < 1e-3, "the end is not kept: {}", s.cut(0.82, 0.98).peak());
            assert!(s.cut(1.1, 1.4).peak() < 1e-3, "it goes on after the key");
        }
    }

    #[test]
    fn all_drums_sound_and_end() {
        for (k, name) in DRUMS.iter().enumerate() {
            let s = bare(chip::DRUMS).note(60 + k as u8, 0.8, 1.0, 1.0);
            assert!(s.cut(0.0, 0.05).peak() > 0.05, "{name} is silent");
            assert!(s.cut(0.6, 1.0).peak() < 1e-3, "{name} does not end");
        }
    }

    #[test]
    fn made_up_patterns_can_be_played() {
        for seed in 1..60 {
            let p = crate::chip::compose(seed * 977, 32, [chip::PULSE, chip::PULSE, chip::STAIRS, chip::DRUMS]);
            assert_eq!(p.len(), track::LEN);
            let notes: Vec<f32> = p.chunks(4).map(|c| c[0]).filter(|n| *n > 0.0).collect();
            assert!(notes.len() > 24 && notes.iter().all(|n| (24.0..=100.0).contains(n)), "seed {seed}: {notes:?}");
        }
    }
}
