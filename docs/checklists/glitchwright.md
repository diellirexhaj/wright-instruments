# Glitchwright against the paid ones

Compared with Effectrix 2 (Sugar Bytes), Stutter Edit 2 (iZotope), Gross Beat (Image-Line) and half-speed plugins such as HalfTime (Cableguys). What the paid ones do was read on the pages below, not tried by hand. About HalfTime only its idea was used, no page was read.

| Feature | Paid | Ours |
|---|---|---|
| Grid | Effectrix 2: 32 steps, 14 effects, 12 patterns | 8 to 64 steps, 13 lanes, 12 scenes |
| Lanes in time | Effectrix 2: two loopers, stretching and grains; Gross Beat: 36 drawn time curves over 2 bars; Stutter Edit 2: stutter | Stutter (10 lengths to 1/128, with pitch and level per repeat), slices from up to 16 steps ago, reverse, tape stop, start and spin back, 10 speeds from a quarter to four times, 4 drawn curves with the library of 87 |
| Lanes in sound | Effectrix 2: filter, ring modulator, crusher, phaser, delay and more; Stutter Edit 2: 15 modules | Gate, pitch, crush, filter (28 circuits), swirl (32 phasers, flangers and choruses), echo, room. No ring modulator, no grain lane, no distortion of its own |
| Order of effects | Effectrix 2: can be changed | Free: eight links (all cuts of the tape, gate, pitch, crush, filter, swirl, echo, room) are dragged or moved by arrows. Echo and room next to each other work side by side or one into the other. One order for all scenes of a sound |
| Value per block | Effectrix 2: modulation per effect | Every block has its own value, pulled up and down in the grid |
| Curves per parameter | Stutter Edit 2: every slider has a curve | Only through the filter sweep, the scratch curves and the suite's 2 LFOs and 6 slots |
| Two time effects at once | Gross Beat: time and volume at the same time | One time lane at a time (the upper one wins), together with all sound lanes |
| Chance | Effectrix 2: makes random patterns in 3 strengths | Pattern maker with 7 styles and 5 sizes, for the scene or one lane; chance per lane that plays the same each time at the same place of the song; values that stray |
| Played by notes | Effectrix 2 and Stutter Edit 2: patterns and gestures by keys; Gross Beat: slots by keys | Scenes by keys: chosen, while held, or from their start; at once or at the next step, quarter, bar or round |
| Scenes by themselves | - | In a row, there and back, by chance, with a number of rounds |
| Buffer | Gross Beat: 2 bars | 20 seconds or more |
| Clicks | HalfTime and Gross Beat: smoothing | Cuts are faded over 0.5 to 20 ms |
| Presets | Effectrix 2: 300 to 400; Stutter Edit 2: hundreds | 53, each with 1 to 12 scenes; 8 of them use another order |

Measured by the tests (`crates/rhythm/src/tests/glitch.rs`):
- In every order the plugin is late by the same 16 samples, changes nothing without blocks, and cuts and gates lie on the same samples as in the usual order.
- A gate behind the room cuts its ringing, a stutter behind the room repeats it exactly.
- Another order comes in without a click, within about 12 ms, in which the effects fall silent.

The usual order sounds as it did before the order was free: 36 of the 45 older sounds are the same to the last bit, the others differ by -142 dB or less. Load: at most 3 % of real time on a six core PC from the middle of the range.

Still missing: the order cannot be automated and does not change from scene to scene, and the six lanes that cut the tape keep their order among themselves, because only one of them plays at a time.

Sources: musicradar.com (review of Effectrix2), pluginboutique.com/products/11389-Effectrix-2, guitarcenter.com (Effectrix 2), izotope.com/en/products/stutter-edit/features.html, izotope.com/en/learn/why-upgrade-to-stutter-edit-2, image-line.com (manual of Gross Beat).
