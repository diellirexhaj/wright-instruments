# Hazewright against Output Portal and Arturia Efx FRAGMENTS

What the paid ones do was read on the pages below on 26 December 2026, not tried by hand. "Measured" is from `crates/haze/src/mist/tests.rs`.

| Feature | Paid | Ours | |
|---|---|---|---|
| Grains | both: length, density, pitch, spray, spread | length 10 ms to 2 s, up to 40 in the air, stray up to 3 s, uneven, edges, spread, share that runs backwards | matched |
| Where grains read | FRAGMENTS: by speed, offset or manual scan | up to 4 s behind, free or in beats; pace −200 to 200 %; takes hold anew every 1/8 to 4 bars | matched |
| Stretched and backwards echoes | Portal: stretch; FRAGMENTS: forward, reverse, both ways, random | half speed takes twice as long at the same pitch, backwards arrives on its sample (measured) | matched; see below |
| In time | both: tempo-synced grains | grains on 4 bars to 1/32 with triplets and dots, start within 1 ms (measured) | matched |
| Heights | Portal: locked to a scale; FRAGMENTS: 15 scales, ±3 octaves | 37 bars from −12 to +24 semitones, each drawn as loud as it should be; six sets; keys can set the pitch | freer, but no list of scales |
| Climbing octaves | not named on the pages | what comes back is lifted again each time round | |
| Freeze | not found on the pages read | a button (the moon), on 1/16 to the bar, by itself in 16 steps, or while a key is held; stays within 1.5 dB for 20 s (measured) | |
| Blur | not named on the pages | spectral blur of 0.1 to 60 s with random phases | |
| Reverb and return | Portal: 7 effects, compressor, filter; FRAGMENTS: two effect slots | valley (reverb), return with low and high cut, ducking, width | fewer effects inside |
| Movement | Portal: two looping envelopes, XY; FRAGMENTS: step sequencer, 9 paths in space | the LFOs, macros and matrix of every Wright plugin; place and pitch by dragging in the landscape | no paths in space |
| Picture | Portal: visualiser | a valley whose hills are the last seconds of sound; every grain is a lantern at its place and height | |
| Sounds | Portal: over 250 | 53, each measured for level | far fewer |
| Room | not stated | ring only as long as the settings need, 16 bit; 0.25 to 1.6 MB, 0.64 MB on average, given back when it is not used (measured) | |
| Load | not stated | 4.2 % of real time on one core in the slowest sound (measured) | |

## Falls short

- Grains are not lined up with the wave of the sound, so very slow echoes of single pure tones sound rough; the pitch stays within 35 cents (measured).
- No choice of scales by name, no step sequencer for single grain settings, no paths in space.
- When the memory grows, it takes a moment until the older sound is there: nobody can play back what was not kept.
- Peaks of the mist above −8 dB are rounded; two sounds still reach just above full scale with loud music (1.04 and 1.08).
- Not compared by ear with the paid ones. Loudness was measured with one piece of test music only.

## Sources

- pluginboutique.com/products/5458, musicradar.com (review of Portal), gearnews.com
- arturia.com (Efx FRAGMENTS), soundonsound.com/reviews/arturia-efx-fragments, cdm.link
