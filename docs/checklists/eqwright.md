# Eqwright against the best paid equaliser

Rival: FabFilter Pro-Q 4. Sources: https://www.fabfilter.com/products/pro-q-4-equalizer-plug-in,
https://www.fabfilter.com/help/pro-q/using/dynamic-eq, https://www.fabfilter.com/help/pro-q/using/processingmode

| Feature | Pro-Q 4 | Eqwright |
|---|---|---|
| Bands | 24 | 24 |
| Shapes | bell, notch, shelves, cuts, band pass, tilt shelf, flat tilt, all pass | the same ten |
| Slopes | 0 to 96 dB/oct, continuous, and brickwall | 6 to 96 dB/oct in steps of 6, and a wall (very steep, not infinitely) |
| Stereo, left, right, middle, sides for each band | yes | yes |
| Phase | zero latency, natural, linear in 5 steps | no delay, analogue, linear in 5 steps |
| Curve near the top of the band | matched to the analogue one | matched; measured, see the tests |
| Dynamic bands | ±30 dB, automatic or fixed threshold, attack and release | the same, and the ratio can be set too |
| Dynamic bands with linear phase | up to the setting "High" | always; the moving part has the phase of a bell while it moves |
| Spectral dynamics | yes, linear phase | yes ("Each partial"), linear phase, 2048 samples late |
| Side input for each band | yes, with a free filter for it | yes; the band listens to its own part, no free filter |
| Character | clean, subtle, warm | clean, gentle, warm |
| Match | from side input, instance, file | from second input, WAV file, or 14 styles |
| Draw a curve | EQ Sketch | yes ("Draw") |
| Take hold of the spectrum | yes | yes ("Grab") |
| Listen to one band | yes | yes |
| Collisions with another track | instance list, side input | second input only |
| Piano keys, stay on notes | yes | yes |
| Analyser | before, after, side; range, speed, resolution, tilt, freeze | before, after, second; speed, tilt, freeze; one resolution |
| Ranges of the curve | 3, 6, 12, 30 dB | the same |
| Automatic loudness, scale of all gains, phase turned over, balance | yes | yes |
| Q follows gain | yes | yes |
| Several bands at once | yes | mark with Ctrl and drag; no lasso |
| Edit other instances from one window | yes | no |
| Surround up to 9.1.6 | yes | no, stereo |
| Full screen | yes | no, the window can be made larger |
| Presets | about 100 | 121 |
| Modulation (2 LFOs, macros, matrix), MIDI learn | no | yes, from the common part |

## Where it falls short

- One window for all instances on all tracks is missing. That needs a connection between plugins.
- Stereo only.
- Slopes go in steps of 6 dB, and the wall is a filter of the 16th order.
- Hosts learn a changed delay only when the sound is started again. The window says so.
