# Compwright against the best paid compressors

Rivals: FabFilter Pro-C 2 and Pro-C 3 (https://www.fabfilter.com/products/pro-c-3-compressor-plug-in), and the classic
hardware kinds that others model one by one: field effect, optical, bus with voltage controlled amplifiers, variable mu.

| Feature | Pro-C 3 | Compwright |
|---|---|---|
| Styles | 14 | 12: clean, punch, voice, master, bus, fast (field effect), light (optical), tube (variable mu), soft, pump, lift (upward), both ways |
| Threshold, ratio, knee, range, hold | knee to 72 dB, hold to 500 ms | the same ranges |
| Attack, release | yes, automatic release | 0.02 to 300 ms, 5 ms to 5 s, automatic release |
| Look ahead | 0 to 20 ms, continuous | none, 0.5, 1, 2, 5, 10, 20 ms |
| Automatic threshold | yes | yes |
| Automatic gain | yes | yes, fixed by the settings, so that it never moves by itself |
| Side filter | 6 bands with middle and sides, over a spectrum | 6 filters with middle and sides, over a spectrum |
| Triggers | sound, side input, notes, host beat | the same four |
| Hear the side | yes | yes |
| Stereo link, middle or sides only | yes | yes, also middle and sides apart |
| Colour | tube, diode, bright, before or after | tube, diode, bright, iron, before or after |
| Inner rate | to 32x | to 32x, the delay is a whole number of samples and reported |
| Mix | 0 to 200 % | the same |
| Display | running level, reduction, knee, loudness meters | running paper, needle for reduction, in and out, curve that can be dragged |
| Surround, Atmos | yes | no, stereo |
| Presets | many | 113 |
| Modulation, MIDI learn | MIDI learn | both, from the common part |

## Where it falls short

- The hardware styles follow the behaviour of their kind (feedback, programme dependent release, a ratio that grows),
  and are not measured copies of single units.
- Look ahead has steps, because every length is an exact delay that the host is told.
- Hosts learn a changed delay only when the sound is started again. The window says so.
- Stereo only.
