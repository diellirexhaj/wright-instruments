# Pumpwright against the paid ones

Compared with ShaperBox 3 with VolumeShaper (Cableguys), LFOTool (Xfer Records) and Kickstart 2 (Nicky Romero, Cableguys). What the paid ones do was read on the pages below, not tried by hand. "Yes" in our column means built; what is measured stands under the table.

| Feature | Paid | Ours |
|---|---|---|
| Curves drawn with points and bends | ShaperBox, LFOTool | Yes: up to 64 points, five kinds of line between them, pencil for steps, grid 4 to 32 or free |
| Tools for curves | ShaperBox, LFOTool | Turn left and right, mirror, flip, double, halve, chance, copy and paste |
| Ready curves | Kickstart 2: 16; ShaperBox and LFOTool: dozens | 87 in six banks, each shown as a small picture |
| Bands with own curves | ShaperBox: 3; Kickstart 2: a split for the bass | 1 to 6, each with own curve, length, amount, shift, level, solo and mute |
| Other things that curves move | ShaperBox: own shapers for pan, filter, width, time, drive, crush and more; LFOTool: up to 4 graphs at once on volume, cutoff, resonance, pan and pitch | Pan, filter (7 kinds) and width besides volume, all at once. No time, crush, reverb, drive or pitch: those are Glitchwright and other plugins of the suite |
| Several curves to switch between | LFOTool: 12 graphs by MIDI or automation | 8 sets (A to H) of nine curves, by hand, with notes, or on every round |
| Start with | ShaperBox: beat, MIDI, strokes in the sound; Kickstart 2: beat or audio | Beat, notes, strokes in the own sound, strokes in the side input, with threshold, low and high cut and a pause |
| Ways to find strokes | ShaperBox: three (Drums, General, Complex) | One |
| Lengths | LFOTool: beat or Hz | 1/128 to 32 bars, straight, dotted, triplets, or free from 10 ms to 20 s |
| Swing | LFOTool | Yes, for eighths, sixteenths or 32nds |
| Edges without clicks | ShaperBox: Smooth, with look-ahead | Smoothing 0.5 to 120 ms, asked for early so that edges stay on the beat and nothing is delayed. A start by a stroke cannot be known early: that edge comes late by half of the smoothing |
| Follows the level | ShaperBox: envelope follower | Yes, own sound or side input, both directions |
| Compressor | ShaperBox: up to 3 bands, up to 100:1 | One band, 1:1 to 100:1, own sound or side input |
| Wave before and after | ShaperBox: oscilloscope; Kickstart 2: view of the kick | Before, after and the side input behind the curve |
| Sends MIDI controllers | LFOTool | No: the shell of the suite sends notes only |
| Presets | ShaperBox: over 600; LFOTool: dozens | 52 in seven banks |

Measured by the tests (`crates/rhythm/src/tests/pump.rs`):
- Edges of a gate lie less than one sample from the beat, at 63, 120 and 174.3 beats per minute with blocks of 32, 113, 512 and 2048 samples.
- After a jump of the song the curve is right again after 400 samples, and no step of the wave is larger than the smoothing allows. The same holds at the ends of loops.
- The gain is the drawn curve. Two to six bands add up to the sound that went in, within 0.6 dB.
- Latency 0. Load 3.4 % of real time in the heaviest preset (Six dancers).

Sources: soundonsound.com/reviews/cableguys-shaperbox-3, cableguys.com/shaperbox, kvraudio.com/news (ShaperBox 3), musicradar.com/news/cableguys-shaperbox3-plugin, xferrecords.com/products/lfo-tool, rekkerd.org (Kickstart 2), musicradar.com/reviews/nicky-romerocableguys-kickstart-2.
