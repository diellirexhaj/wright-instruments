# Hallwright against Valhalla VintageVerb, ValhallaRoom, ValhallaShimmer and FabFilter Pro-R 2

What the paid ones do was read on the pages below, not tried by hand. "Measured" is from `crates/space/src/hall/tests.rs`.

| Feature | Paid | Ours | |
|---|---|---|---|
| Algorithms | VintageVerb: 22 modes; Pro-R 2: over a dozen room models plus Vintage and Plate | 28: rooms (4), chambers (2), halls (4), plates (2), springs, church, cathedral, cave, canyon, tunnel, gate, reverse, bloom, shimmer, endless, random space, two old machines, 20 calculated spaces, own response | more |
| Really different | – | no two algorithms are close in loudness over time and decay per band together (measured) | |
| Early and late part, distance, early into late | ValhallaRoom: early, late, depth, early send | yes; early reflections come from the walls of the drawn room | matched |
| Decay | Pro-R 2: with the size of the space, and 25 to 400 % of it; VintageVerb: one knob | 0.1 to 60 s apart from the size, without end in Freeze | matched |
| Decay over the frequency | Pro-R 2: 6 bands with shapes, 25 to 400 % | 6 points, 25 to 400 %, drawn; within 15 % of the setting from 90 Hz to 6 kHz (measured) | bells and ends only, no notch or slope shapes |
| Equaliser of the echo | Pro-R 2: 6 bands, middle/side, left/right | 6 bands for both, middle or sides | no left/right |
| Equaliser before the space | high and low cut | 3 bands | better |
| Pre-delay | Pro-R 2: 0 to 500 ms, in beats | 0 to 1000 ms, in beats, with repeats; exact to the sample (measured) | better |
| Movement | VintageVerb: rate and depth | rate and depth, sine, drifting or chaotic by algorithm | matched |
| Eras | VintageVerb: 1970s, 1980s, now | six: today, nineties, eighties, seventies, sixties (tubes), toy | more |
| Thickness, ducking, gate with beats, freeze | Pro-R 2 | yes; ducking also from a second input; a frozen hall keeps its level within 2.5 dB over 16 s (measured) | matched |
| Pitch in the loop | Shimmer: ±12 semitones, 5 modes with reverse | two voices of ±24 semitones with every algorithm, climbing on or not | no backwards pitch |
| Own responses | Pro-R 2: turned into its own parameters | both: convolution with the file, bent by the decay curve, or an algorithm that decays like it | better |
| Window | Pro-R 2: decay and spectrum | the space to scale with source, listener and first reflections, decay curve over the live spectrum, first moments as lines | own |
| Latency | none | none (measured) | matched |
| Surround | Pro-R 2: up to 9.1.6 | **no**, stereo only | missing |
| Keeping the mix while browsing | Pro-R 2: Lock Mix | **no** | missing in wright-core |

Not compared by ear against the paid plugins: they are not on this PC.

Sources: fabfilter.com/products/pro-r-2-reverb-plug-in; soundonsound.com/node/4931227; sweetwater.com (FFProR2); publish.obsidian.md/arendleejessurun (notes on ValhallaVintageVerb and ValhallaRoom); loopmasters.com/articles/4273; valhalladsp.com/shimmer/ValhallaShimmerNotes.pdf. Read on 2026-12-24.
