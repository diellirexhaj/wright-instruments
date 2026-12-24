# Clearwright against soothe3 (and soothe2)

Sources: the manual at https://oeksound.com/manuals/soothe3 and https://oeksound.com/manuals/soothe2/, read on 2026-12-24. "Measured" is from `crates/polish/src/tests.rs`.

| Feature | Paid plugin | Ours | |
|---|---|---|---|
| Finds what sticks out and turns down only that | yes | yes; a planted tone goes down by 17 to 24 dB, noise a sixth of an octave wide elsewhere changes by less than 0.8 dB (measured) | matched |
| Soft mode, independent of level | yes | yes; within 0.3 dB for 20 dB less input (measured) | matched |
| Hard mode, depends on level | yes | yes | matched |
| Depth | yes | yes | matched |
| Sharpness and selectivity | one knob "Detail" (3), two knobs (2) | two knobs | matched |
| Attack, release, slower for low notes | without units | in milliseconds | matched |
| Tilt for detail, attack, release | yes | yes | matched |
| Limit for the deepest cut | yes, up to about 40 dB | 1 to 40 dB | matched |
| Curve of eagerness | 8 points, 8 shapes | 8 points, 8 shapes (cuts, shelves, bell, only here, not here, tilt) | matched |
| Points for one channel only | yes | yes | matched |
| Hear one point alone | yes | yes, what is removed around it | matched |
| Left/right, middle/side, link, focus | yes | yes | matched |
| Side input steers | yes, with a level meter and listening | yes, with a lamp and listening | no level meter for the side input |
| Listen to the removed part | yes | yes; removed part plus result is the input to -90 dB (measured) | matched |
| Mix, trim, bypass | yes | yes | matched |
| Quality | normal, high, ultra | normal, high, ultra | matched |
| Minimum phase with look-ahead | 2304 samples at 48 kHz | 1024 samples | better |
| Linear phase | 3456 samples | 2048 samples | better |
| No delay | 0 samples at 48 kHz, 96 at 96 kHz | 0 samples at every rate | better |
| Switching between these while the host runs | yes | **no**: the host is told the delay only when it switches the plugin on, so a change waits until then | missing in wright-core |
| Surround up to 9.1.6 | yes | **no**, stereo only | missing |
| Always the best quality when rendering | yes | **no** | missing |
| Undo, A/B, search, favourites, own sounds, MIDI learn | yes, no movement | yes, and LFOs, macros and connections to every control | better |
| Keys, screen reader, high contrast | yes | **no** | missing in wright-core |
| Ready settings | not counted in the manual | 32 | |

Not compared by ear against the paid plugin: it is not on this PC.
