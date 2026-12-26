# Scratchwright against the paid plugins of its field

Compared from their public pages on 26 December 2026, without having them here: SKR8 (Thenatan), an
effect that scratches the sound of a track, Scratch Track (Stagecraft), a deck for time code
records, and Fruity Scratcher, a deck for one sample. Risers and loop packs with recorded scratches
are not compared.

| What | Paid | Scratchwright |
|---|---|---|
| Something to scratch without a sample of your own | none is named: they need a track, a time code record or a file | 29 calculated records: syllables, stabs, horns, a siren, drums, noise, tones |
| Sound of your own | yes, that is their whole idea | a WAV, mono, the first 3 seconds; the sound of a running track cannot be scratched |
| Finished scratches | SKR8: 22 | 27 and one that is drawn |
| A key for every scratch | SKR8 names no notes | yes: 28 keys, above them the record itself in tune |
| Scratches one after the other | SKR8: 8 tables in a routine | 8 steps |
| Drawing a scratch | SKR8: a curve on a grid of 2 to 16 | line of the record (33 points) and fader (32 steps); every finished scratch can be drawn further |
| In time with the song | SKR8: 24 lengths from 8/1 to 1/64 | 8 lengths from 1/32 to 2 bars and the best one for each scratch; the first stroke is stretched onto the grid |
| Fader curve | Scratch Track: yes, SKR8 lists no fader | sharpness, leaks, and the wheel is the fader if wanted |
| Starts, stops, backspin | SKR8: yes | motor off, motor on, backspin, needle drop, and four things that can happen after the key |
| A loose hand | not listed | tightness, slip, soft turns, speed |
| Record by mouse, wheel or bender | Fruity Scratcher: mouse | all three |
| Kinds of decks | SKR8: 5 | one, with tone, wear, wow, crackle, overload and thump of the needle |
| Sounds | SKR8: 50 | 70 |

## Measured

- All 70 sounds are between -18.1 and -13.2 dB in their loudest 0.4 seconds, peaks at -2.1 dB or
  lower. The test compares every pair and wants a difference; kits, plain records and routines are all in it.
- In time: at 83, 120 and 171 beats a minute and from three places in the song, the fader was still
  shut 2 ms before each beat and the scratch was there 4 ms after it.
- Pitch: the record itself within 2 cents, a hand that is twice as fast sounds an octave higher
  (within 12 cents).
- Memory: engine with the largest calculated record 279 KB; a second instance with the same record
  shares it. An own sound of 3 seconds with the engine 910 KB. The effect rack behind every plugin
  of the suite is not counted in this. While it plays, the engine never asks for memory.
- Eight keys with a deck each, effects included: 2.9 to 3.8 % of one core of the PC it was built on,
  in the heaviest sound, while other programs were working on it.
- Mouse: half a turn of the platter moves the record by about half a turn, both ways; line and
  fader of an own scratch were drawn. Tested without a window on the screen.
- The syllables were given to a speech recogniser. One after the other it wrote "Haaa, Fresh, Hey,
  Yeah, Oh, Wow, Heck, Go, Robot" for Ahh, Fresh, Hey, Yeah, Oh, Wow, Check, Go, Robot. When Fresh
  or Check was repeated alone, it did not understand the word.

## Where it falls short

- Nobody has listened to it. Everything above was measured or looked at.
- It cannot scratch what runs on a track; SKR8 is made for that.
- The syllables are calculated and not a singer. "Check" and "Fresh" are the weakest of them.
- An own sound longer than 3 seconds is cut, so that the memory stays small.
- The record is mono. Width comes from the effects behind it.
- No time code and no real decks as control, which Scratch Track is for.

## Sources

- https://www.pluginboutique.com/product/2-Effects/73-DJ-Tools/17827-SKR8
- https://www.pluginboutique.com/products/1241-Scratch-Track
- https://www.image-line.com/fl-studio-learning/fl-studio-beta-online-manual/html/plugins/Fruity%20Scratcher.htm
