# Bendwright against the Whammy DT and V, SoundShifter and Crystallizer

Sources, read on 2026-12-24: https://www.premierguitar.com/gear/digitech-whammy-dt-pedal-review, https://www.musicradar.com, https://www.kvraudio.com/product/soundshifter-by-waves, https://www.soundtoys.com (manual of Crystallizer). "Measured" is from `crates/voice/src/bendwright/tests.rs`, with calculated strings.

| Feature | Paid | Ours | |
|---|---|---|---|
| Bends one note | yes | at most 0.11 cents off, what lies beside it is 57 to 63 dB below | matched |
| Bends chords | yes (Whammy V, DT) | six strings at once; what lies beside the right notes is 17.5 dB (two octaves up) to 28.6 dB below the whole | not compared by ear |
| Range | dive bomb, two octaves up | three octaves either way, heel and toe free | better |
| Answers | not stated | chords 19 ms at Tight 20 %, 11 ms at 50 %, 4 ms at 100 %; one note 0.3 ms | |
| Old warbling sound | Classic mode | own model of two heads that take turns | not compared by ear |
| Moved by | treadle, MIDI | mouse, wheel, expression pedal, pitch wheel, keys, automation | matched |
| A real treadle | yes | **no**, needs a MIDI pedal | |
| Harmonies | 9 pairs of fixed distances | two more voices, any distance or in 38 scales; measured in A minor, no wrong note | better |
| Detune | shallow and deep | 0 to 60 cents, left and right | matched |
| Drop tune | 7 semitones and an octave, up or down | the same with the treadle at the toe | matched |
| Momentary switch with its own speed | yes (DT) | at every pick, or by automation with times for up and down | matched |
| Moves with the beat | no | there, there and back, or up to 16 steps | better |
| Drawn curves along the song | SoundShifter (offline only) | automation of the host | partly |
| Changes the time, too | SoundShifter (offline) | **no** | missing |
| Body kept | no | yes, chords too; 4.4 dB from a real singer of the new note, 8.8 dB without | better |
| Reversed pieces with pitch and repeats | Crystallizer, up to 4 octaves, gate and duck | two octaves, free or with the beat, repeats | no gate or duck |
| Slip of all partials, ring | no | yes; measured, nothing left at the old note | better |
| Hold a chord and bend it | no | yes; as loud after four seconds as at the start | better |
| Ready settings | | 39, from -23 to -14.5 dB, none clips | |

Not compared by ear against the paid plugins: they are not on this PC.
