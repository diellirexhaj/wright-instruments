# Harmonywright against Harmony Engine Evo, Little AlterBoy and Nectar 4 Voices

Sources, read on 2026-12-24: https://www.sweetwater.com/store/detail/HarmonyEng--antares-harmony-engine-evo-plug-in, https://www.kvraudio.com/news/antares-releases-harmony-engine-evo-vocal-modeling-harmony-generator-12058, https://www.pluginboutique.com/products/1807, https://www.izotope.com/en/products/nectar/features. "Measured" is from `crates/voice/src/harmonywright/tests.rs`, with calculated voices.

| Feature | Paid plugin | Ours | |
|---|---|---|---|
| Harmony voices | 4 (Harmony Engine), up to 8 (Nectar 4) | 8 | matched |
| Singers per voice | 2, 4, 8 or 16 (Harmony Engine) | 1 to 4 | fewer: at most 32 singers in all |
| In key and scale | yes | 38 scales; H-SCALE | matched |
| Fixed distances | yes | yes, also fractions of a semitone | matched |
| Chords from the keyboard | yes | as played, or in the octave of the singer; keys can stay | matched |
| Chords by name | yes (Harmony Engine) | **no**, by steps of the scale or keys | missing |
| Stored chords, switched while singing | 15 presets in Harmony Engine | 6 chords, by automation or by the keys C1 to F1 | fewer |
| Throat, place, level per voice | yes | yes; H-THROAT | matched |
| Vibrato per voice | yes | yes, and it can follow the lead's own | matched |
| Humanise pitch and timing | yes | pitch, timing, throats, scoops, each by itself; H-LOOSE | matched |
| Doubler | Nectar | two more singers of the same line | matched |
| Freeze pitch and formants | yes (Harmony Engine) | holds the sound for ever and still follows chords; H-FREEZE | matched |
| Lead corrected in tune | Nectar has its own module | one knob, 0 to 100 % | matched |
| One voice moved in pitch and throat, robot voice | Little AlterBoy | yes with one voice and the lead off, but no drive | partly |
| Mixer picture, voices moved with the mouse | yes (Nectar) | knobs per voice, the picture shows notes only | missing |
| Styles made ready | 11 plus 8 for the Backer (Nectar) | 32 | |
| Other voices that sing (Backer) | yes, 8 (Nectar) | **no**: every singer is made from the one that is recorded | missing |
| Several voices or chords as input | no | no, one voice only | |
| Delay | not stated | 29 ms told to the host, or 0 with the harmonies 29 ms later | |

Not compared by ear against the paid plugins: they are not on this PC.
