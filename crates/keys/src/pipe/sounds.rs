//! The built-in registrations of Pipewright.

use super::P::{self, *};
use super::{DEFS, PLACED, PLACES, RANKS, STOPS, USUAL};
use wright_core::Preset;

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
    let all = vec![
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
    crate::parts::trimmed(all, LEVEL as usize, super::trims::TRIMS)
}
