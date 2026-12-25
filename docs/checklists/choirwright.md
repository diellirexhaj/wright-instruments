# Choirwright beside the best paid choirs

Compared with EastWest Hollywood Choirs (review in Sound on Sound), the recorded choir with the best known word builder, and with the voices that singing synthesizers of the older kind calculate. "Ours" is what the code does today.

| Feature | Hollywood Choirs | Choirwright |
|---|---|---|
| Sound source | recordings of two choirs, many gigabytes | calculated: vocal folds, throat and mouth for every singer, no recording inside |
| Voices | men's choir and women's choir | soprano, mezzo, alto, countertenor, tenor, baritone, bass, deep bass, boys; alone or as women, men, mixed choir, boys with men, children, quartet |
| Size | fixed, as recorded | 1 to 60 singers, each with own size of head, pitch, vibrato and time |
| Words | word builder with English, phonetic and own alphabet, time editor, over 100 phrases | text field with a simple phonetic writing, up to 32 syllables, every syllable can be put together from 38 sounds by hand; no translation from English spelling, no time editor |
| Syllables follow | keys, follows the host's position | keys or bar positions of a step, start over by key switch |
| Changing the vowel while it sounds | no | yes: round window for tongue and jaw, lips, any controller |
| Vowels | 7 sustained, 5 short, 2 legato | 14 and everything between them, humming |
| Legato | recorded for ah and oh | in all vowels and syllables, with slides |
| Dynamics | three layers by the wheel | without steps, by itself, wheel, pedal, breath, pressure, velocity |
| Manner | sustained, staccato | long, short, accent, swell, scoop, fall, whispered |
| Throat singing | no | yes, with the partial that whistles chosen or played with other keys |
| Microphones | 13 in five groups | distance, width and room; no choice of microphones |
| Vibrato | recorded, some variations | depth, speed, start, human wander |
| Divisi | by hand | by itself, each voice in its range |
| Effects | reverb, amp, delay and more | EQ, compressor, drive, phaser, chorus, tremolo, delay, reverb |
| Tuning | equal | temperaments, Scala files, MPE |
| Size on disk | gigabytes | a few megabytes |


Processor load of the slowest sound (Gloria, loud): 7.4 % of one core of a Ryzen 5 5500. Version 0.1.0 needed 12.9 %.

## Where it falls short

- It is calculated and sounds like it when a soloist is close and alone; recorded singers are more believable there. Its place is choirs, pads and words that change while they are played.
- The words are typed by sound ("glo-ri-a"), not in English spelling; there is no dictionary, no phrase library and no time editor that moves single consonants.
- Consonants are formed from noise and formants by rule. They can be understood in slow Latin; fast English would not be.
- No choice of microphones, only distance, width and room.
- No recorded singer was compared by ear or by file; formants follow published tables.
- No AU, AAX or NKS.

## Sources

- https://www.soundonsound.com/reviews/eastwest-hollywood-choirs
- Formants of sung vowels: tables of IRCAM (Csound manual, appendix "Formant values"); singer's formant and formant tuning: Sundberg, "The Science of the Singing Voice"
