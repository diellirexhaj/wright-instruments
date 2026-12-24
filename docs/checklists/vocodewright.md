# Vocodewright against VocalSynth 2, TAL-Vocoder and Orange Vocoder IV

Sources, read on 2026-12-24: https://www.izotope.com/en/products/vocalsynth/features, https://tal-software.com/downloads/docs/TAL-Vocoder-UserManual.pdf, https://www.soundonsound.com/reviews/zynaptiq-orange-vocoder-iv, https://www.zynaptiq.com/orangevocoder. "Measured" is from `crates/voice/src/vocodewright/tests.rs`, with calculated voices.

| Feature | Paid plugin | Ours | |
|---|---|---|---|
| Kinds of vocoder | 24 (Orange), 5 modules (VocalSynth) | 3: bands, speech model, talk box | fewer |
| Several kinds mixed | yes (VocalSynth) | **no**, one at a time | missing |
| Bands | 11 (TAL); not found for the others | 8 to 64 in nine sizes; flat within 1.2 dB | more than TAL |
| Bands moved, stretched | yes (Orange) | yes, two octaves either way; 0.6 to 0.9 dB from a singer of that size | matched |
| Which band drives which | yes (Orange) | four ways: straight, neighbours, upside down, mixed | fewer |
| Tone over the bands | yes | drawn into the picture | matched |
| Words that can be understood | not stated | of the movement of the voice 0.77 to 0.88 is kept with bands, 0.81 with the speech model, 0.74 with the talk box | not compared by ear |
| S and T | yes | from the voice or as noise, with their own border | matched |
| Speech model (LPC) | yes (Compuvox) | 8 to 56 tubes | matched |
| Talk box | yes | loudspeaker, tube of 40 to 240 cm, mouth | matched |
| Own synth | 64 voices with many shapes (Orange) | 10 notes, saw, pulse, octave below, noise, 7 in unison | simpler |
| Second input as the sound to speak | yes | yes | matched |
| Second input as the voice | TAL | **no**, the voice is always the main input | missing |
| Notes from the keyboard | yes | yes, one line or chords, one key for a whole chord, keys that stay | matched |
| Notes without a keyboard | auto modes (VocalSynth), quantizer (Orange) | songs of up to 8 chords, chords that are learned, or the own melody moved into the scale; right note in every bar | better |
| Freeze | yes (Orange) | yes; same loudness three seconds later | matched |
| Rhythm | not found | 16 steps with the beat | better |
| Effects behind it | seven (VocalSynth), reverb and more (Orange) | rust, old chip, ensemble, echo, room | fewer |
| Delay | not stated | half of the loudness after 13 ms (bands), 27 ms (speech model), 18 ms (talk box) | |
| Ready settings | several hundred | 37, from -23 to -14.5 dB, none clips | fewer |

Not compared by ear against the paid plugins: they are not on this PC.
