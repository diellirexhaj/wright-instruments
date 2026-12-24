# Filterwright against the paid ones

Compared with Volcano 3 (FabFilter) and FilterShaper XL (Cableguys). What the paid ones do was read on the pages below, not tried by hand.

| Feature | Paid | Ours |
|---|---|---|
| Number of filters | Volcano 3: 4; FilterShaper XL: 2 | 2 |
| Kinds | Volcano 3: 11 styles, each with low-pass, high-pass, band-pass, bell, shelves, notch and all-pass in several slopes; FilterShaper XL: 20 | 28: ladder (4), diode (2), Sallen-Key (2), clean from 6 to 24 dB (5), bands (2), notch, notch row, bell, shelves, combs (3), vowels (2), phaser, low-pass gate, sample rate. Slopes steeper than 24 dB per octave are missing |
| Without delayed feedback | FilterShaper XL | Yes, all circuits are solved for the same sample; the phaser's feedback is one sample late at four times the rate |
| Oversampling | Volcano 3: HQ mode | Always four times at 44.1 and 48 kHz, twice at 96 kHz |
| Ways through | Volcano 3: serial, parallel, per channel, middle and sides | One after the other, beside each other, left and right, middle and sides, A without B, split into low and high; feedback around everything |
| For each filter | Volcano 3: drive, level, place | Drive, level, place, and a distance between left and right |
| Curves | Volcano 3: 16-step sequencers and envelopes, as many as wanted; FilterShaper XL: up to 60 | 2 drawn curves with the library of 87, 1 sequencer with up to 32 steps, 1 follower, 1 random, 1 envelope, plus 2 LFOs, 4 macros and 6 slots of the suite |
| What moves what | Volcano 3: slots that are pulled with the mouse | 12 cables that are pulled from socket to socket, amount on the cable |
| Start of curves | beat, MIDI, sound | Beat, notes, strokes in the own sound or the side input |
| Key tracking | Volcano 3: MIDI | Yes, full amount follows the keys exactly |
| XY pad | Volcano 3 | Yes, both directions are sources for cables |
| Spectrum behind the curves | Volcano 3 | Yes, before and after, with points that can be dragged and curves that move with the sound |
| Side input | both | For the follower and the strokes |
| Presets | Volcano 3: large library | 50 in seven banks |

Measured by the tests (`crates/rhythm/src/tests/filter.rs`, `filter/cell.rs`, `over.rs`):
- Slopes are within 1.6 dB of 6, 12 and 24 dB per octave. Peaks lie within 45 cents of the frequency on the knob, from 110 Hz to 5 kHz.
- Notches lie at the promised frequencies and go down by 45 dB and more. The drawn curves differ from the running filters by less than 0.5 dB.
- A cable from the keys at full amount plays the filter in tune (keys 48, 60, 67 and 79).
- Curves and steps are on the beat within 48 samples (1 ms) at 71, 128 and 174 beats per minute with blocks of 48, 441 and 1024 samples; the rounding of edges is included in that.
- Driven tones fold back at less than -60 dB. Switching circuits while a tone plays does not click.
- The latency told to the host is the measured one: 4 samples at 44.1 and 48 kHz.

Sources: fabfilter.com/products/volcano-3-powerful-filter-plug-in, mixonline.com (review of Volcano 3), pluginboutique.com, cableguys.com/filtershaper-xl, musicradar.com (FilterShaper XL).
