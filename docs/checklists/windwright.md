# Windwright beside the best paid winds

Compared with SWAM Solo Woodwinds v3 (flutes, clarinets, double reeds, saxophones: four products), the modelled winds that players name first. "Ours" is what the code does today.

| Feature | Paid plugin | Windwright |
|---|---|---|
| Sound source | behaviour model with sample morphing | calculated tubes: a jet over an edge, a reed on a cylinder, a reed on a cone; no recording inside |
| Instruments | piccolo, flute, alto and bass flute; clarinets; oboe, English horn, bassoon, contrabassoon; soprano to baritone saxophone; a separate product per family | 23 in one window: these families, and also recorder, tin whistle, pan flute, shakuhachi, bansuri, ocarina, bagpipe with drones, duduk |
| Loudness from | breath, pedal, wheel, pressure, any CC | by itself, velocity, wheel, pedal, breath, pressure, MPE pressure |
| Plays by itself on a plain keyboard | no: needs a continuous controller | yes: phrases swell, vibrato and breath noise follow what is played |
| Transitions | staccato, legato, portamento; glissando or expressive legato | tongued, slurred, slides whose length follows touch, starts below or above |
| Tonguing | attack follows velocity | nine: by touch, soft, firm, short, breath alone, slap, flutter, repeated (free or in tempo), only air |
| Growl | yes | yes, with the interval that the voice sings |
| Flutter tongue | yes | yes |
| Overblow | yes | yes |
| Breath noise, key noise | yes | both, and breathing in between phrases |
| Endings | portamento by hand | falls, long falls, rises, drops, with a time |
| Trill | played | played, or one knob in five steps |
| Vibrato | depth, rate | depth, rate, start, human wander, by lips or by breath |
| Tube | formant, harmonic structure, sub-harmonics, alternative fingering | size, bore, reed and lips, character, brightness; no alternative fingering |
| Slide model (12 semitones) | yes | bend range up to 24 half tones, slides of any length |
| Polyphony | one note | one line, lines and chords, chords |
| Sections | no | 1 to 6 players with their own time and pitch |
| Room | modelled room with types and materials | room with size and distance, and the reverb of the effects page |
| Effects | EQ, room | EQ, compressor, drive, phaser, chorus, tremolo, delay, reverb |
| Tuning | microtuning, maqam presets | temperaments, Scala files, MPE |
| Mapping | any CC with curves, controller presets | MIDI learn, two LFOs, four macros, six slots; no curve per CC |
| Formats | VST, VST3, AU, AAX, NKS, app, iPad | VST3, CLAP, app |


Processor load of the slowest sound (Clarinet choir): 4.3 % of one core of a Ryzen 5 5500. Version 0.1.0 needed 11.7 %.

## Where it falls short

- No recorded instrument was compared by ear or by file. The spectra follow published formants (oboe, English horn, clarinet, bassoon) and known traits (odd partials of the clarinet, strong second partial of the flute); the rest are values from experience. SWAM is tuned against real instruments over many years.
- Saxophones, oboes and bassoons do not use a tube that feeds back into the reed. Their pulses are formed first and the tube only colours them, so overblowing them raises the pitch by rule and not by physics, and multiphonics do not arise by themselves.
- No alternative fingerings, no sub-harmonics, no half-holes or quarter-tone keys other than by bend, MPE or a Scala file.
- No standing wave display of the tube, no curve per controller, no velocity ranges for key switches, no room shared between plugins.
- No NKS, AU, AAX, iPad or high-resolution CC.

## Sources

- https://www.ilio.com/swam-flutes
- https://audiomodeling.com/swam-engine/solo-woodwinds/swam-double-reeds
- Formants: https://hyperphysics.gsu.edu/hbase/Music/orchins.html
- Reed on a cylinder: Guillemain, Kergomard, Voinier, "Real-time synthesis of clarinet-like instruments using digital impedance models", JASA 2005
- Pulses with a constant closed time: Voigt 1975; Fricke 1975 (the idea behind the double reeds)
