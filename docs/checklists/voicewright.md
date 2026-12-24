# Voicewright against Auto-Tune Pro 11 and Melodyne 5 (one voice)

Sources, read on 2026-12-24: https://www.soundonsound.com/reviews/antares-auto-tune-pro-11, https://www.antarestech.com/products/auto-tune/pro, https://services.celemony.com/en/melodyne/melodyne-5-editions. "Measured" is from `crates/voice/src/voicewright/tests.rs` and `crates/voice/src/tests.rs`, with a calculated test voice (formants, vibrato, scoops, consonants, breath). No real singer was recorded.

| Feature | Paid plugin | Ours | |
|---|---|---|---|
| Automatic correction, slow to instant | yes | yes, 0 to 800 ms; a sung test melody ends up 0.9 to 1.4 cents off at the fastest setting (measured) | matched |
| Keys and scales, every note on, off or left alone | yes | 38 scales, 12 notes with four states | matched |
| Own scale | yes | on/off per note, and every note by itself in cents | matched |
| Temperaments, other concert pitch | yes | yes, and concert pitch taken from the singer | matched |
| Reads a tuning file | not found | **no** | |
| Key finder | separate plugin | built in, with a button that sets key and scale | better |
| Notes from the keyboard | yes | as a scale, as the melody, or in any octave | matched |
| Humanise, natural vibrato, only when close | yes | yes, and a zone of small faults that pass | matched |
| Vibrato that is added | shape, speed, onset, variation | the same, for pitch, loudness and throat, and on the mod wheel | matched |
| Vibrato does not change the note that is aimed at | yes | yes, can be switched off | matched |
| Throat kept, throat length, transpose, stay in the scale | yes | yes | matched |
| Classic mode | yes, from the first version | own model of audible steps | not compared by ear |
| Mode for playing live | yes | yes; 2.8 to 3.9 cents off (measured) | the host must start the audio again after switching |
| Voice types | five | five | matched |
| Notes along the song: move, cut, join, mute, level, throat, slide, vibrato, drift | yes (graph mode, or the whole of Melodyne) | yes; a note that was moved and flattened is at most 5.3 cents off (measured) | matched for one voice |
| Lines drawn by hand | yes | yes | matched |
| Correct everything with one button | yes | "Tune", for all or for the chosen notes | matched |
| Moves notes in time, makes them longer | yes | **no**: a plugin that runs along cannot change when something is sung | missing |
| Reads the song without playing it (ARA) | yes | **no**: the song has to be played once | missing |
| Chords of guitar or piano, note by note | Melodyne Editor | **no**, one voice only | missing |
| Loudness of the s sounds by themselves, fades of single notes | Melodyne Assistant | **no** | missing |
| Notes as a MIDI file | yes | **no** | missing |
| Harmony voices | four in Auto-Tune Pro 11 | in Harmonywright | another plugin |
| Longest song | not stated | 512 bars of four quarters, 2048 notes | limit |
| Ready settings | not counted | 43 | |
| LFOs, macros, connections to every control | no | yes | better |


Not compared by ear against the paid plugins: they are not on this PC.
