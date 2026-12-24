# Echowright against Soundtoys EchoBoy, FabFilter Timeless 3 and Waves H-Delay

What the paid ones do was read on the pages below, not tried by hand. "Measured" is from `crates/space/src/echo/tests.rs`.

| Feature | Paid | Ours | |
|---|---|---|---|
| Machines | EchoBoy: 30 echo styles; H-Delay: 4 analogue modes and LoFi | 36: tape (8), drum (2), oil can (2), bucket brigade (4), clean and digital (8), telephone, radio, megaphone and so on (7), fog and water (3), backwards (2) | more |
| Really different | – | after four rounds no two machines are closer than 2 dB over nine bands, partials and wow (measured) | |
| Ways | EchoBoy: Single, Dual, Ping-Pong, Rhythm; Timeless 3: two lines with cross-feedback, ping-pong, taps | single, dual, ping-pong, pattern; cross-feedback in all of them | matched |
| Pattern | EchoBoy: up to 16 taps with shape; Timeless 3: up to 16 taps, each with volume, pan and more | up to 16 heads, each with place, level, side and tone, drawn on the band; five rhythms to start from | no modulation of single heads |
| Time | Timeless 3: 5 ms to 5 s; H-Delay: up to 3.5 s | 1 ms to 5 s, in beats from 4 bars to 1/32 with triplets and dots; exact to the sample (measured) | matched |
| New time while it plays | Timeless 3: tape or stretch | glides like tape or fades over without bending the pitch (measured) | matched |
| Groove | EchoBoy: groove, feel, accent | swing, rush or drag of ±60 ms, accent; drawn as four beats | matched |
| Saturation in the loop | EchoBoy, Timeless 3 | yes, in the character of each machine | matched |
| Filters in the loop | Timeless 3: up to 6 filters of many kinds; H-Delay: low and high cut | low and high cut with resonance, every round or once | **fewer than Timeless 3** |
| Wow, flutter, movement | EchoBoy: wobble; H-Delay: modulation in beats | wow and flutter in cents (measured within 20 %), movement with 3 shapes, in beats, with left and right apart | better |
| Diffusion, pitch, backwards, dynamics in the loop | Timeless 3: drive, lo-fi, diffuse, dynamics, pitch | diffusion with size, pitch ±24 semitones with left and right apart, every echo or every other one backwards, dynamics both ways | matched, backwards is more |
| Self-oscillation | H-Delay: endless feedback | up to 125 %; all 36 machines keep going and stay below a peak of 1.5 (measured) | matched |
| Below 100 % every echo dies | – | yes, for all 36 (measured at 90 %) | |
| Freeze | Timeless 3 | yes; the loop keeps its level within 0.3 dB over 20 s (measured) | matched |
| Ducking | Timeless 3: with its envelope follower | own control up to 30 dB, also from a second input | matched |
| Modulation | Timeless 3: 50 slots, drawn LFOs | six slots of wright-core, two LFOs, four macros | **far fewer slots**, no drawn LFO |
| Style editor | EchoBoy | wear, drive, hiss, wow and filters for each machine | not every inner value |
| Tap tempo | H-Delay | **no** | missing |
| Middle/side | Timeless 3 | width of the echo only | missing |
| Window | Timeless 3: filter display | what carries the echo, moving: reels, steel wheel, disc in oil, buckets, memory, radio, fog; below it the band with heads to drag | own |
| Latency | none | none (measured) | matched |

Not compared by ear against the paid plugins: they are not on this PC.

Sources: soundtoys.com/echoboy; kvraudio.com/product/2732; pluginboutique.com (EchoBoy, H-Delay); fabfilter.com/products/timeless-3-delay-plug-in; soundonsound.com/news/fabfilter-timeless-3; tapeop.com review 146; musicradar.com review 215344 (H-Delay). Read on 2026-12-24.
