# Widewright against Ozone Imager, StageOne and MicroShift

Sources: https://s3.amazonaws.com/izotopedownloads/docs/ozone9/en/imager/index.html, https://www.musicradar.com/reviews/leapwing-audio-stageone-2-review and https://www.soundonsound.com/reviews/soundtoys-microshift, read on 2026-12-24. "Measured" is from `crates/polish/src/tests/wide.rs`.

| Feature | Paid plugins | Ours | |
|---|---|---|---|
| Width for each band | Ozone 4 bands, StageOne 3 | 4 bands and one for everything, 0 to 200 % | matched |
| Edges of the bands | Ozone: can be learned from the music | dragged; they go over into each other softly (-1.5 dB an octave inside, -27 dB an octave outside, measured) | **no learning, softer bands** |
| Bass to mono | StageOne in its width | own frequency; the sides at 40 Hz are 23 dB down with 120 Hz (measured) | matched |
| Stereo out of mono | Ozone two ways, MicroShift three | four: scattered pulses, delay, two detuned copies, smear, each limited to a range | better |
| Nothing is lost in mono | Ozone by one of its ways | in all four and with the room: the mono sum stays the same to -90 dB (measured) | better |
| Says how wide it gets | no | yes: the correlation follows theory (measured) | better |
| Depth | StageOne | a small room, only in the sides | matched in kind |
| Centre of gravity, phase recovery | StageOne | turning the picture, delay of one side, flip, swap; finds by itself how much later one microphone hears the sound and lines both up (measured) | matched in kind; **one delay, not one per frequency** |
| Middle and sides EQ | no | low shelf, bell and high shelf for each | better |
| Pan | no | balance, move both, around the head by a model of a ball; times between the ears are within 0.03 ms of theory (measured) | better |
| Guard for mono | no | yes: pulls the width in when left and right cancel | better |
| Vectorscope | polar sample, polar level, Lissajous | polar level and polar samples in one picture | **no Lissajous picture** |
| Correlation | yes | yes, and for each band | matched |
| Width over the spectrum | yes | share of the sides for each band | one step behind |
| Delay | not named | 10.7 ms, or none in "Live" | matched |
| Undo, A/B, MIDI learn, LFOs | A/B, undo | yes | better |
| Ready settings | not counted | 35 | |

Not compared by ear against the paid plugins: none of them is on this PC. The model of the head has no outer ear, so that it does not tell front from back.
