# Duckwright against Trackspacer

Source: https://www.wavesfactory.com/audio-plugins/trackspacer/ (features and list of changes), read on 2026-12-24. "Measured" is from `crates/polish/src/tests.rs`.

| Feature | Paid plugin | Ours | |
|---|---|---|---|
| The second input pushes the first one away, band by band | 32 bands | 16, 32, 64, 128 or as fine as the spectrum | better |
| Amount | yes | yes; the cut is the amount times what is above the start, to 0.6 dB in all bands that were measured (182 Hz to 4.2 kHz) | matched |
| Attack, release | yes, in ms | yes, and hold, and slower for low notes | better |
| From, to | yes | yes, dragged in the picture | matched |
| Weight for each part of the spectrum | no | 32 bars to draw | better |
| Look-ahead | not named | 0 to 10 ms, no extra delay; 10 ms move the gap forward by 10.3 ms (measured) | better |
| Left, right, middle, side and everything between | yes | left and right or middle and side, link, focus | matched |
| Limit for the cut, start level | not named | 1 to 48 dB, -60 to 0 dB | better |
| Only where both clash | no | yes | better |
| Lifts instead of cuts | no | "Lifts along" and "Fills the gaps" | better |
| All bands together, as a normal side chain | no | yes, blended | better |
| Freeze | in older versions | yes, can be automated | matched |
| Works on itself without a side input | yes | yes, as a switch, off at first | matched |
| Says when nothing is connected | a sign | a large notice, and another one if the input is silent | matched |
| Listen to the removed part, to the side input | not named | yes; removed part plus result is the input to -90 dB (measured) | better |
| No delay | not named | "Live": 0 samples; the gap is half there after 7 ms (measured) | better |
| Picture of what is taken away | yes, values under the mouse | yes, before and after for every band, values under the mouse | matched |
| Switching between linear, natural and live while the host runs | - | **no**, it waits until the host switches the plugin on again | missing in wright-core |
| Resizing, undo, A/B, favourites | yes | yes, and LFOs, macros, MIDI learn | better |
| Ready settings | not counted | 32 | |

Known limits: below about 250 Hz one step of the spectrum is 23 Hz, so that a cut at 182 Hz still takes up to 0.5 dB from its neighbours. A cut of the lows is 0.3 to 0.5 dB weaker than the amount says.

Not compared by ear against the paid plugin: it is not on this PC.
