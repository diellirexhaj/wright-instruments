# Phasewright against the paid ones

Compared with PhaseMistress (Soundtoys), Phaser BI-TRON and Chorus DIMENSION-D (Arturia, after the double phaser and the four-button chorus) and Instant Flanger Mk II (Eventide). What the paid ones do was read on the pages below, not tried by hand.

| Feature | Paid | Ours |
|---|---|---|
| Kinds of effect | each plugin has one | 32 machines: 16 phasers, 6 flangers, 10 choruses (with ensemble, cloud of six voices, vibrato, turning speaker, organ scanner, endless detune, double) |
| Two at a time | BI-TRON: two phasers, serial or parallel | Any two machines: one after the other, beside each other, left and right, middle and sides |
| Phaser stages | PhaseMistress: 2 to 24; BI-TRON: up to 12 | 2 to 24 in even numbers |
| Phaser circuits | PhaseMistress: 69 styles | 16: smooth, warm, dirty, wide, lamp with four different capacitors and a slow lamp, endless; holes in octaves, in overtones, crowded, vowels; one stage more, four light cells of different speed, stages bent by the sound, feedback around one half, layers, stairs that climb for ever |
| Ready styles | PhaseMistress: 69 | 72 for each unit (37 phasers, 15 flangers, 20 choruses), in a list and by arrows; they leave the sweeps alone |
| Feedback | both phasers | -100 to 100 %, with drive and treble loss inside the loop |
| Flanger circuits | each plugin has one | 6: clean, tape, bucket, endless, two delays that cross, stages of a phaser in the loop (metal) |
| Flanger through zero | Instant Flanger: only pseudo, by its own forum | Real: the dry sound is delayed too, one tape runs before and behind the other |
| Endless rise or fall | none of these four | Phaser and flanger, up or down |
| Chorus | DIMENSION-D: four buttons, 8 presets, 5 wave shapes | Bucket chain with treble loss that depends on its clock, two-sided with crossed voices, three voices, ensemble with slow and fast wave, cloud |
| Movement | PhaseMistress: wave, rhythm, envelope, random, steps, own shapes | 2 drawn sweeps with the library of 87 curves (waves, steps, rhythms), both at once, wander from round to round, plus 2 LFOs, 4 macros and 6 slots of the suite |
| In time | yes | 23 lengths from 1/128 to 32 bars, or 0.01 to 20 Hz |
| Follower | PhaseMistress, Instant Flanger | Moves the place of each unit and the speed; from the own sound or the side input |
| Start of the sweep | beat | Beat, notes, strokes in the sound, strokes in the side input |
| Leave the lows alone | Instant Flanger: low cut; BI-TRON: high-pass | Up to 1200 Hz stay untouched |
| Warmth in front | PhaseMistress: analogue colour | One drive for both units |
| Picture | needles and lamps | The response of both ears over the last seconds as rings of a record |
| Presets | BI-TRON 37, PhaseMistress: large library | 67 in seven banks |

Measured by the tests (`crates/rhythm/src/tests/phase.rs`, `phase/machine.rs`):
- The holes of a phaser with four stages lie at the calculated frequencies and take away more than 32 dB; those of the flanger more than 28 dB.
- The tape flanger goes through zero: turned round, noise drops to less than 3 % of its usual level where both tapes meet.
- No two of the 32 machines measure the same (colour at three places of the sweep with and without feedback, harmonics of a loud tone), and no two of the 72 styles.
- The holes of the new phasers stand where the names say: an octave apart (within an eighth of an octave), at 1, 2, 3, 4 and 5 times the first, six within an octave. The vowel phaser has its hills at the first two resonances of u, a and i.
- The inner loop has half as many peaks as the whole one, the metal flanger has uneven peaks, the layers sing without the dry sound, the bending phaser adds a second harmonic that grows with the level.
- Four light cells follow a slow sweep together and fall behind one after the other in a fast one. The endless chorus is a steady detune of depth times speed (within 0.5 Hz at 1 kHz). Horn and drum turn at different speeds. The double never repeats.
- The endless phaser moves in one direction only, up or down, and takes one round for each round of the sweep (within 2 %).
- The vibrato bends a tone of 1 kHz within 3 Hz of what its way and speed say.
- Sweeps are the same at 83 and 140 beats per minute with blocks of 32, 113, 512 and 2048 samples, and after a jump of the song.
- Hard edges in a sweep and switching machines while a tone plays do not click.
- Everything switched off, the plugin is a pure delay of the length told to the host (less than 20 samples).
- Load: 3.6 % of one core in the slowest sound.

Where the paid ones are ahead: the circuits here are written from the way such devices work, not measured on real ones, and nobody has compared the styles by ear. There is no feedback from one side to the other, and a style cannot be saved by the player on its own, only as a part of a sound.

Sources: soundtoys.com/product/PhaseMistress, pluginboutique.com/products/1808, mixonline.com, attackmagazine.com and the Eventide forum (Instant Flanger Mk II), arturia.com (Chorus DIMENSION-D, Phaser BI-TRON), pluginboutique.com/products/6757 and 6758.
