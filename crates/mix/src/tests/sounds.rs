//! The sounds for the parts of a beat: each one is played with a source that resembles what it is
//! for, and has to do what its name says.

use super::sources::{
    Case,
    From::{self, *},
    RATE,
    Wish::*,
    beside, check, hear, near_copies, on, play,
};
use crate::kit::bs1770::{Meter, TruePeak};
use crate::{band, comp, eq, limit, master};
use wright_core::harness::Sound;
use wright_core::{Preset, Spec};
use wright_dsp::{db, to_db};

/// Loudness in LUFS and the true peak in dB.
fn loud(s: &Sound) -> (f32, f32) {
    let mut m = Meter::new(s.rate);
    let mut peaks = [TruePeak::default(); 2];
    let mut top = 0f32;
    for (l, r) in s.l.iter().zip(&s.r) {
        m.push(*l as f64, *r as f64);
        top = top.max(peaks[0].push(*l)).max(peaks[1].push(*r));
    }
    (m.integrated(), to_db(top))
}

/// Number of sounds that were there before.
const EQ_FROM: usize = 42;
const COMP_FROM: usize = 41;
const LIMIT_FROM: usize = 29;
const BAND_FROM: usize = 37;
const MASTER_FROM: usize = 30;

const EQ: &[Case] = &[
    on("808, weight and knock", Eight, &[Up(55.0, 1.5), Down(210.0, 2.0), Up(900.0, 2.5)]),
    on("808, heard on a phone", Eight, &[Up(800.0, 5.0), Up(150.0, 1.0), Down(44.0, 1.5)]),
    on("808, soft and dark", Eight, &[Up(55.0, 0.8), Down(320.0, 1.5), Down(1500.0, 5.0)]),
    on("Sub, nothing above it", Eight, &[Still(55.0), Down(330.0, 30.0)]),
    on("Reese bass, growl in front", Reese, &[Down(220.0, 2.0), Up(700.0, 3.0), Up(1500.0, 2.0), Still(55.0)]),
    on("Reese bass, sub from elsewhere", Reese, &[Down(55.0, 15.0), Up(210.0, 1.0)]),
    on("Reese bass, no howling notes", Reese, &[Still(55.0), Level(-4.0, -0.1)]),
    on("Pluck bass, more snap", Pluck, &[Up(82.0, 1.0), Down(270.0, 1.5), Loudest(1900.0, 3.5, 9.0)]),
    on("Pluck bass, round and short", Pluck, &[Up(110.0, 2.0), Down(1300.0, 3.0), Down(3800.0, 3.5)]),
    on("Bass guitar, fingers", BassGuitar, &[Up(98.0, 1.0), Down(290.0, 1.5), Up(820.0, 2.0)]),
    on("Bass guitar, soul record", BassGuitar, &[Up(80.0, 1.2), Down(4000.0, 8.0)]),
    on("Bass with a hole for the kick", Eight, &[Down(56.0, 3.5), Up(120.0, 0.8)]),
    on("Trap kick, short and hard", Kick, &[Up(64.0, 1.5), Down(250.0, 4.0), Up(2700.0, 5.0)]),
    on("House kick, round and warm", Kick, &[Up(54.0, 2.0), Down(420.0, 4.0), Down(9000.0, 5.0)]),
    on("Kick for drum and bass", Kick, &[Up(98.0, 3.5), Down(300.0, 2.0), Up(4800.0, 4.0), Down(40.0, 5.0)]),
    on("Snare, thick for rap", Snare, &[Up(200.0, 2.5), Down(520.0, 3.0), Up(3300.0, 1.0), Down(60.0, 12.0)]),
    on("Snare without its ring", Snare, &[Down(880.0, 6.0), Still(190.0), Still(3000.0)]),
    on("Clap, dry and forward", Clap, &[Up(1350.0, 2.5), Up(3200.0, 1.5), Down(500.0, 3.0)]),
    on("Clap, big and airy", Clap, &[Up(8000.0, 2.0), Down(1000.0, 1.2)]),
    on("Hi-hats, only the shine", Hats, &[Down(3650.0, 3.0), Up(12_000.0, 1.0), Down(700.0, 10.0)]),
    on("Harsh hats tamed", Hats, &[Loudest(3650.0, -14.0, -5.0), Down(5230.0, 3.0), Still(10_000.0)]),
    on("Hi-hats, dark for lo-fi", Hats, &[Down(12_000.0, 5.0), Up(4200.0, 0.5)]),
    on("Overheads, air on top", Cymbals, &[Up(14_000.0, 3.0), Down(3300.0, 1.0)]),
    on("Breakbeat, crisp", Break, &[Down(360.0, 3.0), Up(2800.0, 1.5), Up(11_000.0, 3.0)]),
    on("Breakbeat over a sub", Break, &[Down(55.0, 20.0), Up(9000.0, 1.0), Still(500.0)]),
    on("Breakbeat, old sampler", Break, &[Up(80.0, 1.8), Down(11_000.0, 18.0)]),
    on("Toms, big and clean", Toms, &[Up(88.0, 2.8), Down(420.0, 5.0), Up(4200.0, 3.0)]),
    on("Smile for crushed drums", Kit, &[Up(60.0, 4.0), Down(750.0, 5.5), Up(9000.0, 4.0)]),
    on("Percussion around the beat", Hats, &[Down(200.0, 10.0), Level(-3.0, 3.0)]),
    on("Piano beside a voice", Piano, &[Down(340.0, 2.0), Down(2700.0, 2.0), Down(80.0, 6.0)]),
    on("Piano, dusty sample", Piano, &[Up(850.0, 2.0), Down(8000.0, 12.0)]),
    on("Electric piano, bell on top", Tines, &[Up(3000.0, 3.5), Down(290.0, 2.5)]),
    on("Electric piano, velvet", Tines, &[Up(150.0, 1.2), Down(2500.0, 2.5)]),
    on("Acoustic guitar, only the strum", Acoustic, &[Down(108.0, 20.0), Up(9000.0, 2.5)]),
    on("Acoustic guitar, alone on stage", Acoustic, &[Loudest(196.0, -7.0, -1.2), Up(12_000.0, 1.5)]),
    on("Clean guitar, R&B", Acoustic, &[Down(420.0, 1.5), Up(9000.0, 2.5), Down(2400.0, 1.2)]),
    on("Guitar wall, room for the singer", Electric, &[Wide(1800.0, -4.0, 12.0), Down(80.0, 4.0), Down(12_000.0, 5.0)]),
    on("Strings, silk", Strings, &[Loudest(3000.0, -7.0, -2.0), Up(12_000.0, 1.5)]),
    on("Strings far behind", Strings, &[Down(2600.0, 2.5), Down(9000.0, 3.0), Down(200.0, 1.0)]),
    on("Brass, bite without shouting", Brass, &[Loudest(1400.0, -7.0, -2.5), Up(6200.0, 2.0)]),
    on("Saxophone, smooth", Sax, &[Down(1150.0, 2.0), Loudest(2800.0, -8.0, -2.0), Up(300.0, 0.8)]),
    on("Saxophone over a loud beat", Sax, &[Down(400.0, 1.2), Up(1700.0, 2.5), Up(5500.0, 2.5)]),
    on("Choir, bright heaven", Choir, &[Up(10_000.0, 4.0), Down(420.0, 2.0)]),
    on("Choir, dark cellar", Choir, &[Up(180.0, 1.5), Down(1100.0, 1.2), Down(6000.0, 8.0)]),
    on("Pads with nothing in the way", Pad, &[Down(175.0, 6.0), Down(420.0, 1.5), Wide(2200.0, -1.0, 15.0)]),
    on("Lead synth, through the mix", Lead, &[Up(2100.0, 2.5), Down(440.0, 2.0)]),
    on("Lead synth, less sharp", Lead, &[Loudest(3300.0, -8.0, -3.0), Down(9000.0, 2.5)]),
    on("Rap, in your face", Rap, &[Down(290.0, 2.5), Up(3700.0, 3.0), Loudest(7200.0, -8.0, -1.5)]),
    on("Rap, deep voice", Rap, &[Up(125.0, 1.2), Down(400.0, 3.0), Up(2600.0, 1.8)]),
    on("Sung voice, silk and air", Sung, &[Up(14_000.0, 2.5), Loudest(7200.0, -6.0, 0.5)]),
    on("Thin voice, more chest", Rap, &[Up(230.0, 3.0), Down(3000.0, 1.5)]),
    on("Ad-libs in a corner", Adlib, &[Down(200.0, 12.0), Up(1900.0, 3.0), Down(9000.0, 12.0)]),
    on("Backing voices, only a cloud", Backing, &[Down(180.0, 8.0), Down(2900.0, 3.0), Up(10_000.0, 2.0)]),
    on("Vocal bus, last touch", Vocals, &[Loudest(260.0, -4.0, -0.7), Up(3400.0, 0.5), Still(1000.0)]),
    on("Voice-over, deep and clear", Speech, &[Up(118.0, 1.8), Down(380.0, 2.0), Up(3300.0, 2.0), Loudest(7200.0, -8.0, -1.5)]),
    on("Nose and honk away", Rap, &[Down(1000.0, 3.5), Down(1900.0, 1.5), Still(300.0)]),
    on("Trap, deep and clear", Trap, &[Up(50.0, 0.6), Down(240.0, 1.5), Up(10_000.0, 1.0)]),
    on("Drill, dark weight", Trap, &[Up(60.0, 1.2), Down(3000.0, 1.2), Down(10_000.0, 0.8)]),
    on("House, round bounce", Club, &[Up(105.0, 1.0), Down(330.0, 1.3), Up(12_000.0, 0.5)]),
    on("Drum and bass, open", Trap, &[Down(190.0, 1.3), Up(10_000.0, 1.8)]),
    on("R&B, soft top", Soft, &[Up(60.0, 0.7), Down(2900.0, 1.3), Up(14_000.0, 1.6)]),
    on("Pop, bright and close", Band, &[Down(290.0, 1.2), Up(3800.0, 1.2), Up(12_000.0, 1.3)]),
    on("Lo-fi, old record", Soft, &[Up(700.0, 1.5), Down(12_000.0, 6.0), Down(50.0, 3.0)]),
    on("Rock, guitars forward", Band, &[Up(2100.0, 1.6), Down(420.0, 1.2)]),
    on("Jazz, wood and brushes", Soft, &[Up(140.0, 0.6), Down(2700.0, 1.0), Up(12_000.0, 1.2)]),
    on("Film, wide and deep", Film, &[Up(80.0, 0.3), Down(2400.0, 0.4), Level(-1.0, 2.0)]),
    on("Afrobeats, warm and quick", Club, &[Up(85.0, 0.9), Down(900.0, 0.8), Up(5500.0, 1.0)]),
    on("Cut the mud", Soft, &[Down(270.0, 3.5), Still(80.0), Still(3000.0)]),
    on("Cut the mud only when it builds up", Soft, &[Loudest(270.0, -8.0, -1.5), Still(3000.0)]),
    on("Less box", Snare, &[Down(500.0, 4.5), Still(100.0), Still(3000.0)]),
    on("Harsh upper mids go down", Band, &[Loudest(3200.0, -9.0, -1.2), Still(500.0), Still(10_000.0)]),
    on("S sounds in a finished mix", Trap, &[Loudest(7000.0, -7.0, -0.7), Still(1000.0)]),
    on("Hum at 50 Hz with its buzz", Sung, &[Still(1500.0), Level(-1.5, 0.2)]),
    on("Hum at 60 Hz with its buzz", Sung, &[Still(1500.0), Level(-1.5, 0.2)]),
    on("Cheap microphone, less plastic", Speech, &[Down(2400.0, 3.0), Up(11_000.0, 2.0)]),
    on("Phone recording, more body", Speech, &[Up(150.0, 3.5), Down(1300.0, 2.5), Up(8000.0, 2.0)]),
    on("Thin becomes full", Acoustic, &[Up(110.0, 3.0), Down(3300.0, 1.0)]),
    on("Rumble below 80 Hz away", Break, &[Down(45.0, 20.0), Still(200.0)]),
    on("Bass notes equally loud", BassGuitar, &[Loudest(82.0, -9.0, -1.5), Still(1000.0)]),
];

const COMP: &[Case] = &[
    on("808, long tail held up", Eight, &[Grip(3.0, 10.0), Even(0.3, 9.0), Level(-3.0, 3.0)]),
    on("808, the hit comes first", Eight, &[Grip(3.0, 11.0), Snap(1.0, 9.0)]),
    on("808, dirty and dense", Eight, &[Grip(4.0, 13.0), Up(500.0, 3.0)]),
    on("Sub, flat as a table", Eight, &[Grip(4.0, 13.0), Even(1.5, 10.0)]),
    on("Reese bass, no jumps", Reese, &[Grip(3.0, 9.0), Even(0.3, 6.0)]),
    on("Reese bass, grip and dirt", Reese, &[Grip(5.0, 15.0), Up(2500.0, 1.0)]),
    on("Pluck bass, more pluck", Pluck, &[Grip(3.0, 12.0), Snap(1.0, 9.0)]),
    on("Pluck bass, every note the same", Pluck, &[Grip(5.0, 15.0), Even(1.5, 9.0)]),
    on("Bass guitar, slapped", BassGuitar, &[Grip(1.0, 9.0), Crest(-8.0, -1.0)]),
    on("Bass guitar, soul record", BassGuitar, &[Grip(3.0, 11.0), Up(1500.0, 0.5)]),
    on("Bass guitar, dirt beside it", BassGuitar, &[Grip(8.0, 22.0), Up(1500.0, 2.0)]),
    on("Trap kick, harder", Kick, &[Grip(3.0, 12.0), Snap(1.5, 12.0)]),
    on("House kick, rounder", Kick, &[Grip(2.0, 10.0), Tail(0.5, 9.0)]),
    on("Kick, long body", Kick, &[Grip(5.0, 15.0), Tail(2.0, 14.0)]),
    on("Snare, crack first", Snare, &[Grip(1.0, 12.0), Snap(1.0, 10.0)]),
    on("Snare, fat and warm", Snare, &[Grip(2.0, 13.0), Tail(1.0, 14.0)]),
    on("Clap, thick", Clap, &[Grip(1.0, 13.0), Tail(1.5, 14.0)]),
    on("Hi-hats, only the loud ones", Hats, &[Grip(1.0, 8.0), Crest(-7.0, -0.8)]),
    on("Breakbeat, glued", Break, &[Grip(2.0, 9.0), Level(-3.0, 4.0)]),
    on("Breakbeat, old sampler", Break, &[Grip(6.0, 18.0), Even(1.0, 15.0)]),
    on("Breakbeat, ghosts come up", Break, &[Even(1.0, 12.0)]),
    on("Drum bus, New York way", Kit, &[Grip(9.0, 26.0), Even(1.0, 12.0)]),
    on("Drum bus, slow and heavy", Kit, &[Grip(2.0, 10.0)]),
    on("Drum bus, tight for drum and bass", Break, &[Grip(1.5, 9.0)]),
    on("Drum bus, soft tubes", Kit, &[Grip(1.0, 7.0), Up(1500.0, 0.2)]),
    on("Toms, longer tone", Toms, &[Grip(5.0, 15.0), Tail(1.0, 14.0)]),
    on("Room swings with the beat", Kit, &[Grip(8.0, 24.0)]),
    on("Piano, pop and present", Piano, &[Grip(4.0, 14.0), Even(1.0, 9.0)]),
    on("Piano, notes sing on", Piano, &[Grip(4.0, 13.0), Even(1.0, 9.0)]),
    on("Electric piano, warm hold", Tines, &[Grip(2.0, 9.0), Even(0.8, 8.0)]),
    on("Electric piano, bell and bark", Tines, &[Grip(3.0, 10.0), Snap(0.5, 9.0)]),
    on("Acoustic guitar, picked", Acoustic, &[Grip(2.0, 9.0), Even(0.5, 8.0)]),
    on("Distorted guitar, palms under control", Electric, &[Loudest(105.0, -8.0, -1.0), Grip(1.0, 7.2)]),
    on("Clean guitar, funk", Acoustic, &[Grip(5.0, 14.0), Snap(0.0, 9.0)]),
    on("Strings, swells held", Strings, &[Grip(2.0, 9.0), Even(0.3, 8.0)]),
    on("Saxophone, close", Sax, &[Grip(4.0, 13.0), Even(1.0, 9.0)]),
    on("Saxophone, smoke and tubes", Sax, &[Grip(4.0, 14.0), Even(0.8, 9.0)]),
    on("Choir as one body", Choir, &[Grip(3.0, 10.0), Even(0.8, 9.0)]),
    on("Lead synth, sits still", Lead, &[Grip(4.0, 13.0), Even(0.5, 9.0)]),
    on("Lead synth, bright and rude", Lead, &[Grip(5.0, 16.0), Up(12_000.0, 1.0)]),
    on("Rap, locked in place", Rap, &[Grip(4.0, 13.0), Even(1.5, 12.0)]),
    on("Rap, angry", Rap, &[Grip(8.0, 20.0), Even(1.5, 14.0)]),
    on("Rap, slow second hand", Rap, &[Grip(1.5, 7.0), Level(-3.0, 3.0)]),
    on("Sung voice, nobody notices", Sung, &[Grip(1.0, 5.0), Even(0.3, 5.0)]),
    on("Sung voice, dense and near", Sung, &[Even(2.0, 14.0)]),
    on("Sung voice, velvet tubes", Sung, &[Grip(3.0, 10.0), Even(0.8, 9.0)]),
    on("Ad-libs, crushed", Adlib, &[Grip(14.0, 30.0), Even(3.0, 25.0)]),
    on("Shouts caught in time", Adlib, &[Grip(0.5, 9.0), Crest(-8.0, -0.5)]),
    on("Backing voices as one block", Backing, &[Grip(5.0, 14.0), Even(1.0, 10.0)]),
    on("Vocal bus, glue", Vocals, &[Grip(1.0, 5.0)]),
    on("Voice-over, broadcast", Speech, &[Grip(7.0, 17.0), Even(1.5, 14.0)]),
    on("Voice, thick beside itself", Rap, &[Grip(12.0, 30.0), Even(1.0, 12.0)]),
    on("Trap, 808 rides free", Trap, &[Grip(0.5, 4.5)]),
    on("Drill, dark grip", Trap, &[Grip(1.0, 6.0)]),
    on("House, moves with the kick", Club, &[Grip(1.5, 7.0)]),
    on("Drum and bass, tight", Trap, &[Grip(1.0, 7.0)]),
    on("R&B, slow hand", Soft, &[Grip(1.0, 5.0)]),
    on("Pop, close and even", Band, &[Grip(1.0, 5.0)]),
    on("Lo-fi, squeezed tape", Soft, &[Grip(5.0, 13.0), Even(1.0, 9.0)]),
    on("Rock on the radio", Band, &[Grip(4.0, 12.0)]),
    on("Jazz, almost nothing", Soft, &[Grip(0.3, 2.5)]),
    on("Film, only the big moments", Film, &[Grip(0.5, 5.0)]),
    on("Half notes, deep wave", Pad, &[Grip(10.0, 21.0), Level(-14.0, -2.0)]),
    on("Sixteenths, flutter", Pad, &[Grip(4.0, 10.0), Level(-8.0, -1.0)]),
    beside("Kick ducks the 808", Eight, Kick, &[Bows(55.0, -16.0, -5.0), Grip(6.0, 15.5)]),
    beside("Kick ducks the pad, long", Pad, Kick, &[Bows(300.0, -13.0, -5.0)]),
    beside("Reverb waits for the voice", Choir, Rap, &[Bows(700.0, -19.0, -6.0)]),
    beside("Beat bows to the rap", Club, Rap, &[Bows(1000.0, -3.6, -1.0), Grip(1.0, 3.6)]),
    on("Boom of single bass notes", BassGuitar, &[Grip(0.7, 7.1), Loudest(82.0, -8.0, -0.5)]),
    on("Harsh moments step back", Lead, &[Grip(0.7, 6.1), Loudest(3200.0, -7.0, -0.5)]),
    on("Pops of the microphone", Speech, &[Loudest(55.0, -13.0, -1.5), Level(-3.0, 0.2)]),
    on("Clicks held back", Kick, &[Crest(-4.0, 3.0), Loudest(5000.0, -11.0, -2.0)]),
];

/// The music, or the voice, comes in at -18 LUFS. This is what has to come out, in LUFS.
const GOALS: &[(&Spec, &str, f32, f32, &[From])] = &[
    (&limit::SPEC, "Streaming, -14 LUFS, with punch", -14.0, 0.7, MUSIC),
    (&limit::SPEC, "Streaming, -11 LUFS, loud", -11.0, 0.7, MUSIC),
    (&limit::SPEC, "Club, -8 LUFS", -8.0, 0.7, MUSIC),
    (&limit::SPEC, "Disc, -9 LUFS, 16 bits", -9.0, 0.7, MUSIC),
    (&limit::SPEC, "Quiet master, -16 LUFS", -16.0, 0.7, MUSIC),
    (&limit::SPEC, "Voice alone, -16 LUFS", -16.0, 0.7, &[Speech, Rap]),
    (&limit::SPEC, "Phone speakers, as loud as it gets", -6.5, 1.5, MUSIC),
    (&limit::SPEC, "Trap, 808 stays whole", -10.0, 1.5, &[Trap]),
    (&limit::SPEC, "Drill, hard and dark", -9.5, 1.5, &[Trap]),
    (&limit::SPEC, "House, breathes with the kick", -9.5, 1.5, &[Club]),
    (&limit::SPEC, "Drum and bass, fast hands", -8.5, 1.5, &[Trap, Club]),
    (&limit::SPEC, "Garage, dry and bouncy", -10.0, 1.5, &[Club]),
    (&limit::SPEC, "R&B, soft shoulders", -12.0, 1.5, &[Soft]),
    (&limit::SPEC, "Afrobeats, warm drums", -11.0, 1.5, &[Club]),
    (&limit::SPEC, "Lo-fi, twelve bits", -13.5, 1.5, &[Soft]),
    (&limit::SPEC, "Film, nothing jumps", -14.5, 1.5, &[Film]),
    (&master::SPEC, "Streaming, -14 LUFS", -14.0, 0.7, MUSIC),
    (&master::SPEC, "Streaming, -11 LUFS", -11.0, 0.7, MUSIC),
    (&master::SPEC, "Club, -8 LUFS", -8.0, 0.9, MUSIC),
    (&master::SPEC, "Quiet, -16 LUFS", -16.0, 0.7, MUSIC),
    (&master::SPEC, "Voice alone, -16 LUFS", -16.0, 0.9, &[Speech, Rap]),
    (&master::SPEC, "Trap, 808 and air", -9.5, 1.5, &[Trap]),
    (&master::SPEC, "Drill, dark and heavy", -9.5, 1.5, &[Trap]),
    (&master::SPEC, "House, warm and rolling", -9.5, 1.5, &[Club]),
    (&master::SPEC, "Garage, dry and skipping", -9.5, 1.5, &[Club]),
    (&master::SPEC, "Afrobeats, sun and drums", -10.5, 1.5, &[Club]),
    (&master::SPEC, "Ambient, slow and endless", -15.5, 1.5, &[Pad]),
    (&master::SPEC, "Film score, big and gentle", -15.5, 1.5, &[Film]),
    (&master::SPEC, "Lo-fi, small and cosy", -13.5, 1.5, &[Soft]),
    (&master::SPEC, "Rock, live in a hall", -10.5, 1.5, &[Band]),
    (&master::SPEC, "Funk and soul, seventies", -11.5, 1.5, &[Soft]),
    (&master::SPEC, "Techno, black and endless", -8.5, 1.5, &[Club]),
];

const MUSIC: &[From] = &[Trap, Club, Soft, Band];

/// The sounds of a plugin that have a goal.
fn goals(spec: &Spec) -> Vec<&'static str> {
    GOALS.iter().filter(|g| g.0.id == spec.id).map(|g| g.1).collect()
}

const LIMIT: &[Case] = &[
    on("808, even and loud", Eight, &[Level(3.0, 8.0), Peak(-1.0), Even(-0.5, 9.0)]),
    on("808, driven into the clipper", Eight, &[Level(2.0, 9.0), Up(300.0, 6.0), Peak(-1.0)]),
    on("Reese bass, one thick line", Reese, &[Level(3.0, 8.0), Peak(-1.0), Crest(-5.0, -0.5)]),
    on("Pluck bass, tips held", Pluck, &[Level(3.0, 7.0), Peak(-1.0)]),
    on("Kick, tip clipped", Kick, &[Level(3.0, 8.0), Peak(-0.5), Crest(-5.0, -1.0)]),
    on("Snare, tip clipped", Snare, &[Level(3.0, 9.0), Peak(-0.5), Crest(-6.0, -1.0)]),
    on("Clap and percussion, tight", Clap, &[Level(3.0, 9.0), Peak(-1.0), Crest(-7.0, -1.0)]),
    on("Hi-hats, no spikes", Hats, &[Level(3.0, 10.0), Peak(-3.0), Crest(-7.0, -0.5)]),
    on("Breakbeat, squeezed", Break, &[Level(3.0, 9.0), Peak(-1.0), Crest(-7.0, -1.5)]),
    on("Drum bus, louder and whole", Kit, &[Level(3.0, 7.0), Peak(-0.8)]),
    on("Piano, peaks only", Piano, &[Level(3.0, 6.1), Peak(-1.0)]),
    on("Guitars, dense wall", Electric, &[Level(4.0, 8.0), Peak(-1.5)]),
    on("Strings and choir, calm", Strings, &[Level(3.5, 7.1), Peak(-2.0)]),
    on("Brass, loud stabs", Brass, &[Level(3.5, 7.1), Peak(-1.0)]),
    on("Saxophone, no jumps", Sax, &[Level(4.0, 8.0), Peak(-1.5)]),
    on("Lead synth in front", Lead, &[Level(4.0, 9.0), Peak(-1.0)]),
    on("Rap, always near", Rap, &[Level(4.0, 9.0), Peak(-1.5), Crest(-6.0, -0.5)]),
    on("Sung voice, invisible hand", Sung, &[Level(4.0, 7.1), Peak(-1.5)]),
    on("Ad-libs, flattened", Adlib, &[Level(5.0, 12.0), Peak(-3.0), Crest(-12.0, -3.0)]),
    on("Vocal bus, one layer", Vocals, &[Level(3.5, 7.1), Peak(-1.5)]),
    beside("Bows to the second input", Pad, Kick, &[Bows(300.0, -12.0, -3.0)]),
];

const BAND: &[Case] = &[
    on("Reese bass, wide growl over a calm sub", Reese, &[Up(1500.0, 1.5), Level(-3.0, 3.5)]),
    on("Reese bass, swallowed and spat out", Reese, &[Up(2500.0, 4.0), Level(-3.5, 4.0)]),
    on("Pluck bass, click opens and closes", Pluck, &[Loudest(2500.0, 2.0, 14.0), Level(-3.0, 3.0)]),
    on("Bass guitar, even strings", BassGuitar, &[Even(0.8, 9.0), Level(-3.0, 3.0)]),
    on("Kick, knock without boom", Kick, &[Loudest(3000.0, 1.0, 14.0), Down(170.0, 1.0)]),
    on("Snare, body held and wires up", Snare, &[Up(5000.0, 0.8), Level(-3.0, 3.0)]),
    on("Hi-hats, sweet and even", Hats, &[Down(6500.0, 1.0), Even(0.3, 9.0)]),
    on("Breakbeat, snare in your face", Break, &[Up(2000.0, 0.8), Level(-3.0, 3.0)]),
    on("Breakbeat, eaten by a sampler", Break, &[Down(10_000.0, 2.0), Even(1.0, 14.0)]),
    on("Drum bus, low end first", Kit, &[Up(55.0, 0.3), Level(-3.0, 3.0)]),
    on("Drum bus, half crushed", Kit, &[Even(0.8, 14.0), Level(-3.0, 4.0)]),
    on("Toms, boom held, sticks up", Toms, &[Up(4000.0, 1.5), Down(420.0, 0.5)]),
    on("Electric piano, warm below, bell above", Tines, &[Up(3000.0, 0.8), Level(-3.0, 3.0)]),
    on("Guitar wall, one thick sheet", Electric, &[Loudest(105.0, -10.0, 0.0), Level(-3.0, 3.0)]),
    on("Strings, bows without scratch", Strings, &[Loudest(3500.0, -8.0, -0.3), Level(-3.0, 3.0)]),
    on("Brass, shout goes in, shine comes out", Brass, &[Loudest(1100.0, -9.0, -0.3), Up(6000.0, 0.8)]),
    on("Saxophone, reed calmed", Sax, &[Loudest(2800.0, -9.0, -0.8), Level(-3.0, 3.0)]),
    on("Choir, slow and glowing", Choir, &[Up(8000.0, 1.5), Level(-3.0, 3.0)]),
    on("Pad, breathing in three layers", Pad, &[Level(-3.0, 3.5), Loudest(700.0, -9.0, 0.5)]),
    on("Lead synth, hard to miss", Lead, &[Up(1500.0, 0.5), Up(6000.0, 0.8), Level(-3.0, 3.5)]),
    on("Rap, chest and teeth", Rap, &[Up(3500.0, 1.0), Even(1.0, 12.0)]),
    on("Sung voice, honest and soft", Sung, &[Even(0.3, 7.0), Level(-3.0, 3.0)]),
    on("Ad-libs, torn radio", Adlib, &[Down(200.0, 5.0), Down(9000.0, 2.0), Level(-4.0, 4.0)]),
    on("Backing voices, soft carpet", Backing, &[Down(260.0, 1.0), Up(11_000.0, 1.5)]),
    on("Vocal bus, always the same size", Vocals, &[Even(0.2, 8.0), Level(-3.0, 3.0)]),
    on("Trap, 808 under everything", Trap, &[Up(55.0, 0.2), Level(-3.0, 3.0)]),
    on("Drill, sliding bass kept still", Trap, &[Level(-3.0, 3.0), Loudest(55.0, -8.0, 2.0)]),
    on("House, one wave from low to high", Club, &[Level(-3.0, 3.0)]),
    on("Drum and bass, sub and break apart", Trap, &[Level(-3.0, 3.0)]),
    on("R&B, low velvet, high silk", Soft, &[Up(11_000.0, 0.8), Level(-3.0, 3.0)]),
    on("Lo-fi, flat and foggy", Soft, &[Down(9000.0, 3.0), Level(-3.0, 3.5)]),
    on("Mud stays down", Soft, &[Loudest(280.0, -7.5, -1.0), Level(-2.0, 2.0)]),
    beside("808 lets the kick through", Eight, Kick, &[Bows(55.0, -14.0, -4.0)]),
    beside("Snare pushes the synths aside", Pad, Snare, &[Bows(1000.0, -9.5, -3.0)]),
    on("Bass shakes the highs", Trap, &[Loudest(8000.0, -9.0, -1.0), Level(-3.0, 0.2)]),
];

const MASTER: &[Case] = &[
    on("Drums, finished", Kit, &[Level(0.5, 6.0), Peak(-1.0)]),
    on("Breakbeat, from the crate", Break, &[Level(-2.5, 4.0), Peak(-1.0)]),
    on("Basses, one firm floor", Reese, &[Level(-2.5, 4.0), Peak(-1.0)]),
    on("Rap and ad-libs, finished", Vocals, &[Level(-2.5, 4.0), Peak(-1.5)]),
    on("Choir and strings, finished", Choir, &[Level(-2.5, 4.0), Peak(-2.0), Up(9000.0, 2.0)]),
    on("Saxophone and brass, finished", Sax, &[Level(-2.5, 4.0), Peak(-1.5)]),
    on("Guitars, finished", Electric, &[Level(-2.5, 4.0), Peak(-1.5)]),
    on("Keys and pads, behind the voice", Tines, &[Level(-2.5, 4.0), Peak(-2.0)]),
    on("Boom of the 808 goes in", Trap, &[Loudest(105.0, -8.0, -1.0), Still(3000.0)]),
    on("Harsh hats, only when loud", Trap, &[Loudest(9000.0, -8.0, -1.0), Still(500.0)]),
    on("Voices poke out less", Band, &[Loudest(2800.0, -7.0, -1.0), Still(300.0)]),
    on("Box in the middle", Band, &[Down(480.0, 1.8), Still(100.0), Still(6000.0)]),
    on("Cold recording gets warm", Band, &[Up(100.0, 1.0), Down(4500.0, 0.6)]),
    on("Shiny again", Band, &[Up(12_000.0, 2.0), Still(300.0)]),
];

#[test]
fn eq_sounds_do_what_they_say() {
    check(&eq::SPEC, EQ_FROM, &[], EQ, &[(eq::P::AUTO_GAIN as usize, 0.0)], 0, loud);
}

#[test]
fn compressor_sounds_do_what_they_say() {
    check(&comp::SPEC, COMP_FROM, &[], COMP, &[], comp::cell::NOW, loud);
}

#[test]
fn limiter_sounds_do_what_they_say() {
    check(&limit::SPEC, LIMIT_FROM, &goals(&limit::SPEC), LIMIT, &[], 0, loud);
}

#[test]
fn band_sounds_do_what_they_say() {
    check(&band::SPEC, BAND_FROM, &[], BAND, &[], 0, loud);
}

#[test]
fn mastering_sounds_do_what_they_say() {
    check(&master::SPEC, MASTER_FROM, &goals(&master::SPEC), MASTER, &[], 0, loud);
}

/// Loud enough and never over the ceiling, whatever the music is.
#[test]
fn masters_reach_their_loudness() {
    let mut faults = Vec::new();
    for (spec, name, goal, off, sources) in GOALS {
        let all: Vec<Preset> = (spec.presets)();
        let p = all.iter().find(|p| p.name == *name).unwrap_or_else(|| panic!("no sound {name:?}"));
        let ceiling = if spec.id == limit::SPEC.id { limit::P::CEILING as usize } else { master::P::CEILING as usize };
        let ceiling = p.values.iter().rev().find(|v| v.0 == ceiling).map_or(-1.0, |v| v.1);
        for from in *sources {
            let s = hear(*from);
            let k = db(-18.0 - loud(&s).0);
            let s = Sound { l: s.l.iter().map(|x| x * k).collect(), r: s.r.iter().map(|x| x * k).collect(), rate: RATE };
            let (is, top) = loud(&play(spec, p, &s, None, &[], 0).0);
            println!("{} {name:?} with {from:?}: {is:.1} LUFS, {top:.1} dB", spec.name);
            if (is - goal).abs() > *off || top > ceiling + 0.1 {
                faults.push(format!("{} {name:?} with {from:?}: {is:.1} LUFS, {top:.1} dB", spec.name));
            }
        }
    }
    assert!(faults.is_empty(), "\n  {}", faults.join("\n  "));
}

#[test]
fn no_two_sounds_are_the_same() {
    let near: Vec<String> = [
        near_copies(&eq::SPEC, EQ_FROM, 0.0, 0.4),
        near_copies(&comp::SPEC, COMP_FROM, 0.0, 0.4),
        near_copies(&limit::SPEC, LIMIT_FROM, 8.0, 0.2),
        near_copies(&band::SPEC, BAND_FROM, 0.0, 0.4),
        near_copies(&master::SPEC, MASTER_FROM, 0.0, 0.4),
    ]
    .concat();
    assert!(near.is_empty(), "\n  {}", near.join("\n  "));
}
