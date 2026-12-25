use super::{hosted, largest_step, level};
use crate::curve;
use crate::glitch::chain::{CHAIN, Chain, LINKS, USUAL, led_by};
use crate::glitch::grid::*;
use crate::glitch::{P, SPEC};
use crate::time::length;
use wright_core::Event;
use wright_core::harness::{Rig, Sound, check, noise, sine};

/// Samples from the way in to the way out.
const LATE: usize = 16;

fn rig(rows: &[(usize, &str)]) -> Rig {
    let r = Rig::new(&SPEC, 48_000.0).with(P::FADE, 0.002);
    r.shared.set_array(NAMES[0], scene(rows));
    r
}

#[test]
fn passes_the_common_checks() {
    check(&SPEC);
}

#[test]
fn an_empty_grid_changes_nothing() {
    let mut r = rig(&[]);
    assert_eq!(r.run.latency(), LATE);
    let x = noise(48_000.0, 0.3, 1.0);
    let y = hosted(&mut r, &x, 120.0, 256, 0.0, None);
    for i in LATE..48_000 {
        assert!((y.l[i] - x.l[i - LATE]).abs() < 1e-6 && (y.r[i] - x.r[i - LATE]).abs() < 1e-6, "{i}");
    }
}

/// A tone tells where on the tape it was taken from. `place` gives this place after the start of
/// the block for the time since then, both in samples, or nothing while two heads cross.
fn reads(rows: &[(usize, &str)], set: &[(P, f32)], what: &str, place: impl Fn(f64, f64, f64) -> Option<f64>) {
    let x = sine(48_000.0, 500.0, 0.5, 4.0);
    let wave = |t: f64| 0.5 * (std::f64::consts::TAU * 500.0 * t / 48_000.0).sin();
    for tempo in [63.0f32, 120.0, 174.3] {
        let quarter = 60.0 / tempo as f64 * 48_000.0;
        for block in [32, 113, 512, 2048] {
            let mut r = rig(rows);
            for (p, v) in set {
                r = r.with(*p, *v);
            }
            let y = hosted(&mut r, &x, tempo, block, 0.0, None);
            let (mut worst, mut seen, mut wrong) = ((0f64, 0), 0, Vec::new());
            for i in 200..y.l.len() {
                let c = (i - LATE) as f64;
                // The block covers the steps 4 to 7 of 16.
                let bar = 4.0 * quarter;
                let start = (c / bar).floor() * bar + quarter;
                let e = c - start;
                let want = if e >= 0.5 && e < quarter - 0.5 {
                    seen += 1;
                    place(e, quarter, quarter).map(|p| start + p)
                } else if e < 0.0 || e > quarter + 110.0 {
                    Some(c)
                } else {
                    None
                };
                if let Some(p) = want {
                    let off = (y.l[i] as f64 - wave(p)).abs();
                    if off > worst.0 {
                        worst = (off, i);
                    }
                    if off > 0.002 {
                        wrong.push((i, y.l[i], wave(p)));
                    }
                }
            }
            assert!(seen > 20_000, "{seen}");
            // One sample is worth up to 0.033.
            assert!(
                wrong.is_empty(),
                "{what}, {tempo} beats, blocks of {block}: {worst:?}, {} wrong, first {:?}, last {:?}",
                wrong.len(),
                &wrong[..wrong.len().min(5)],
                wrong.last()
            );
        }
    }
}

#[test]
fn stutters_repeat_exactly_on_the_grid() {
    for (digit, part) in [("3", 0.25), ("6", 1.0 / 12.0), ("7", 0.0625)] {
        reads(&[(STUTTER, &format!("....{digit}---........"))], &[], "stutter", |e, _, q| {
            let len = part * q;
            let x = e % len;
            (x > 97.0 || e < len - 1.0).then_some(x)
        });
    }
}

#[test]
fn slices_reverse_and_speed_read_the_right_place() {
    reads(&[(SLICE, "....2---........")], &[], "slice", |e, _, q| (e > 97.0).then_some(e - 0.75 * q));
    reads(&[(REVERSE, "....1---........")], &[], "reverse", |e, len, _| {
        let n = (e / (len / 2.0)).floor() * len / 2.0;
        (e - n > 97.0).then_some(2.0 * n - e)
    });
    reads(&[(SPEED, "....2---........")], &[], "half speed", |e, _, _| (e > 97.0).then_some(0.5 * e));
    reads(&[(SPEED, "....7---........")], &[], "double speed", |e, len, _| (e > 97.0).then_some(2.0 * e - len));
}

#[test]
fn a_deck_stops_and_a_curve_is_followed() {
    // Speed 1 - u^1.5 is the place u - u^2.5 / 2.5. The level goes down over the last bit.
    reads(&[(TAPE, "....9---........")], &[], "stop", |e, len, _| {
        let u = e / len;
        (e > 97.0 && u < 0.9).then_some(len * (u - u.powf(2.5) / 2.5))
    });
    // Down to a quarter of the reach and back, in straight lines: half as fast, then faster by half.
    // A needle that stands would be silent.
    let points = vec![curve::at(0.0, 1.0), curve::at(0.5, 0.75), curve::at(1.0, 1.0)];
    let x = sine(48_000.0, 500.0, 0.5, 2.0);
    let mut r = rig(&[(SCRATCH, "....0---........")]).with(P::SC_REACH, length("1/4") as f32);
    r.shared.set_array("scratch 1", curve::write(&points));
    let y = hosted(&mut r, &x, 120.0, 256, 0.0, None);
    for e in (200..23_000).step_by(37) {
        let u = e as f64 / 24_000.0;
        let back = 12_000.0 * (0.5 - (u - 0.5).abs());
        let want = 0.5 * (std::f64::consts::TAU * 500.0 * (24_000.0 + e as f64 - back) / 48_000.0).sin();
        assert!((y.l[24_000 + LATE + e] as f64 - want).abs() < 0.01, "{e}: {} instead of {want}", y.l[24_000 + LATE + e]);
    }
}

/// After a jump of the song everything is as if it had been played from there.
#[test]
fn a_jump_of_the_song_is_followed() {
    let rows: &[(usize, &str)] = &[(STUTTER, "..5-....3---...."), (GATE, "....6-6-........"), (REVERSE, ".............0--")];
    let x = noise(48_000.0, 0.2, 5.0);
    let at = 48_128;
    let jumped = hosted(&mut rig(rows), &x, 120.0, 256, 0.0, Some(((at - 100) as f32 / 48_000.0, 41.3)));
    let straight = hosted(&mut rig(rows), &x, 120.0, 256, 41.3 - at as f64 / 24_000.0, None);
    // The reversed block reaches back three steps, so two bars later nothing old is left.
    let far = (at + 24_000..230_000).map(|i| (jumped.l[i] - straight.l[i]).abs()).fold(0f32, f32::max);
    assert!(far < 1e-3, "{far}");
}

#[test]
fn swing_moves_the_second_step() {
    // Full swing: the second step starts after three quarters of the pair.
    let mut r = rig(&[(GATE, ".0")]).with(P::SWING, 1.0).with(P::GA_SOFT, 0.0005);
    let y = hosted(&mut r, &level(48_000.0, 2.0), 120.0, 256, 0.0, None);
    // The step from 9000 to 12000 is open for its first twentieth.
    let down = (60_000 + 200..72_000).find(|i| y.l[*i] < 0.25).unwrap() - 60_000 - LATE;
    assert!((down as i32 - 9150).abs() < 4, "{down}");
}

#[test]
fn nothing_clicks() {
    let x = sine(48_000.0, 60.0, 0.4, 4.0);
    let own = largest_step(&x.l);
    for (rows, set, fastest) in [
        (&[(STUTTER, "3-5-7-9-3-5-7-9-")][..], &[][..], 1.0),
        (&[(STUTTER, "..5-....3---...."), (SLICE, "2..5...3....1..7"), (REVERSE, "4---1---........")], &[], 1.0),
        (&[(TAPE, "....9---5---....")], &[(P::TA_KIND, 0.0)], 1.0),
        (&[(TAPE, "....9---5---....")], &[(P::TA_KIND, 1.0)], 2.0),
        (&[(TAPE, "....9---5---....")], &[(P::TA_KIND, 2.0)], 3.0),
        (&[(SPEED, "0---7---9---5-6-")], &[], 4.0),
        (&[(SCRATCH, "2---2---2---2---")], &[], 1.0),
        (&[(GATE, "4-6-2-8-....9---")], &[(P::GA_SOFT, 0.003)], 1.0),
        (&[(PITCH, "8---1---9---0---")], &[], 4.0),
        (&[(FILTER, "2.5.7---1-9-4---"), (SWIRL, "2---....7---.5-.")], &[(P::FI_PEAK, 0.0), (P::SW_FEED, 0.0)], 1.5),
    ] {
        let mut r = rig(rows).with(P::FADE, 0.003);
        for (p, v) in set {
            r = r.with(*p, *v);
        }
        let y = hosted(&mut r, &x, 128.0, 480, 0.0, None);
        // Heads cross within 144 samples, and at most two of the way lie on one of them.
        let most = largest_step(&y.l[4800..]);
        let place = y.l.windows(2).skip(4800).position(|w| (w[1] - w[0]).abs() == most);
        assert!(most < fastest * own + 2.0 * 0.8 / 144.0, "{rows:?} {set:?}: {most} against {own} at {place:?} after 4800");
    }
}

/// Steps that are silent, one number for each step.
fn silent(r: &mut Rig) -> Vec<bool> {
    let y = hosted(r, &level(48_000.0, 16.0), 120.0, 512, 0.0, None);
    (0..128).map(|k| y.l[k * 6000 + LATE + 4500] < 0.1).collect()
}

#[test]
fn the_dice_are_fair_and_remember() {
    let make = |chance: f32, seed: f32, fresh: f32| {
        silent(&mut rig(&[(GATE, "0")]).with(P::CH6, chance).with(P::SEED, seed).with(P::FRESH, fresh))
    };
    let count = |s: &[bool]| s.iter().filter(|x| **x).count();
    assert_eq!(count(&make(0.0, 1.0, 1.0)), 0);
    assert_eq!(count(&make(1.0, 1.0, 1.0)), 128);
    let half = make(0.5, 7.0, 1.0);
    assert!((45..83).contains(&count(&half)), "{}", count(&half));
    assert_eq!(half, make(0.5, 7.0, 1.0));
    assert_ne!(half, make(0.5, 8.0, 1.0));
    assert_ne!(half[..16], half[16..32]);
    let same = make(0.5, 7.0, 0.0);
    assert_eq!(same[..16], same[16..32]);
}

#[test]
fn notes_and_rounds_choose_the_scene() {
    let make = |mode: f32, starts: f32| {
        let r = rig(&[]).with(P::NOTE, mode).with(P::STARTS, starts);
        r.shared.set_array(NAMES[2], scene(&[(GATE, "0")]));
        r
    };
    let x = level(48_000.0, 3.0);
    let on = |t| (t, Event::On { key: 62, ch: 0, vel: 0.8 });
    let off = |t| (t, Event::Off { key: 62, ch: 0, vel: 0.0 });
    let quiet = |y: &Sound, s: f32| y.l[(s * 48_000.0) as usize + LATE + 4500] < 0.1;
    // Chosen until something else is chosen.
    let y = make(1.0, 1.0).play(&[on(0.51), off(0.7)], 3.0, Some(&x));
    assert!(!quiet(&y, 0.25) && quiet(&y, 0.625) && quiet(&y, 2.5));
    // From the next bar on.
    let y = make(1.0, 3.0).play(&[on(0.51), off(0.7)], 3.0, Some(&x));
    assert!(!quiet(&y, 1.75) && quiet(&y, 2.0));
    // Only while the key is held.
    let y = make(2.0, 0.0).play(&[on(0.5), off(1.5)], 3.0, Some(&x));
    assert!(!quiet(&y, 0.25) && quiet(&y, 0.75) && !quiet(&y, 1.75));
    // Scenes one after the other: the third round is the third scene.
    let mut r = make(0.0, 0.0).with(P::ORDER, 1.0).with(P::LAST, 3.0).with(P::STEPS_, 0.0);
    let y = hosted(&mut r, &level(48_000.0, 6.0), 120.0, 512, 0.0, None);
    assert!(!quiet(&y, 1.0) && quiet(&y, 2.0) && !quiet(&y, 3.0) && quiet(&y, 5.0));
}

#[test]
fn the_pitch_lane_moves_by_what_it_says() {
    for (digit, up) in [("8", 12.0f32), ("1", -12.0), ("7", 7.0), ("3", -5.0)] {
        let x = sine(48_000.0, 330.0, 0.3, 3.0);
        let y = hosted(&mut rig(&[(PITCH, digit)]), &x, 120.0, 256, 0.0, None).cut(1.0, 3.0);
        let f = 330.0 * (up / 12.0).exp2();
        let (got, was, left) = (y.tone(f), x.tone(330.0), y.tone(330.0));
        assert!((got - was).abs() < 2.0, "{up}: {got} dB instead of {was}");
        assert!(left < got - 24.0, "{up}: {left} dB of the old tone are left");
    }
}

/// The echo comes after exactly its length, first on the left, then on the right.
#[test]
fn the_echo_is_in_time() {
    let mut x = level(48_000.0, 3.0);
    x.l.fill(0.0);
    x.r.fill(0.0);
    x.l[10_000..10_024].fill(0.5);
    x.r[10_000..10_024].fill(0.5);
    let y = hosted(&mut rig(&[(ECHO, "9")]).with(P::EC_TONE, 1.0), &x, 120.0, 512, 0.0, None);
    let top = |z: &[f32], from: usize| (from..from + 12_000).max_by(|a, b| z[*a].abs().total_cmp(&z[*b].abs())).unwrap();
    let (first, second) = (top(&y.l, 22_000), top(&y.r, 40_000));
    // The middle of the click is 12 samples after its start; the filters round it off a little.
    assert!((first as i32 - (10_012 + LATE as i32 + 18_000)).abs() < 14, "{first}");
    assert!((second as i32 - first as i32 - 18_000).abs() < 14, "{second}");
}

fn ordered(r: Rig, c: &Chain) -> Rig {
    r.shared.set_array(CHAIN, c.write());
    r
}

/// Some ways through the effects that differ as much as possible.
fn chains() -> Vec<Chain> {
    let mut rng = wright_dsp::Rng::new(21);
    let mut all = vec![
        USUAL,
        Chain { links: [7, 6, 5, 4, 3, 2, 1, 0], through: true },
        led_by(&["Pitch"]),
        led_by(&["Gate"]),
        led_by(&["Room", "Echo", "Gate"]),
    ];
    for _ in 0..5 {
        let mut c = USUAL;
        for k in 0..LINKS {
            c = c.moved(k, (rng.unit() * LINKS as f32) as usize % LINKS);
        }
        all.push(c);
    }
    all
}

/// Whatever the order is, nothing happens without blocks, and the delay stays the same.
#[test]
fn every_order_is_clean_and_equally_late() {
    let x = noise(48_000.0, 0.3, 0.5);
    for c in chains() {
        let mut r = ordered(rig(&[]), &c);
        assert_eq!(r.run.latency(), LATE);
        let y = hosted(&mut r, &x, 120.0, 256, 0.0, None);
        for i in LATE..24_000 {
            assert!((y.l[i] - x.l[i - LATE]).abs() < 1e-6 && (y.r[i] - x.r[i - LATE]).abs() < 1e-6, "{c:?}: {i}");
        }
    }
}

/// One lane alone sounds the same at every place, and stays on the grid to the sample.
#[test]
fn a_lane_keeps_its_time_at_every_place() {
    let x = noise(48_000.0, 0.3, 2.0);
    for rows in [[(STUTTER, "..5-....3---....")], [(REVERSE, "....1---........")], [(GATE, "4-6-2-8-....9---")]] {
        let usual = hosted(&mut rig(&rows), &x, 97.0, 256, 0.0, None);
        for c in chains() {
            let y = hosted(&mut ordered(rig(&rows), &c), &x, 97.0, 256, 0.0, None);
            let far = (100..96_000).map(|i| ((y.l[i] - usual.l[i]).abs(), i)).fold((0f32, 0), |a, x| if x.0 > a.0 { x } else { a });
            // An edge may fall one sample to the side where it lies between two of them.
            assert!(far.0 < 0.3 / 97.0 * 2.0 + 1e-3, "{rows:?} in {c:?}: {far:?}");
        }
    }
}

/// What stands later works on what stands before it: a gate behind the room cuts the ringing, a
/// stutter behind the room repeats it.
#[test]
fn the_order_is_heard() {
    let mut x = noise(48_000.0, 0.3, 3.0);
    // Only the first quarter sounds.
    x.l[24_000..].fill(0.0);
    x.r[24_000..].fill(0.0);
    let rows: &[(usize, &str)] = &[(ROOM, "9---............"), (GATE, "........0---....")];
    let ring = |c: &Chain| {
        let y = hosted(&mut ordered(rig(rows).with(P::RO_TIME, 6.0), c), &x, 120.0, 256, 0.0, None);
        // Within the closed part of a step, and long after the sound.
        (y.cut(1.30, 1.37).rms(), y.cut(0.7, 0.9).rms())
    };
    let ((shut, open), (cut, before)) = (ring(&USUAL), ring(&led_by(&["Room"])));
    assert!(shut > 0.5 * open * 0.3 && open > 0.005, "the room falls silent by itself: {shut} {open}");
    assert!(cut < shut * 0.01 && before > 0.5 * open, "{cut} is left of {shut}, before {before} and {open}");

    let rows: &[(usize, &str)] = &[(ROOM, "9---............"), (STUTTER, "....1-----------")];
    let make = |c: &Chain| hosted(&mut ordered(rig(rows).with(P::RO_TIME, 6.0), c), &x, 120.0, 256, 0.0, None);
    let again = |y: &Sound| {
        // The second repetition against the first one.
        let (a, b) = (&y.l[24_300..35_000], &y.l[36_300..47_000]);
        let e: f32 = a.iter().zip(b).map(|(a, b)| (a - b) * (a - b)).sum();
        e / a.iter().map(|a| a * a).sum::<f32>()
    };
    let (usual, turned) = (again(&make(&USUAL)), again(&make(&led_by(&["Room"]))));
    assert!(turned < 1e-6 && usual > 0.5, "{turned} {usual}");
}

/// Side by side the room hears nothing of the echo, one after the other it does.
#[test]
fn echo_and_room_side_by_side_or_in_a_row() {
    let mut x = level(48_000.0, 3.0);
    for (i, x) in x.l.iter_mut().chain(&mut x.r).enumerate() {
        *x = if i % 144_000 < 3000 { 0.5 * (i as f32 * 0.06).sin() } else { 0.0 };
    }
    // The room is open only when the echo comes back.
    let rows: &[(usize, &str)] = &[(ECHO, "9..............."), (ROOM, "..999999999999..")];
    let make = |links: &[&str], through: bool, wet: f32| {
        let c = Chain { through, ..led_by(links) };
        let r = rig(rows).with(P::EC_FEED, 0.0).with(P::RO_MIX, wet);
        hosted(&mut ordered(r, &c), &x, 120.0, 256, 0.0, None)
    };
    let room = |links: &[&str], through: bool| {
        let (wet, dry) = (make(links, through, 1.0), make(links, through, 0.0));
        wet.l.iter().zip(&dry.l).map(|(a, b)| (a - b).abs()).fold(0f32, f32::max)
    };
    assert!(room(&[], false) < 1e-6 && room(&["Room", "Echo"], false) < 1e-6);
    assert!(room(&[], true) > 0.02, "{}", room(&[], true));
    // With something between them they always follow each other.
    assert!(room(&["Echo"], false) > 0.02, "{}", room(&["Echo"], false));
}

#[test]
fn another_order_does_not_click() {
    let x = sine(48_000.0, 60.0, 0.4, 0.5);
    let own = largest_step(&x.l);
    let mut r = rig(&[(FILTER, "5---------------"), (ECHO, "9---------------"), (CRUSH, "0---------------")]).with(P::CR_BITS, 16.0);
    let mut last = 0.0;
    for c in chains() {
        r = ordered(r, &c);
        let y = hosted(&mut r, &x, 120.0, 256, 0.0, None).l;
        let top = y.iter().fold(0f32, |a, x| a.max(x.abs()));
        // The old order goes out within 6 ms, which are 288 samples, and up to four parts fade by it.
        let most = largest_step(&y).max((y[0] - last).abs());
        assert!(most < 2.0 * own + 4.0 * top / 288.0, "{c:?}: {most} against {own}, top {top}");
        last = y[y.len() - 1];
    }
}

#[test]
fn all_orders_stay_in_bounds() {
    let x = noise(48_000.0, 0.3, 1.5);
    let rows: &[(usize, &str)] = &[
        (STUTTER, "..5-....3---...."),
        (SCRATCH, "....0---........"),
        (GATE, "....6-6-........"),
        (PITCH, "8-1-....9---0---"),
        (CRUSH, "9---....5---...."),
        (FILTER, "2.5.7---1-9-4---"),
        (SWIRL, "2---....7---.5-."),
        (ECHO, "9---9---9---9---"),
        (ROOM, "9---9---9---9---"),
    ];
    for c in chains() {
        for set in [0.2, 1.0] {
            let r = rig(rows).with(P::EC_FEED, set).with(P::SW_FEED, set).with(P::FI_PEAK, set).with(P::CR_PUSH, set).with(P::RO_MIX, set);
            let y = hosted(&mut ordered(r, &c), &x, 140.0, 113, 0.0, None);
            assert!(y.is_finite() && y.peak() < 8.0, "{c:?} at {set}: {}", y.peak());
        }
    }
}

/// The hand on the mouse: a link is dragged to the front, sent back by its arrow, and the usual
/// order comes back.
#[test]
fn links_are_dragged_in_the_window() {
    use wright_core::face::{Pos2, Vec2, vec2};
    use wright_core::harness::Loose;
    use wright_core::offscreen::Offscreen;
    use wright_core::ui::{HEAD, Window, fonts};
    let r = rig(&[]);
    let defs = r.run.defs.clone();
    let mut link = Loose::new(&defs);
    let mut window = Window::new(&SPEC, r.shared.clone(), defs);
    let mut off = Offscreen::new(Window::size(&SPEC), 1.0);
    off.ctx.set_fonts(fonts());
    let mut frame = |events: Vec<egui::Event>| {
        off.frame(0.05, events, |ui| window.show(ui, &mut link));
    };
    let spot = |x: f32| Pos2::new(x, HEAD + 107.0);
    let button = |pos: Pos2, pressed: bool| egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::default(),
    };
    let order = || Chain::read(&r.shared.array(CHAIN).unwrap_or_default());
    let mut drag = |from: f32, by: &[f32]| {
        frame(vec![egui::Event::PointerMoved(spot(from))]);
        frame(vec![button(spot(from), true)]);
        for d in by {
            frame(vec![egui::Event::PointerMoved(spot(from) + vec2(*d, 3.0))]);
        }
        let end = spot(from) + by.last().map_or(Vec2::ZERO, |d| vec2(*d, 3.0));
        frame(vec![button(end, false)]);
        frame(Vec::new());
    };
    // The middle of the last one, far to the left.
    drag(1144.0, &[-20.0, -300.0, -980.0]);
    assert_eq!(order(), led_by(&["Room"]));
    // The arrow to the right on what is first now.
    drag(279.0, &[]);
    assert_eq!(order(), led_by(&["Cuts", "Room"]));
    drag(124.0, &[]);
    assert_eq!(order(), USUAL);
    // The sign between echo and room.
    drag(1079.0, &[]);
    assert_eq!(order(), Chain { through: true, ..USUAL });
}
