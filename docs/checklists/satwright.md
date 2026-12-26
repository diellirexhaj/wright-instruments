# Satwright against FabFilter Saturn 2, Soundtoys Decapitator and iZotope Trash 2

What the paid ones do was read on the pages below, not tried by hand. "Measured" is from `crates/space/src/sat/tests.rs` and `src/fast.rs`.

| Feature | Paid | Ours | |
|---|---|---|---|
| Styles | Saturn 2: 28; Decapitator: 5; Trash 2: over 60 algorithms | 44: valves (4), iron (3), tape (3), transistors (4), diodes (4), amplifiers (5), pedals (4), folds (7), numbers (4), broken (4), own (1) and more | fewer than Trash 2 |
| Really different | – | every pair differs in its partials at three levels and pitches (measured) | |
| Bands | Saturn 2: up to 6 | up to 6, borders are pulled in the picture; they add up within 0.1 dB (measured) | matched |
| Per band | Saturn 2: drive, mix, feedback with pitch, dynamics, tone, level | the same, and bias, middle, sides, left or right, listen | matched |
| Dynamics | Saturn 2: compress or gate | both ways (measured: 12 dB become less than 6 or more than 18) | matched |
| Drawn curve | Trash 2: drawn waveshaper per band | drawn per band; any of the other curves can be taken over by drawing on it (measured) | matched |
| Clean sound | Saturn 2: up to 32x | 1x to 16x and the mean over each step of the curve, the same delay at every setting (measured) | half of the highest setting |
| Load | – | 7.3 % of one core at most with six bands at 4x (measured) | |
| Presets | Saturn 2: a library with all sounds of the first version; no number on the pages read | 105 in 11 banks | probably **fewer** |
| Keeps the loudness | Decapitator: auto gain | within 2 dB for all styles from 0 to 24 dB of drive (measured) | matched |
| Bodies | Trash 2: convolution with over 100 recorded responses | 26 calculated ones with size and mix | **fewer, not recorded** |
| Filters | Trash 2: two filters with many shapes and movement; Decapitator: low cut with thump, high cut, tone | two with six shapes, before or after | **fewer shapes** |
| Movement | Saturn 2: 50 slots, drawn LFOs, envelopes; Trash 2: LFO and envelope per filter | a drawn rhythm of 16 steps for the heat, six slots, two LFOs, loudness | **fewer** |
| Linear phase | Saturn 2 | **no**: the borders turn the phase | missing |
| Delay, compressor per band as in Trash 2 | yes | dynamics only | missing |
| Window | Saturn 2: spectrum with band knobs | bands are pots of molten metal between steel walls, live spectrum above, curve with the part in use glowing | own |

Not compared by ear against the paid plugins: they are not on this PC.

Sources: fabfilter.com/help/saturn; soundonsound.com/news/fabfilter-saturn-2-released; pluginboutique.com/product/6423; soundtoys.com/product/decapitator; soundtoys.com Decapitator manual (PDF); kvraudio.com/news 20657 (Trash 2); sweetwater.com (Trash2-e). Read on 2026-12-24.
