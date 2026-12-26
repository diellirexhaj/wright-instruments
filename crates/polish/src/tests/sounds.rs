//! The sounds for the parts of a beat: each one is played with a source that resembles what it is
//! for, and has to do what its name says.

use super::sources::{Case, From::*, Wish::*, beside, check, near_copies, on};
use crate::{clear, ess, fizz, punch, room, wide};
use wright_core::harness::Sound;
use wright_dsp::to_db;

/// Average and peak in dB. The meters of loudness are in another crate.
fn loud(s: &Sound) -> (f32, f32) {
    (to_db(s.rms()), to_db(s.peak()))
}

/// Number of sounds that were there before.
const CLEAR_FROM: usize = 32;
const ROOM_FROM: usize = 32;
const ESS_FROM: usize = 30;
const PUNCH_FROM: usize = 36;
const WIDE_FROM: usize = 35;
const FIZZ_FROM: usize = 34;

const CLEAR: &[Case] = &[
    on("808, booming notes", Eight, &[Loudest(55.0, -9.0, -1.0), Still(500.0)]),
    on("Reese bass, howl out", Reese, &[Down(700.0, 1.0), Still(55.0)]),
    on("Pluck bass, sweet tips", Pluck, &[Loudest(1800.0, -12.0, -1.0), Still(55.0)]),
    on("Bass guitar, fret clank", BassGuitar, &[Loudest(2400.0, -14.0, -1.0), Still(82.0)]),
    on("Harsh hats", Hats, &[Loudest(3650.0, -18.0, -3.0), Loudest(5230.0, -18.0, -3.0), Level(-7.0, -0.2)]),
    on("Breakbeat, no ringing skins", Break, &[Loudest(880.0, -12.0, -1.0), Still(55.0)]),
    on("Drum bus, sweet and loud", Kit, &[Loudest(5000.0, -8.0, -0.5), Still(55.0)]),
    on("Kick, box out", Kick, &[Loudest(340.0, -14.0, -1.5), Still(50.0)]),
    on("Electric piano, softer bell", Tines, &[Down(3100.0, 1.5), Still(300.0)]),
    on("Saxophone, smooth reed", Sax, &[Loudest(2750.0, -12.0, -1.5), Still(220.0)]),
    on("Saxophone, honk out", Sax, &[Down(1150.0, 2.0), Still(4500.0)]),
    on("Pads, softer cloud", Pad, &[Level(-7.0, -0.5)]),
    on("Lead synth, no pain", Lead, &[Loudest(3300.0, -12.0, -2.0), Still(440.0)]),
    on("Strings, many bows", Strings, &[Loudest(3000.0, -10.0, -1.0), Still(220.0)]),
    on("Clean guitar, glassy tips", Acoustic, &[Loudest(5000.0, -12.0, -1.0), Still(220.0)]),
    on("Rap, hard consonants", Rap, &[Loudest(7000.0, -12.0, -1.5), Still(200.0)]),
    on("Rap, chest and box", Rap, &[Loudest(380.0, -10.0, -1.0), Still(3000.0)]),
    on("Sung voice, loud notes", Sung, &[Loudest(2600.0, -9.5, -1.0), Still(300.0)]),
    on("Backing voices, soft block", Backing, &[Loudest(2600.0, -12.0, -1.5), Level(-7.0, -0.3)]),
    on("Voice-over, clean and close", Speech, &[Loudest(7000.0, -8.0, -0.7), Level(-4.0, 0.1)]),
    on("Cheap microphone", Speech, &[Loudest(3400.0, -12.0, -1.5), Level(-7.0, -0.2)]),
    on("Trap, sharp top calmed", Trap, &[Loudest(9000.0, -8.0, -0.7), Still(55.0)]),
    on("Club, loud but soft", Club, &[Loudest(2800.0, -5.5, -0.4), Still(55.0)]),
    on("Film, no needles", Film, &[Level(-5.0, -0.1), Still(80.0)]),
    on("Room recording, less box", Band, &[Down(480.0, 1.0), Still(6000.0)]),
    on("Sample from a record, less grain", Soft, &[Loudest(9000.0, -14.0, -1.5), Still(200.0)]),
    beside("Snare through the synths", Pad, Snare, &[Bows(700.0, -12.5, -1.5)]),
    beside("Solo over the choir", Choir, Sax, &[Bows(700.0, -12.5, -1.0)]),
    on("Frozen glass", Tines, &[Level(-10.0, 4.0)]),
];

const ROOM: &[Case] = &[
    beside("Sample under the rap", Soft, Rap, &[Bows(1000.0, -14.0, -1.5), Still(80.0)]),
    beside("Pads under a singer", Pad, Sung, &[Bows(700.0, -12.5, -2.0)]),
    beside("Piano under a singer", Piano, Sung, &[Bows(700.0, -12.0, -1.0), Still(9000.0)]),
    beside("Strings under speech", Strings, Speech, &[Bows(1000.0, -16.0, -3.0)]),
    beside("Backing voices under the lead", Backing, Sung, &[Bows(1200.0, -9.5, -1.0)]),
    beside("Reverb out of the words", Choir, Rap, &[Bows(1000.0, -20.0, -4.0)]),
    beside("Kick before 808", Eight, Kick, &[Bows(55.0, -30.0, -6.0), Still(1000.0)]),
    beside("808 before a Reese bass", Reese, Eight, &[Bows(55.0, -40.0, -8.0), Still(1000.0)]),
    beside("Kick before a pluck bass", Pluck, Kick, &[Bows(80.0, -16.5, -3.0), Still(2000.0)]),
    beside("House kick, bass bows deep", Reese, Kick, &[Bows(110.0, -18.5, -5.0)]),
    beside("Bass before the piano's left hand", Piano, BassGuitar, &[Bows(130.0, -12.5, -1.0), Still(2000.0)]),
    beside("Kick before a breakbeat", Break, Kick, &[Bows(55.0, -24.5, -3.0), Still(3000.0)]),
    beside("Clap before the pads", Pad, Clap, &[Bows(1500.0, -20.0, -3.0), Still(175.0)]),
    beside("Saxophone before the keys", Tines, Sax, &[Bows(500.0, -14.0, -1.0)]),
    beside("Brass stabs before the strings", Strings, Brass, &[Bows(900.0, -14.5, -2.0)]),
    beside("Drums before a wall of guitars", Electric, Kit, &[Bows(300.0, -10.5, -1.0)]),
    beside("Hi-hats before the air", Strings, Hats, &[Bows(9000.0, -20.0, -2.0), Still(1000.0)]),
    beside("Bass jumps with the kick", Eight, Kick, &[Bows(55.0, 1.5, 6.5), Still(1000.0)]),
    beside("Strings swell with the singer", Strings, Sung, &[Level(0.7, 8.0)]),
    beside("Room answers the drums", Pad, Kit, &[Level(1.0, 12.0)]),
    beside("Shimmer rides the hats", Strings, Hats, &[Bows(9000.0, 1.5, 12.5), Still(1000.0)]),
    on("Reese bass, calm and thick", Reese, &[Level(-5.0, 4.0), Even(0.2, 9.0)]),
    on("Strings, even carpet", Strings, &[Level(-6.0, 4.0), Even(0.3, 12.0)]),
    on("Whole mix, softer peaks", Band, &[Level(-3.0, 1.5)]),
    on("Hard hats, soft again", Hats, &[Loudest(9000.0, -12.5, -2.0)]),
    beside("Silence on every kick", Pad, Kick, &[Bows(300.0, -48.5, -12.0)]),
    beside("Sides dance, middle stands", Pad, Kick, &[Bows(700.0, -24.0, -1.0), Mono(-1.5, 0.5)]),
    beside("Highs breathe, lows stay", Pad, Kick, &[Bows(2500.0, -20.5, -4.0), Still(175.0)]),
    beside("Every second band", Band, Vocals, &[Level(-12.0, -0.5)]),
];

const ESS: &[Case] = &[
    on("Rap, spitting s", Rap, &[Loudest(7500.0, -13.5, -5.0), Still(1000.0)]),
    on("Rap, t and k too", Rap, &[Loudest(7500.0, -7.5, -3.0), Still(700.0)]),
    on("R&B, silk", Sung, &[Loudest(7500.0, -6.5, -2.0), Still(500.0)]),
    on("Loud chorus", Sung, &[Loudest(7500.0, -11.5, -4.0), Still(500.0)]),
    on("Ad-libs before a long echo", Adlib, &[Loudest(7500.0, -22.5, -8.0), Still(500.0)]),
    on("Backing voices, hardly an s", Backing, &[Loudest(7500.0, -20.5, -7.0), Still(500.0)]),
    on("Vocal bus, last net", Vocals, &[Loudest(7500.0, -5.5, -1.5), Still(1000.0)]),
    on("Old ballad, dark plate", Sung, &[Loudest(7500.0, -10.5, -4.0), Still(500.0)]),
    on("Voice-over, dry studio", Speech, &[Loudest(7500.0, -8.5, -3.0), Breath(-15.0, -4.0), Still(700.0)]),
    on("Interview on the street", Speech, &[Loudest(7500.0, -10.5, -4.0), Loudest(3500.0, -10.5, -0.7)]),
    on("Film dialogue, untouched feel", Speech, &[Loudest(7500.0, -5.5, -2.0), Breath(-5.0, -1.0), Still(700.0)]),
    on("Shouted characters", Adlib, &[Loudest(3000.0, -12.5, -1.5), Loudest(7500.0, -14.0, -3.0)]),
    on("Audio book, breaths stay soft", Speech, &[Loudest(7500.0, -7.5, -2.5), Breath(-9.0, -1.5)]),
    on("Before a hard compressor", Rap, &[Loudest(7500.0, -10.5, -4.0), Breath(-21.0, -2.0)]),
    on("Rap, everything in order", Rap, &[Loudest(7500.0, -14.0, -4.0), Loudest(3500.0, -8.0, -0.5)]),
    on("Mouth too near, thumps out", Speech, &[Loudest(55.0, -20.5, -3.0), Still(1000.0)]),
    on("Honk of loud vowels", Rap, &[Loudest(1100.0, -7.5, -1.0), Still(7500.0)]),
    on("Saxophone, less reed", Sax, &[Loudest(5000.0, -6.5, -1.0), Still(500.0)]),
    on("Strings, less rosin", Strings, &[Loudest(3500.0, -7.5, -1.0), Still(300.0)]),
    on("Acoustic guitar, softer pick", Acoustic, &[Loudest(7500.0, -9.5, -2.0), Still(300.0)]),
    on("Hats inside a breakbeat", Break, &[Loudest(11_000.0, -9.5, -2.0), Still(500.0)]),
    on("Snare, thinner wires", Snare, &[Loudest(6000.0, -8.5, -2.0), Still(190.0)]),
    on("Distorted guitar, less wasps", Electric, &[Loudest(5000.0, -8.5, -2.0), Still(300.0)]),
    on("Lead synth, only the sting", Lead, &[Loudest(4000.0, -9.5, -2.0), Still(700.0)]),
    on("Trap master, hats and s", Trap, &[Loudest(9000.0, -4.5, -1.0), Still(500.0)]),
    on("Only the edge", Rap, &[Level(-60.0, -5.0)]),
];

const PUNCH: &[Case] = &[
    on("Trap drums, hard fronts", Kit, &[Snap(2.0, 14.0), Level(-4.0, 3.0)]),
    on("House drums, round", Kit, &[Down(5000.0, 0.8), Level(-3.0, 4.0)]),
    on("Breakbeat, ghosts louder", Break, &[Snap(-16.0, -1.0), Even(0.5, 14.0)]),
    on("Drum and bass, whip", Break, &[Snap(0.5, 14.0), Up(3000.0, 0.7)]),
    on("Lo-fi drums, no fronts", Kit, &[Snap(-16.0, -4.0), Down(5000.0, 1.5)]),
    on("808 with a knock", Eight, &[Snap(1.0, 14.0), Level(-3.0, 3.0)]),
    on("808, shorter", Eight, &[Tail(-24.0, -1.5), Level(-12.0, -1.0)]),
    on("Trap kick, all front", Kick, &[Snap(3.0, 30.0), Tail(-30.0, -3.0)]),
    on("House kick, soft beater", Kick, &[Down(4000.0, 3.0), Level(-3.0, 4.0)]),
    on("Clap, dry as paper", Clap, &[Tail(-30.0, -4.0)]),
    on("Snare, only the crack", Snare, &[Snap(4.0, 34.0)]),
    on("Shaker, softer hand", Hats, &[Snap(-18.0, -3.0), Level(-5.0, 4.0)]),
    on("Tom, tone sings on", Toms, &[Tail(2.0, 14.0), Level(-2.0, 6.0)]),
    on("808 boom under a weak kick", Kick, &[Level(-1.0, 7.0), Tail(1.0, 24.0)]),
    on("Kick under a breakbeat", Break, &[Up(50.0, 1.0)]),
    on("Rim on top of the snare", Snare, &[Up(1700.0, 1.0)]),
    on("Clap instead of the snare", Snare, &[Down(190.0, 8.0), Level(-7.0, 7.0)]),
    on("Pluck bass, more pluck", Pluck, &[Snap(2.0, 16.0), Up(2000.0, 1.5)]),
    on("Pluck bass, longer notes", Pluck, &[Tail(2.0, 18.0)]),
    on("Reese bass, notes hit", Reese, &[Snap(1.5, 14.0)]),
    on("Piano, harder hammers", Piano, &[Snap(0.7, 14.0)]),
    on("Electric piano, bark first", Tines, &[Snap(1.0, 16.0)]),
    on("Funk guitar, snappy", Acoustic, &[Snap(2.0, 24.0), Tail(-24.0, -1.0)]),
    on("Brass, short stabs", Brass, &[Tail(-24.0, -1.0)]),
    on("Saxophone, softer tongue", Sax, &[Snap(-16.0, -1.0)]),
    on("Lead synth, clicks at the front", Lead, &[Snap(1.5, 18.0)]),
    on("Rap, hard consonants eased", Rap, &[Level(-3.0, 0.5), Still(300.0)]),
    on("Drum bus, tips off", Kit, &[Crest(-12.0, -3.0), Level(-1.0, 7.0)]),
];

const WIDE: &[Case] = &[
    on("House, sides over the kick", Club, &[Wide(55.0, -60.0, -20.0), Mono(-1.0, 1.0)]),
    on("Lo-fi, nearly one speaker", Soft, &[Wide(500.0, -60.0, -8.0), Mono(-1.0, 1.0)]),
    on("Film, wide and low", Film, &[Wide(400.0, -8.0, 6.0), Level(-1.0, 4.0)]),
    on("Rock, guitars pushed out", Band, &[Wide(1800.0, -10.0, 12.0), Mono(-2.5, 1.0)]),
    on("Choir from one voice", Sung, &[Wide(1100.0, -8.0, 4.0), Mono(-4.0, 1.5), Level(-3.0, 3.0)]),
    on("Strings from one line", Lead, &[Wide(2000.0, -9.0, 4.0), Mono(-4.0, 1.5), Level(-3.0, 3.0)]),
    on("Saxophone, two microphones", Sax, &[Wide(1200.0, -16.0, 0.0), Mono(-3.0, 1.0)]),
    on("Lead synth, doubled", Lead, &[Wide(2000.0, -9.0, 4.0), Mono(-4.0, 1.5)]),
    on("Old sample opens", Rap, &[Wide(2000.0, -14.0, 1.0), Wide(120.0, -60.0, -15.0), Mono(-3.0, 1.0)]),
    on("Breakbeat, spread and tight", Break, &[Wide(3000.0, -14.0, 1.0), Wide(55.0, -60.0, -20.0)]),
    on("Reese bass, wide growl", Reese, &[Wide(800.0, -12.0, 4.0), Wide(55.0, -60.0, -18.0)]),
    on("Pluck bass, tips to the sides", Pluck, &[Wide(2000.0, -12.0, 4.0), Wide(82.0, -60.0, -18.0)]),
    on("Hi-hats, a bit to the right", Hats, &[Lean(2.0, 14.0), Level(-4.0, 3.0)]),
    on("Clap from wall to wall", Clap, &[Wide(2000.0, -9.0, 4.0), Mono(-4.0, 1.5)]),
    on("Snare in a small room", Snare, &[Wide(2000.0, -24.0, 2.0), Level(-3.0, 3.0), Mono(-3.0, 3.0)]),
    on("Electric piano, swaying", Tines, &[Wide(300.0, -12.0, 4.0), Level(-3.0, 3.0)]),
    on("Backing voices, middle is free", Backing, &[Wide(700.0, 0.0, 20.0), Level(-5.0, 3.0)]),
    on("Rap double, both ears", Rap, &[Wide(700.0, -7.0, 8.0), Mono(-9.0, 0.0), Level(-4.0, 3.0)]),
    on("Ad-libs at the left ear", Adlib, &[Lean(-30.0, -4.0), Level(-5.0, 3.0)]),
    on("Brass across the stage", Brass, &[Wide(1000.0, -10.0, 4.0), Mono(-3.0, 1.0)]),
    on("Pad, very wide and low cut", Pad, &[Wide(1000.0, 0.0, 18.0), Level(-3.0, 4.0)]),
    on("Behind the band", Sax, &[Wide(1000.0, -16.0, 4.0), Down(5000.0, 1.0)]),
    on("Right behind you", Adlib, &[Lean(2.0, 20.0)]),
    on("Turned to the right", Tines, &[Lean(1.0, 14.0), Level(-1.0, 1.0)]),
    on("Hollow middle filled", Pad, &[Mono(2.0, 4.0), Level(-3.0, 3.0)]),
    on("Mud out of the sides", Pad, &[Down(320.0, 1.5), Mono(-0.5, 0.5)]),
    on("Underwater round trip", Tines, &[Down(3100.0, 2.0), Wide(300.0, -9.0, 5.0)]),
    on("Voices from the corners", Rap, &[Wide(1100.0, 3.0, 24.0), Level(-6.0, 4.0)]),
];

const FIZZ: &[Case] = &[
    on("Trap, sizzle on top", Trap, &[Up(12_000.0, 0.7), Still(500.0)]),
    on("Club, lows you can feel", Club, &[Up(27.0, 3.0), Level(-3.0, 3.0)]),
    on("R&B, lamp in the corner", Soft, &[Up(14_000.0, 0.7), Level(-2.0, 2.0)]),
    on("Rap, every word", Rap, &[Up(5000.0, 0.7), Still(300.0)]),
    on("808 on small speakers", Eight, &[Up(220.0, 1.0), Level(-6.0, 3.0)]),
    on("808 with fur", Eight, &[Up(400.0, 1.0), Level(-3.0, 3.0)]),
    on("Reese bass, teeth", Reese, &[Up(3000.0, 3.0), Level(-2.5, 3.0)]),
    on("Pluck bass, bite", Pluck, &[Up(4000.0, 2.0), Still(82.0)]),
    on("Bass guitar, old amplifier", BassGuitar, &[Up(1500.0, 1.0), Level(-3.0, 3.0)]),
    on("Snare, brighter wires", Snare, &[Up(11_000.0, 0.7), Level(-2.0, 2.5)]),
    on("Clap, bright paper", Clap, &[Up(7000.0, 0.7), Level(-2.0, 2.5)]),
    on("Hi-hats, silver", Hats, &[Up(15_000.0, 1.0), Level(-2.0, 3.0)]),
    on("Breakbeat, crunchy", Break, &[Up(2000.0, 0.5), Level(-2.0, 3.0)]),
    on("Piano, harder hammers", Piano, &[Up(5000.0, 1.0), Still(220.0)]),
    on("Electric piano, hot valves", Tines, &[Up(1300.0, 1.0), Level(-2.0, 3.0)]),
    on("Strings, more rosin", Strings, &[Up(4000.0, 0.5), Still(300.0)]),
    on("Brass, polished", Brass, &[Up(7000.0, 0.7), Still(300.0)]),
    on("Saxophone, breath and smoke", Sax, &[Up(6000.0, 0.5), Level(-1.5, 2.5)]),
    on("Choir, light from above", Choir, &[Up(12_000.0, 2.0), Still(500.0)]),
    on("Lead synth, laser", Lead, &[Up(12_000.0, 2.0), Level(-2.0, 3.0)]),
    on("Sampler from the eighties", Break, &[Up(9000.0, 0.3), Level(-2.0, 3.0)]),
    on("Speaker about to give up", Kit, &[Level(-3.0, 4.0), Up(500.0, 2.0)]),
];

#[test]
fn clear_sounds_do_what_they_say() {
    check(&clear::SPEC, CLEAR_FROM, &[], CLEAR, &[], 0, loud);
}

#[test]
fn duck_sounds_do_what_they_say() {
    check(&room::SPEC, ROOM_FROM, &[], ROOM, &[], 0, loud);
}

#[test]
fn ess_sounds_do_what_they_say() {
    check(&ess::SPEC, ESS_FROM, &[], ESS, &[], 0, loud);
}

#[test]
fn punch_sounds_do_what_they_say() {
    check(&punch::SPEC, PUNCH_FROM, &[], PUNCH, &[], 0, loud);
}

#[test]
fn wide_sounds_do_what_they_say() {
    check(&wide::SPEC, WIDE_FROM, &[], WIDE, &[], 0, loud);
}

#[test]
fn exciter_sounds_do_what_they_say() {
    check(&fizz::SPEC, FIZZ_FROM, &[], FIZZ, &[], 0, loud);
}

#[test]
fn no_two_sounds_are_the_same() {
    let near: Vec<String> = [
        near_copies(&clear::SPEC, CLEAR_FROM, 0.0, 0.2),
        near_copies(&room::SPEC, ROOM_FROM, 0.0, 0.3),
        near_copies(&ess::SPEC, ESS_FROM, 0.0, 0.1),
        near_copies(&punch::SPEC, PUNCH_FROM, 0.0, 0.4),
        near_copies(&wide::SPEC, WIDE_FROM, 0.0, 0.4),
        near_copies(&fizz::SPEC, FIZZ_FROM, 0.0, 0.2),
    ]
    .concat();
    assert!(near.is_empty(), "\n  {}", near.join("\n  "));
}
