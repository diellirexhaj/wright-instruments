//! The built-in registrations of Pipewright.

use super::P::{self, *};
use super::{DEFS, PLACED, PLACES, RANKS, STOPS, USUAL};
use wright_core::Preset;
use wright_core::common::C;

/// Draws stops by what stands on the knobs: "G Principal 8, S Oboe 8". A stop that is not there
/// takes the place of the first one in its division that nobody needs.
fn draw(p: Preset, list: &str) -> Preset {
    let wanted: Vec<(usize, usize)> = list
        .split(", ")
        .filter(|t| !t.is_empty())
        .map(|text| {
            let (division, name) = text.split_once(' ').expect("a division and a stop");
            let d = "GSCP".find(division).expect("one of the four divisions");
            let rank = RANKS
                .iter()
                .position(|r| format!("{} {}", r.name, r.feet) == name || r.name == name)
                .unwrap_or_else(|| panic!("there is no stop {name:?}"));
            (d, rank)
        })
        .collect();
    let mut placed = USUAL;
    let mut on = [false; STOPS];
    for division in 0..4 {
        let places = division * PLACES..(division + 1) * PLACES;
        let ranks: Vec<usize> = wanted.iter().filter(|w| w.0 == division).map(|w| w.1).collect();
        for rank in &ranks {
            let at = places.clone().find(|k| placed[*k] as usize == *rank).unwrap_or_else(|| {
                let free =
                    places.clone().rev().find(|k| !on[*k] && !ranks.contains(&(placed[*k] as usize))).expect("fewer stops than places");
                placed[free] = *rank as u8;
                free
            });
            on[at] = true;
        }
    }
    let switches: Vec<(usize, f32)> = on.iter().enumerate().map(|(k, on)| (G1 as usize + k, *on as u8 as f32)).collect();
    let p = p.with(&switches);
    if placed == USUAL { p } else { p.array(PLACED, placed.iter().map(|x| *x as f32).collect()) }
}

pub fn all() -> Vec<Preset> {
    let s = |bank: &str, name: &str, stops: &str, set: &[(P, f32)]| draw(Preset::new(bank, name), stops).with(set);
    let (full, soft, solo, stage, odd, one) = ("Full organ", "Quiet", "Solo stops", "Through the ages", "Strange places", "Single stops");
    let split = |at: f32| (FEET_BELOW, at);
    let mut all = vec![
        // ---- full ----
        s(full, "Plenum in the town church", "G Principal 8, G Octave 4, G Fifteenth, G Mixture V, P Open wood, P Octave 8, P Choral bass, P Trombone", &[split(48.0), (G_P, 1.0)]),
        s(full, "Everything, all couplers", "", &[(TUTTI, 1.0), split(48.0), (G_P, 1.0), (SPACE, 5.0)]),
        s(full, "Festival with trumpets", "G Principal 16, G Principal 8, G Octave 4, G Twelfth, G Fifteenth, G Mixture V, G Trumpet 8, S French trumpet, S Clarion, S Furniture IV, P Trombone, P Open wood, P Octave 8", &[(S_G, 1.0), split(48.0), (G_P, 1.0)]),
        s(full, "Reeds of a cathedral", "G Bombarde, G Trumpet 8, S Fagott, S French trumpet, S Clarion, S Prestant, G Principal 8, G Octave 4, P Contra bombarde, P Trombone, P Trumpet 8", &[(S_G, 1.0), split(48.0), (G_P, 1.0), (SPACE, 5.0), (SPACE_MIX, 0.55)]),
        s(full, "Swell behind closed shutters", "S Bourdon 16, S Violin principal, S Chimney flute 8, S Prestant, S Piccolo, S Furniture IV, S Fagott, S French trumpet, S Oboe, S Clarion", &[(PLAY, 1.0), (BOX_S, 0.12), (BOX_THICK, 0.8), (SPACE, 5.0)]).moved(DEFS.len(), 0, 3, BOX_S, 0.9),
        s(full, "Small organ, all it has", "C Bourdon 8, C Chimney flute 4, C Forest flute, C Larigot, C Sharp IV", &[(PLAY, 2.0), (SPACE, 2.0), (CHIFF, 1.5)]),
        s(full, "Bright plenum, no reeds", "G Montre, G Prestant 4, G Fifteenth, G Mixture V, G Sharp IV, G Super octave", &[(SPACE, 3.0), (EDGE, 0.25)]),
        s(full, "French grand choir", "G Cornet V, G Trumpet 8, G Clarion, G Prestant 4, C Cromorne, C Prestant 4", &[(C_G, 1.0), (SPACE, 4.0)]),
        s(full, "Crescendo on the mod wheel", "G Stopped flute, S Salicional", &[(S_G, 1.0), split(48.0), (SPACE, 4.0)]).moved(DEFS.len(), 0, 3, CRESC, 1.0),
        s(full, "State trumpets", "C State trumpets, G Principal 8, G Octave 4, G Mixture V", &[(PLAY, 2.0), (SPACE, 5.0)]),
        // ---- quiet ----
        s(soft, "Heavenly strings", "S Salicional, S Heavenly voice, P Sub bass 16", &[(PLAY, 1.0), split(48.0), (SPACE, 5.0), (SPACE_MIX, 0.6), (BOX_S, 0.7)]),
        s(soft, "Unda maris at dusk", "C Dulciana, C Unda maris, P Sub bass 16", &[(PLAY, 2.0), split(48.0), (SPACE, 5.0), (SPACE_MIX, 0.6)]),
        s(soft, "Stopped flute alone", "G Stopped flute", &[(SPACE, 2.0), (CHIFF, 1.4), (BREATH, 1.5)]),
        s(soft, "Two flutes", "C Bourdon 8, C Chimney flute 4", &[(PLAY, 2.0), (SPACE, 3.0)]),
        s(soft, "Foundation stops", "G Principal 8, G Harmonic flute, G Gamba, G Stopped flute, P Sub bass 16, P Bass flute", &[split(48.0), (SPACE, 4.0)]),
        s(soft, "Strings, closed box", "S Salicional, S Heavenly voice, S Violin principal", &[(PLAY, 1.0), (BOX_S, 0.15), (SPACE, 4.0)]).moved(DEFS.len(), 0, 3, BOX_S, 0.8),
        s(soft, "Flutes with tremulant", "S Chimney flute 8, S Octave flute", &[(PLAY, 1.0), (TREM_S, 1.0), (SPACE, 3.0)]),
        s(soft, "Organist asleep", "C Dulciana", &[(PLAY, 2.0), (SPACE, 1.0), (SAG, 0.7), (BLOWER, 0.5)]),
        s(soft, "Dulcet pair in a chapel", "C Dulcet flute, C Dulciana, C Chimney flute 4", &[(PLAY, 2.0), (SPACE, 1.0)]),
        s(soft, "Gap registration", "C Bourdon 8, C Whistle", &[(PLAY, 2.0), (SPACE, 3.0), (CHIFF, 1.3)]),
        // ---- solo ----
        s(solo, "Cornet, tune on top", "G Cornet V, S Chimney flute 8, P Sub bass 16", &[split(48.0), (SPACE, 3.0)]),
        s(solo, "Oboe with tremulant", "S Oboe, S Chimney flute 8", &[(PLAY, 1.0), (TREM_S, 1.0), (SPACE, 4.0)]),
        s(solo, "Cromorne and flute", "C Cromorne, C Chimney flute 4", &[(PLAY, 2.0), (SPACE, 3.0)]),
        s(solo, "Human voice, trembling", "S Human voice, S Chimney flute 8, S Bourdon 16", &[(PLAY, 1.0), (TREM_S, 1.0), (TREM_DEEP, 0.55), (SPACE, 5.0), (BOX_S, 0.6)]),
        s(solo, "Clarinet in the choir", "C Clarinet", &[(PLAY, 2.0), (SPACE, 4.0), (BOX_C, 0.8)]),
        s(solo, "Sesquialtera", "C Bourdon 8, C Prestant 4, C Sesquialtera II", &[(PLAY, 2.0), (TREM_C, 1.0), (TREM_DEEP, 0.25), (SPACE, 3.0)]),
        s(solo, "Harmonic flute", "G Harmonic flute", &[(SPACE, 5.0), (SPACE_MIX, 0.55)]),
        s(solo, "Melody on the swell", "G Stopped flute, S Oboe, S French trumpet, P Sub bass 16", &[(SOLO, 1.0), split(41.0), (SPACE, 4.0)]),
        s(solo, "Bass finds itself", "G Principal 8, G Octave 4, P Open wood, P Octave 8, P Sub bass 16", &[(DEEP, 1.0), (SPACE, 3.0)]),
        s(solo, "Tuba over everything", "C Tuba", &[(PLAY, 2.0), (SPACE, 5.0)]),
        s(solo, "Nazard and flute", "C Bourdon 8, C Nazard", &[(PLAY, 2.0), (SPACE, 3.0), (CHIFF, 1.3)]),
        s(solo, "Tierce in the tenor", "C Bourdon 8, C Prestant 4, C Nazard, C Forest flute, C Tierce", &[(PLAY, 2.0), (SPACE, 4.0)]),
        // ---- ages ----
        s(stage, "Renaissance regal", "C Regal, C Bourdon 8", &[(PLAY, 2.0), (SPACE, 1.0), (OFF_TUNE, 0.5), (SAG, 0.5)]),
        s(stage, "North German plenum", "G Principal 16, G Principal 8, G Octave 4, G Twelfth, G Fifteenth, G Mixture IV, G Cymbal III, P Principal 16, P Octave 8, P Choral bass, P Pedal mixture IV, P Trombone", &[split(48.0), (SPACE, 4.0), (CHIFF, 1.4), (EDGE, 0.15)]),
        s(stage, "South German sweetness", "G Quintadena, G Salicional, G Chimney flute 4", &[(SPACE, 6.0), (SPACE_MIX, 0.4)]),
        s(stage, "Italian ripieno", "G Principal 8, G Octave 4, G Fifteenth, G Larigot, G Super octave, G Furniture IV", &[(SPACE, 7.0), (EDGE, -0.2), (OFF_TUNE, 0.35), (SAG, 0.5)]),
        s(stage, "Spanish horizontal reeds", "C State trumpets, C Shawm, C Cornet III", &[(PLAY, 2.0), (SPACE, 4.0), (EDGE, 0.3)]),
        s(stage, "Classical French dialogue", "G Bourdon 8, G Prestant 4, G Cornet V, G Trumpet 8, C Cromorne, C Prestant 4", &[(C_G, 1.0), (SPACE, 3.0)]),
        s(stage, "Romantic swell", "S Violin principal, S Salicional, S Octave flute, S Oboe, S Bourdon 16", &[(PLAY, 1.0), (BOX_S, 0.5), (S_S16, 1.0), (SPACE, 5.0)]).moved(DEFS.len(), 0, 3, BOX_S, 0.6),
        s(stage, "Symphonic foundations", "G Principal 16, G Principal 8, G Harmonic flute, G Gamba, G Stopped flute, S Violin principal, S Salicional, S Oboe, P Open wood, P Violone, P Cello", &[(S_G, 1.0), (S_G16, 1.0), split(48.0), (SPACE, 5.0)]),
        s(stage, "English evening", "G Open diapason, G Dulciana, S Violin principal, S Salicional, P Open wood", &[(S_G, 1.0), split(48.0), (SPACE, 5.0), (EDGE, -0.3)]),
        s(stage, "Neobaroque and sharp", "C Quintadena, C Chimney flute 4, C Forest flute, C Larigot, C Bells III", &[(PLAY, 2.0), (SPACE, 2.0), (CHIFF, 2.2), (EDGE, 0.35)]),
        s(stage, "Village wedding", "G Principal 8, G Stopped flute, G Octave 4, G Fifteenth", &[(SPACE, 2.0), (OFF_TUNE, 0.45), (SAG, 0.45), (TRACKER, 0.4)]),
        s(stage, "Untouched since 1720", "G Principal 8, G Octave 4, G Mixture IV", &[(SPACE, 3.0), (OFF_TUNE, 0.8), (SAG, 0.8), (SWAY, 0.8), (WARM, 9.0), (TRACKER, 0.6), (BLOWER, 0.3)]),
        // ---- strange ----
        s(odd, "Only the wind", "G Whistle, G Quintadena", &[(BREATH, 3.0), (CHIFF, 3.0), (SPEAK, 3.5), (BLOWER, 0.8), (SPACE, 8.0), (SPACE_MIX, 0.7)]),
        s(odd, "Stairs without end", "S Heavenly voice, S Salicional, C Bourdon 8", &[(PLAY, 1.0), (SPACE, 8.0), (SPACE_MIX, 0.9), (FAR, 0.9), (SPEAK, 3.0)]),
        s(odd, "Bellows with a hole", "G Principal 8, G Octave 4, G Fifteenth, G Mixture V", &[(SAG, 1.0), (SWAY, 1.0), (WIND, 0.75), (TREM_G, 1.0), (TREM_SPEED, 2.2), (TREM_DEEP, 0.7), (SPACE, 7.0)]),
        s(odd, "Thirty-two feet in the crypt", "P Sub bass 32, P Sub bass 16, P Contra bombarde", &[split(72.0), (SPACE, 7.0), (SPACE_MIX, 0.6)]),
        s(odd, "Carousel in the nave", "G Stopped flute, G Open flute, G Piccolo, G Regal", &[(TREM_G, 1.0), (TREM_SPEED, 7.0), (TREM_DEEP, 0.4), (SPACE, 2.0), (CHIFF, 2.0)]),
        s(odd, "Bells made of pipes", "C Bells III, C Whistle, C Seventh", &[(PLAY, 2.0), (SPACE, 5.0), (CHIFF, 2.5)]),
        s(odd, "Frozen church", "G Principal 8, S Heavenly voice, G Gamba", &[(S_G, 1.0), (WARM, 0.0), (SPEAK, 2.5), (SPACE, 8.0), (SPACE_MIX, 0.7), (SPACE_TONE, 0.9)]),
        s(odd, "Seventh heaven", "C Bourdon 8, C Seventh, C Tierce, C Larigot, C Whistle", &[(PLAY, 2.0), (SPACE, 5.0), (TREM_C, 1.0), (TREM_DEEP, 0.2)]),
        s(odd, "Monster under the floor", "P Contra bombarde, P Trombone, P Rankett, P Sub bass 32", &[split(72.0), (WIND, 1.25), (EDGE, 0.8), (SPACE, 7.0), (SAG, 0.9)]),
        s(odd, "Far down the road", "G Principal 8, G Octave 4, G Twelfth, G Fifteenth", &[(FAR, 1.0), (SPACE, 5.0), (SPACE_MIX, 0.9), (SPACE_TONE, 0.2)]),
        // ---- single ----
        s(one, "Principal 8", "G Principal 8", &[(SPACE, 0.0)]),
        s(one, "Gamba 8", "G Gamba", &[(SPACE, 0.0)]),
        s(one, "Bourdon 16", "S Bourdon 16", &[(PLAY, 1.0), (SPACE, 0.0)]),
        s(one, "Trumpet 8", "G Trumpet 8", &[(SPACE, 0.0)]),
        s(one, "Vox angelica", "S Aeoline, S Vox angelica", &[(PLAY, 1.0), (SPACE, 3.0)]),
        s(one, "Dulcian 16", "C Dulcian", &[(PLAY, 2.0), (SPACE, 1.0)]),
    ];
    all.extend(crate::parts::trimmed(more(), LEVEL as usize, LEVELS));
    crate::parts::trimmed(all, LEVEL as usize, super::trims::TRIMS)
}

/// Pieces of the effect rack, written short.
type Fx = Vec<(C, f32)>;

fn drive(kind: f32, amount: f32, tone: f32) -> Fx {
    vec![(C::DRIVE, 1.0), (C::DRIVE_KIND, kind), (C::DRIVE_AMOUNT, amount), (C::DRIVE_TONE, tone)]
}

fn tape(amount: f32, tone: f32) -> Fx {
    drive(1.0, amount, tone)
}

fn crush(amount: f32, tone: f32) -> Fx {
    drive(4.0, amount, tone)
}

/// Low, middle and high in dB, where the middle is and where everything below ends.
fn eq(low: f32, mid: f32, at: f32, high: f32, cut: f32) -> Fx {
    vec![(C::EQ, 1.0), (C::EQ_LOW, low), (C::EQ_MID, mid), (C::EQ_FREQ, at), (C::EQ_HIGH, high), (C::EQ_CUT, cut)]
}

fn comp(amount: f32, speed: f32) -> Fx {
    vec![(C::COMP, 1.0), (C::COMP_AMOUNT, amount), (C::COMP_SPEED, speed)]
}

/// 0 room, 1 chamber, 2 hall, 3 plate, 4 church, 5 cave.
fn space(kind: f32, mix: f32, decay: f32, tone: f32) -> Fx {
    vec![(C::REVERB, 1.0), (C::REVERB_KIND, kind), (C::REVERB_MIX, mix), (C::REVERB_DECAY, decay), (C::REVERB_TONE, tone)]
}

/// Kind 0 clean, 1 tape, 2 ping-pong, 3 dub. Time 5 quarter, 7 eighth, 8 dotted eighth, 9 eighth triplet, 10 sixteenth.
fn echo(kind: f32, time: f32, back: f32, mix: f32, tone: f32) -> Fx {
    vec![(C::DELAY, 1.0), (C::DELAY_KIND, kind), (C::DELAY_SYNC, time), (C::DELAY_BACK, back), (C::DELAY_MIX, mix), (C::DELAY_TONE, tone)]
}

/// 0 chorus, 1 ensemble, 2 flanger, 3 detune.
fn chorus(kind: f32, rate: f32, depth: f32, mix: f32) -> Fx {
    vec![(C::CHORUS, 1.0), (C::CHORUS_KIND, kind), (C::CHORUS_RATE, rate), (C::CHORUS_DEPTH, depth), (C::CHORUS_MIX, mix)]
}

fn phaser(rate: f32, depth: f32, back: f32, mix: f32) -> Fx {
    vec![(C::PHASER, 1.0), (C::PHASER_RATE, rate), (C::PHASER_DEPTH, depth), (C::PHASER_BACK, back), (C::PHASER_MIX, mix)]
}

/// In time with the song. 0 left and right, 1 loudness, 2 filter.
fn pulse(kind: f32, time: f32, depth: f32) -> Fx {
    vec![(C::TREM, 1.0), (C::TREM_KIND, kind), (C::TREM_SYNC, time), (C::TREM_DEPTH, depth)]
}

/// The same at a speed of its own.
fn sway(kind: f32, rate: f32, depth: f32) -> Fx {
    vec![(C::TREM, 1.0), (C::TREM_KIND, kind), (C::TREM_RATE, rate), (C::TREM_DEPTH, depth)]
}

/// A slow oscillator that follows the song. Shape 0 sine, 1 triangle, 2 rise, 3 fall, 4 square, 5 random, 6 drift.
fn lfo(time: f32, shape: f32) -> Fx {
    vec![(C::LFO1_SYNC, time), (C::LFO1_SHAPE, shape)]
}

/// Registrations for beats, songs and films of today.
fn more() -> Vec<Preset> {
    let own = DEFS.len();
    let s = |bank: &str, name: &str, stops: &str, set: &[(P, f32)], rack: &[Fx]| {
        // On all of these macro 1 sharpens the pipes, macro 2 brings the wind and macro 3 the building.
        draw(Preset::new(bank, name), stops)
            .with(set)
            .fx(own, &rack.concat())
            .moved(own, 3, 10, EDGE, 0.4)
            .moved(own, 4, 11, BREATH, 0.6)
            .moved(own, 5, 12, SPACE_MIX, 0.5)
    };
    let (full, soft, solo, odd) = ("Full organ", "Quiet", "Solo stops", "Strange places");
    let (beats, film) = ("Beats and loops", "Film and pads");
    let split = (FEET_BELOW, 48.0);
    vec![
        // ---- beats ----
        s(
            beats,
            "Dark chapel loop",
            "G Stopped flute, G Quintadena, G Dulciana",
            &[(SPACE, 2.0), (SPACE_MIX, 0.3), (WARM, 30.0), (BLOWER, 0.3), (EDGE, -0.4)],
            &[tape(0.5, 0.3), chorus(0.0, 0.45, 0.8, 0.8), eq(2.0, 2.0, 600.0, -9.0, 60.0)],
        ),
        s(
            beats,
            "Plenum stab, dry",
            "G Principal 8, G Octave 4, G Fifteenth, G Mixture V, G Cymbal III",
            &[(SPACE, 0.0), (SPEAK, 0.4), (CHIFF, 1.8), (EDGE, 0.4), (SAG, 0.0)],
            &[comp(0.8, 0.9), drive(0.0, 0.35, 0.8), space(3.0, 0.24, 1.0, 0.7)],
        ),
        s(
            beats,
            "Gated flutes",
            "G Harmonic flute, G Octave flute, G Piccolo",
            &[(SPACE, 0.0), (CHIFF, 1.5), (SPEAK, 0.5)],
            &[pulse(1.0, 10.0, 1.0), echo(2.0, 8.0, 0.45, 0.35, 0.6), space(3.0, 0.24, 2.4, 0.6)],
        ),
        s(
            beats,
            "Crypt techno",
            "G Bombarde, G Dulcian, G Fifteenth, G Furniture IV",
            &[(SPACE, 7.0), (SPACE_MIX, 0.25), (EDGE, 0.5)],
            &[drive(0.0, 0.6, 0.6), pulse(2.0, 1.0, 1.0), echo(1.0, 7.0, 0.4, 0.2, 0.3)],
        ),
        s(
            beats,
            "Choir loft on the telephone",
            "G Principal 8, G Human voice, G Octave 4",
            &[(SPACE, 3.0), (SPACE_MIX, 0.35), (TREM_G, 1.0), (TREM_DEEP, 0.6)],
            &[eq(-18.0, 9.0, 1400.0, -16.0, 450.0), drive(0.0, 0.5, 0.45), comp(0.7, 0.6)],
        ),
        s(
            beats,
            "Floor of pipes",
            "G Sub bass 32, G Sub bass 16, G Principal 16",
            &[(SPACE, 0.0), (SPEAK, 0.4), (CHIFF, 1.2), (WARM, 4.0)],
            &[drive(0.0, 0.55, 0.35), comp(0.7, 0.7), eq(4.0, 2.0, 500.0, -4.0, 22.0)],
        ),
        s(
            beats,
            "Dungeon game",
            "G Octave 4, G Fifteenth, G Larigot",
            &[(SPACE, 0.0), (WARM, 0.0), (CHIFF, 0.0), (SPEAK, 0.3)],
            &[crush(0.7, 0.7), echo(0.0, 10.0, 0.3, 0.25, 0.6)],
        ),
        s(
            beats,
            "Heaven, ducking",
            "S Salicional, S Heavenly voice, S Chimney flute 4, S Unda maris",
            &[(PLAY, 1.0), (SPACE, 4.0), (SPACE_MIX, 0.3)],
            &[pulse(1.0, 5.0, 1.0), chorus(1.0, 0.4, 0.7, 0.6), comp(0.5, 0.6)],
        ),
        s(
            beats,
            "Old hymn, new drums",
            "G Principal 8, G Stopped flute, G Dulciana",
            &[(SPACE, 3.0), (SPACE_MIX, 0.4), (OFF_TUNE, 0.7), (SAG, 0.7)],
            &[eq(-12.0, 5.0, 900.0, -16.0, 220.0), crush(0.4, 0.42), pulse(1.0, 7.0, 0.7)],
        ),
        s(
            beats,
            "Short pipes, wide echo",
            "G Whistle, G Fifteenth, G Nazard",
            &[(SPACE, 0.0), (CHIFF, 3.0), (SPEAK, 0.3), (SPREAD, 1.0)],
            &[pulse(1.0, 7.0, 1.0), echo(2.0, 9.0, 0.6, 0.45, 0.5), space(5.0, 0.3, 4.0, 0.6)],
        ),
        // ---- solo ----
        s(
            solo,
            "Pan flute",
            "G Hollow flute",
            &[(CHIFF, 3.0), (BREATH, 3.0), (SPEAK, 0.5), (EDGE, -0.4), (SPACE, 1.0), (SPACE_MIX, 0.4)],
            &[],
        ),
        s(
            solo,
            "Recorders in a circle",
            "G Open flute, G Forest flute",
            &[(CHIFF, 1.6), (BREATH, 1.4), (OFF_TUNE, 0.6), (SPACE, 1.0), (SPREAD, 1.0), (EDGE, 0.2)],
            &[],
        ),
        s(
            solo,
            "Horn across the valley",
            "S Horn, S Violin principal",
            &[(PLAY, 1.0), (BOX_S, 0.6), (FAR, 0.9), (SPACE, 4.0), (SPACE_MIX, 0.6), (SPEAK, 1.8)],
            &[],
        ),
        s(
            solo,
            "Cor anglais in the mist",
            "S Cor anglais, S Aeoline",
            &[(PLAY, 1.0), (TREM_S, 1.0), (TREM_SPEED, 4.8), (TREM_DEEP, 0.5), (BOX_S, 0.5), (SPACE, 5.0), (SPACE_MIX, 0.6)],
            &[],
        ),
        s(
            solo,
            "Shawms on market day",
            "G Shawm, G Regal, G Sesquialtera II",
            &[(SPACE, 0.0), (OFF_TUNE, 0.8), (EDGE, 0.5), (CHIFF, 0.6), (SAG, 0.6)],
            &[],
        ),
        s(
            solo,
            "Rankett, growling in a fifth",
            "G Rankett, G Nazard",
            &[(SPACE, 1.0), (SPACE_MIX, 0.25), (SPEAK, 1.6), (EDGE, 0.4), (TRACKER, 0.6), (OFF_TUNE, 0.6)],
            &[drive(0.0, 0.45, 0.6)],
        ),
        s(
            solo,
            "French trumpet, close to the case",
            "S French trumpet, S Piccolo",
            &[(PLAY, 1.0), (SPACE, 1.0), (SPACE_MIX, 0.15), (FAR, 0.0), (EDGE, 0.5), (TREM_S, 1.0), (TREM_SPEED, 6.8), (TREM_DEEP, 0.3)],
            &[echo(1.0, 10.0, 0.15, 0.2, 0.5)],
        ),
        s(
            solo,
            "Clarinet, two octaves",
            "C Clarinet, C Piccolo",
            &[(PLAY, 2.0), (SPACE, 6.0), (SPACE_MIX, 0.35), (TREM_C, 1.0), (TREM_SPEED, 6.4), (TREM_DEEP, 0.25)],
            &[],
        ),
        // ---- quiet ----
        s(soft, "Dulciana with a whistle", "G Dulciana, G Whistle", &[(SPACE, 3.0), (SPACE_MIX, 0.5), (EDGE, -0.2)], &[]),
        s(soft, "Hollow quints", "G Quintadena, G Larigot, G Nazard", &[(SPACE, 2.0), (SPEAK, 1.6), (EDGE, -0.3)], &[]),
        s(
            soft,
            "Viola and cello stops",
            "S Viola, S Cello, S Violina",
            &[(PLAY, 1.0), (TREM_S, 1.0), (TREM_DEEP, 0.3), (SPACE, 6.0), (SPACE_MIX, 0.4), (SPEAK, 2.0)],
            &[],
        ),
        s(
            soft,
            "From the room next door",
            "G Gamba, G Chimney flute 8",
            &[(FAR, 1.0), (SPACE, 1.0), (SPACE_MIX, 0.8), (CASE, 4.0), (SPACE_TONE, 0.15), (BLOWER, 0.5), (TRACKER, 0.7)],
            &[eq(4.0, 0.0, 900.0, -15.0, 40.0)],
        ),
        // ---- full ----
        s(
            full,
            "Out of the church, bells ringing",
            "G Principal 16, G Principal 8, G Octave 4, G Mixture V, G Trumpet 8, C State trumpets, C Bells III, P Trombone, P Open wood, P Octave 8",
            &[(C_G, 1.0), split, (G_P, 1.0), (SPACE, 4.0), (SPACE_MIX, 0.5)],
            &[],
        ),
        s(
            full,
            "Concert hall, brass on top",
            "C Tuba, C Horn, G Open diapason, G Principal 16, G Octave 4, P Contra bombarde, P Open wood",
            &[(C_G, 1.0), split, (G_P, 1.0), (SPACE, 6.0), (SPACE_MIX, 0.35), (WIND, 1.15)],
            &[],
        ),
        s(
            full,
            "Small box, big noise",
            "C Stopped flute, C Prestant 4, C Super octave, C Cymbal III, C Regal",
            &[(PLAY, 2.0), (SPACE, 1.0), (EDGE, 0.4), (CHIFF, 1.8), (SAG, 0.8), (TRACKER, 0.6)],
            &[],
        ),
        s(
            full,
            "Plenum through a guitar amp",
            "G Principal 8, G Octave 4, G Twelfth, G Trumpet 8",
            &[(SPACE, 1.0), (SPACE_MIX, 0.2), (TREM_G, 1.0), (TREM_DEEP, 0.35)],
            &[drive(2.0, 0.6, 0.45), eq(0.0, 3.0, 900.0, -6.0, 90.0), space(2.0, 0.25, 2.4, 0.4)],
        ),
        // ---- film ----
        s(
            film,
            "Organ backwards",
            "G Principal 8, G Harmonic flute, G Octave 4, G Unda maris",
            &[(SPACE, 5.0), (SPACE_MIX, 0.5)],
            &[lfo(4.0, 2.0)],
        )
        .moved(own, 0, 1, LEVEL, 0.3),
        s(
            film,
            "Minutes passing",
            "G Stopped flute, G Open flute, G Forest flute, G Sub bass 16",
            &[(SPACE, 5.0), (SPACE_MIX, 0.5), (CHIFF, 0.4)],
            &[pulse(1.0, 7.0, 0.5), echo(2.0, 8.0, 0.5, 0.25, 0.4)],
        ),
        s(
            film,
            "Bellows sinking",
            "G Principal 8, G Gamba, G Quintadena",
            &[(SPACE, 7.0), (SPACE_MIX, 0.5), (SAG, 1.0), (SWAY, 1.0)],
            &[lfo(2.0, 3.0), space(5.0, 0.3, 5.0, 0.3)],
        )
        .moved(own, 0, 1, WIND, 0.45),
        s(
            film,
            "Strings behind the stars",
            "S Heavenly voice, S Vox angelica, S Aeoline, S Violina",
            &[(PLAY, 1.0), (SPACE, 5.0), (SPACE_MIX, 0.6), (SPREAD, 1.0), (SPEAK, 3.0)],
            &[chorus(1.0, 0.25, 1.0, 0.8), phaser(0.06, 0.8, 0.5, 0.5), space(5.0, 0.45, 12.0, 0.7)],
        ),
        s(
            film,
            "Couplers in time",
            "G Stopped flute, S French trumpet, S Furniture IV, S Prestant 4",
            &[(S_G, 1.0), (SPACE, 4.0), (SPACE_MIX, 0.4), (TRACKER, 0.8)],
            &[lfo(5.0, 4.0)],
        )
        .moved(own, 0, 1, S_G, -0.6),
        s(
            film,
            "Mixtures through a slow phaser",
            "G Montre, G Mixture V, G Sharp IV",
            &[(SPACE, 3.0), (SPACE_MIX, 0.3)],
            &[phaser(0.09, 1.0, 0.8, 0.9), space(2.0, 0.3, 5.0, 0.5)],
        ),
        s(
            film,
            "The ground opens",
            "G Sub bass 32, G Contra bombarde, G Rankett",
            &[(SPACE, 8.0), (SPACE_MIX, 0.6), (EDGE, 0.3)],
            &[drive(0.0, 0.4, 0.4), sway(2.0, 0.1, 0.8)],
        ),
        // ---- strange ----
        s(
            odd,
            "Gamelan made of pipes",
            "G Bells III, G Seventh, G Tierce",
            &[(CHIFF, 2.5), (SPEAK, 0.3), (SPACE, 2.0), (WARM, 0.0)],
            &[pulse(1.0, 9.0, 0.95), echo(2.0, 11.0, 0.4, 0.3, 0.6)],
        ),
        s(
            odd,
            "Harmonium in disguise",
            "G Regal, G Dulciana, G Human voice",
            &[(SPACE, 0.0), (SAG, 1.0), (SWAY, 0.8), (BLOWER, 0.5), (EDGE, -0.6), (SPEAK, 2.5)],
            &[drive(0.0, 0.3, 0.35)],
        ),
        s(
            odd,
            "Overblown",
            "G Harmonic flute, G Open flute, G Bourdon 16",
            &[(WIND, 1.3), (BREATH, 3.0), (EDGE, 1.0), (CHIFF, 3.0), (OFF_TUNE, 1.0), (SPACE, 8.0), (SPACE_MIX, 0.4)],
            &[],
        ),
    ]
}

/// Makes the sounds of [`more`] as loud as their neighbours, measured with the same phrase.
const LEVELS: &[(&str, f32)] = &[
    ("Dark chapel loop", 6.5),
    ("Plenum stab, dry", 7.0),
    ("Gated flutes", 7.5),
    ("Crypt techno", 6.0),
    ("Choir loft on the telephone", 6.5),
    ("Floor of pipes", 1.0),
    ("Dungeon game", 7.0),
    ("Heaven, ducking", 12.5),
    ("Old hymn, new drums", 12.0),
    ("Short pipes, wide echo", 12.0),
    ("Pan flute", 10.0),
    ("Recorders in a circle", 10.0),
    ("Horn across the valley", 13.5),
    ("Cor anglais in the mist", 17.0),
    ("Shawms on market day", 4.5),
    ("Clarinet, two octaves", 10.5),
    ("Dulciana with a whistle", 15.5),
    ("Hollow quints", 12.5),
    ("Viola and cello stops", 9.5),
    ("From the room next door", 3.0),
    ("Out of the church, bells ringing", 1.0),
    ("Concert hall, brass on top", 0.5),
    ("Small box, big noise", 6.0),
    ("Plenum through a guitar amp", 8.5),
    ("Organ backwards", -1.5),
    ("Minutes passing", 8.0),
    ("Bellows sinking", 11.0),
    ("Strings behind the stars", 14.5),
    ("Couplers in time", 8.0),
    ("Mixtures through a slow phaser", 8.5),
    ("The ground opens", 5.0),
    ("Gamelan made of pipes", 17.0),
    ("Harmonium in disguise", 10.0),
    ("Overblown", 2.5),
    ("Rankett, growling in a fifth", 7.5),
    ("French trumpet, close to the case", 2.5),
];
