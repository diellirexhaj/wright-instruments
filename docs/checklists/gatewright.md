# Gatewright against the paid ones

Compared with Pro-G (FabFilter), Oxford Drum Gate 2 (Sonnox), Tremolator (Soundtoys) and X-Noise (Waves). What the paid ones do was read on the pages below, not tried by hand.

| Feature | Paid | Ours |
|---|---|---|
| Kinds of gate | Pro-G: 5 or 6 styles, one of them upwards, and ducking | Gate or expander by ratio and knee, ducker, upwards. One behaviour each instead of several tuned styles |
| Hysteresis | Pro-G: built in, not adjustable | 0 to 24 dB, shown in the picture |
| Look ahead | Pro-G: up to 10 ms, can be switched off for no latency | Up to 10 ms, then the plugin is 10 ms late. Or "Delay: None" for playing live: no delay at all and no look ahead. It can be switched while it runs, the host is told, and no sound changes it |
| Range, hold, knee | Pro-G: yes | Yes, up to 90 dB, 2 s and 24 dB |
| Key filter and side input | Pro-G: high-pass and low-pass, side input | The same |
| Opened by notes | Pro-G: MIDI trigger | Notes, level, or both |
| Middle and sides | Pro-G | Both, only the middle, or only the sides |
| Oversampling | Pro-G | No |
| Tells drums apart | Drum Gate 2: kick, snare, toms and hi-hats by trained recognition | A map of all strokes by brightness and loudness; whatever lies in a frame opens the gate. No name for toms, strokes that fall together count as one. Made for tracks with drums only: under chords a hi-hat is not recognised |
| Ring of the drum | Drum Gate 2: decay that follows each drum's resonance, leveller, MIDI out | No |
| Steps | trance gates: usually 16 steps | 2 to 32 steps with level and length each, swing, left and right, 10 ready rhythms |
| Chord | - | Five strings that ring with the steps, 8 chords or held keys, transposed per step |
| Tremolo | Tremolator: drawn shapes, rhythm editor, swing, accents, level moves speed and depth, analogue drive | Drawn shape with a library, in time or free, level moves speed and depth, right side later, side to side, lows against highs. Rhythms come from the steps; no drive of its own |
| Noise reduction | X-Noise: learned profile, threshold, reduction, attack, release, high shelf, listening to the difference | Learned profile, or found without learning; reduction, sensitivity, smoothness, listening to what is taken away. No shelf for the profile |
| Hum | X-Hum is another plugin | Up to 16 harmonics of 50 or 60 Hz |
| Presets | - | 56 in seven banks |

Measured: at most 2.8 % of real time on a six core PC from the middle of the range, 10 ms late, or not at all.

What works less well without delay: a stroke loses as much of its beginning as the attack takes; "Drums" has to hear 6 ms before it knows which drum it was, so the wanted ones open that much later, and while one of them still rings the first 6 ms of any other drum come through; the noise reduction notices the beginning of a sound about 10 ms late. Gate, steps, tremolo, chord and hum are the same as with delay.

Sources: fabfilter.com/help/pro-g, thomann.co.uk/fabfilter_pro_g.htm, musicradar.com (review of Pro-G), sonnox.com/drumgate, soundonsound.com (reviews of Drum Gate and Drum Gate 2), pluginboutique.com (Tremolator, Oxford Drum Gate 2, X-Noise), josephnilo.com (X-Noise explained), manuals.plus (manual of X-Noise).
