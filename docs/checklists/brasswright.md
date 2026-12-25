# Brasswright beside the best paid brass

Compared with SWAM Solo Brass (manual v3.5 and the product pages of the trumpets and trombones), the modelled brass that players name first, and with Session Horns Pro, a recorded section library for pop and funk. "Ours" is what the code does today.

| Feature | SWAM Solo Brass | Session Horns Pro | Brasswright |
|---|---|---|---|
| Sound source | physical model | 30 GB of recordings | calculated: lips, a tube in which a loud wave grows steep, bell |
| Instruments | trumpets in Bb, C and piccolo, two flugelhorns, five trombones, horns, tubas (four products) | 10, with three saxophones | 12: trumpet, piccolo trumpet, cornet, flugelhorn, trombone, bass trombone, cimbasso, French horn, Wagner tuba, euphonium, tuba, alphorn |
| Sections | a separate product | up to six players in four voices | 1 to 8 of one kind, quintet, big band brass, orchestra brass, each spread over the keyboard |
| Loudness from | breath, pedal, wheel, pressure, any CC | velocity, wheel | by itself, velocity, wheel, pedal, breath, pressure, MPE |
| Plays by itself on a plain keyboard | no: needs a continuous controller | yes | yes: phrases swell, vibrato follows |
| Tonguing | staccato, legato, tongue strength, attack noise | 34 articulations | nine: by touch, long, accent, short, stab, swell (loud, soft, growing), breath, flutter, double tongue |
| Slurs | valves or slide, half valve, overtones | recorded legato | valves, slide, over the partials, as the instrument; no half valve |
| Growl, flutter | yes | some | yes, with the interval that the voice sings |
| Shake | vibrato up to a shake | recorded | own knob with speed |
| Starts and endings | by hand | recorded falls and doits | scoop, rip, plop, bent up; falls, long falls, doit, drops, kiss off, with size and time |
| Mutes | build your own mute, hand and wah | muted trumpet | straight, cup, harmon with and without stem, plunger, bucket, hand in the bell; wah by wheel, pedal or beat; no own mutes |
| Riffs | no | over 200 phrases | a riff machine of 16 steps with swing that follows the chord held |
| Room | modelled room | reverb | room with size and distance, seats, and the reverb of the effects page |
| Effects | EQ, room | EQ, compressor, delay, reverb | EQ, compressor, drive, phaser, chorus, tremolo, delay, reverb |
| Tuning | microtuning | no | temperaments, Scala files, MPE |
| Mapping | any CC with curves | fixed | MIDI learn, two LFOs, four macros, six slots; no curve per CC |
| Formats | VST, VST3, AU, AAX, NKS, app, iPad | Kontakt | VST3, CLAP, app |


Processor load of the slowest sound (Brass of the giants): 4.1 % of one core of a Ryzen 5 5500. Version 0.1.0 needed 10.5 %.

## Where it falls short

- No recorded instrument was compared by ear or by file. Loudness and brightness are checked against published measurements of a trombone; formants and mutes are values from books and experience.
- The lips do not feed on the tube: pitch is set, not found by the lips. Notes that crack, half valves, false tones and overtone jumps under pressure do not arise by themselves.
- 16 steps of a riff machine are not 200 recorded phrases, and there is no guitar-strum or smart-voice-split as in the section library; chords are divided by range.
- No mutes built by the player, no saxophones inside the section (they are in Windwright).
- No curve per controller, no velocity ranges for key switches, no room shared between plugins.
- No NKS, AU, AAX, iPad or high-resolution CC.

## Sources

- https://www.ilio.com/swam-trumpets, https://www.ilio.com/swam-trombones
- https://www.native-instruments.com/products/session-horns-pro
- Loudness and spectrum of a trombone, steep waves: https://phys.unsw.edu.au/jw/brassacoustics.html
