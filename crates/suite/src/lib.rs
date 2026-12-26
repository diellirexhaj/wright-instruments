//! All plugins in one file, which keeps the download small: they share everything but their sound.

use nice_plug::prelude::*;
use wright_core::Spec;
use wright_shell::{Shell, Unit};

macro_rules! suite {
    ($( $name:ident $id:literal = $spec:path ),* $(,)?) => {
        /// The types that hosts load.
        pub mod units {
            use super::*;
            $(
                pub struct $name;
                impl Unit for $name {
                    const SPEC: &'static Spec = &$spec;
                    const CLAP_ID: &'static str = concat!("io.github.diellirexhaj.wright.", $id);
                }
            )*
        }
        pub const ALL: &[(&str, &Spec)] = &[ $( ($id, &$spec) ),* ];
        nice_export_vst3!( $( Shell<units::$name> ),* );
        nice_export_clap!( $( Shell<units::$name> ),* );
    };
}

suite! {
    Hammerwright "hammerwright" = wright_keys::hammer::SPEC,
    Tinewright "tinewright" = wright_keys::tine::SPEC,
    Wheelwright "wheelwright" = wright_keys::wheel::SPEC,
    Pipewright "pipewright" = wright_keys::pipe::SPEC,
    Squeezewright "squeezewright" = wright_keys::reed::SPEC,
    Ensemblewright "ensemblewright" = wright_keys::ens::SPEC,
    Wavewright "wavewright" = wright_synths::wave::SPEC,
    Analogwright "analogwright" = wright_synths::analog::SPEC,
    Opwright "opwright" = wright_synths::fm::SPEC,
    Chipwright "chipwright" = wright_synths::chip::SPEC,
    Acidwright "acidwright" = wright_synths::acid::SPEC,
    Cloudwright "cloudwright" = wright_synths::cloud::SPEC,
    Fretwright "fretwright" = wright_plucked::fret::SPEC,
    Lowwright "lowwright" = wright_plucked::low::SPEC,
    Lutewright "lutewright" = wright_plucked::lute::SPEC,
    Stringwright "stringwright" = wright_bows::strings::SPEC,
    Windwright "windwright" = wright_bows::winds::SPEC,
    Brasswright "brasswright" = wright_bows::brass::SPEC,
    Choirwright "choirwright" = wright_bows::choir::SPEC,
    Drumwright "drumwright" = wright_drums::drum::SPEC,
    Beatwright "beatwright" = wright_drums::beat::SPEC,
    Subwright "subwright" = wright_drums::sub::SPEC,
    Malletwright "malletwright" = wright_drums::mallet::SPEC,
    Palmwright "palmwright" = wright_drums::palm::SPEC,
    Basswright "basswright" = wright_plucked::stack::SPEC,
    Woodwright "woodwright" = wright_plucked::saddle::SPEC,
    Voicewright "voicewright" = wright_voice::voicewright::SPEC,
    Harmonywright "harmonywright" = wright_voice::harmonywright::SPEC,
    Vocodewright "vocodewright" = wright_voice::vocodewright::SPEC,
    Bendwright "bendwright" = wright_voice::bendwright::SPEC,
    Eqwright "eqwright" = wright_mix::eq::SPEC,
    Compwright "compwright" = wright_mix::comp::SPEC,
    Limitwright "limitwright" = wright_mix::limit::SPEC,
    Bandwright "bandwright" = wright_mix::band::SPEC,
    Loudwright "loudwright" = wright_mix::master::SPEC,
    Clearwright "clearwright" = wright_polish::clear::SPEC,
    Duckwright "duckwright" = wright_polish::room::SPEC,
    Esswright "esswright" = wright_polish::ess::SPEC,
    Punchwright "punchwright" = wright_polish::punch::SPEC,
    Widewright "widewright" = wright_polish::wide::SPEC,
    Exciterwright "exciterwright" = wright_polish::fizz::SPEC,
    Hallwright "hallwright" = wright_space::hall::SPEC,
    Echowright "echowright" = wright_space::echo::SPEC,
    Tapewright "tapewright" = wright_space::tape::SPEC,
    Satwright "satwright" = wright_space::sat::SPEC,
    Rotorwright "rotorwright" = wright_space::rotor::SPEC,
    Pumpwright "pumpwright" = wright_rhythm::pump::SPEC,
    Filterwright "filterwright" = wright_rhythm::filter::SPEC,
    Phasewright "phasewright" = wright_rhythm::phase::SPEC,
    Glitchwright "glitchwright" = wright_rhythm::glitch::SPEC,
    Gatewright "gatewright" = wright_rhythm::gate::SPEC,
    Risewright "risewright" = wright_moves::rise::SPEC,
    Chantwright "chantwright" = wright_voices::chant::SPEC,
    Hazewright "hazewright" = wright_haze::mist::SPEC,
    Scratchwright "scratchwright" = wright_moves::scratch::SPEC,
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Hosts know a parameter only by a number that is made from its id. Two with the same number
    /// would move together.
    #[test]
    fn every_parameter_has_a_number_of_its_own() {
        for (id, spec) in ALL {
            let mut seen = std::collections::BTreeMap::new();
            for d in spec.all_defs() {
                // As in `hash_param_id` of nice-plug.
                let number = d.id.bytes().fold(0u32, |h, c| h.wrapping_mul(31).wrapping_add(c as u32)) & !(1 << 31);
                if let Some(other) = seen.insert(number, d.id) {
                    panic!("{id}: {} and {other}", d.id);
                }
            }
        }
    }

    /// Hosts and saved projects know the plugins by these.
    #[test]
    fn every_plugin_has_an_id_of_its_own() {
        for (i, (id, spec)) in ALL.iter().enumerate() {
            assert_eq!(*id, spec.id);
            assert_eq!(spec.name.to_lowercase(), spec.id);
            for (_, other) in &ALL[..i] {
                assert_ne!(spec.class(), other.class(), "{id} and {}", other.id);
            }
        }
    }
}
