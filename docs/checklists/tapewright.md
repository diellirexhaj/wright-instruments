# Tapewright against XLN Audio RC-20 Retro Color and the tape machines of Waves (J37, Kramer Master Tape)

What the paid ones do was read on the pages below, not tried by hand. "Measured" is from `crates/space/src/tape/tests.rs`.

| Feature | Paid | Ours | |
|---|---|---|---|
| Parts | RC-20: Noise, Wobble, Distort, Digital, Space, Magnetic; version 2 adds Echo and Loss | nine: the same eight and a tape machine | more |
| Order of the parts | RC-20 v2: parts can be moved | labels are dragged into any order | matched |
| Flux | RC-20: one amount for each part, movement by chance | one curve drawn by hand that moves all nine parts, each by its own amount, in seconds or beats, with unrest on top (measured: a drawn step comes out within 3 dB) | better |
| Kinds of noise | RC-20: vinyl, tape, machines, room and nature sounds, recorded | 31, all calculated: vinyl, shellac, tape, film, radio, mains, rain, fire, sea and so on; always, with the music, under it, or while the song runs | not recordings |
| Wobble | RC-20: wow and flutter with mix and stereo | wow and flutter in cents and hertz (measured), by chance, left and right apart, mix | matched |
| Distortion | RC-20: 6 types | 16 curves between two pitches, all within 2 dB of the loudness that came in (measured) | more |
| Digital | RC-20: rate and bits with smoothing | clock, bits, four codes, smoothing, a shaky clock | better |
| Magnetic | RC-20: wear, drop-outs, flutter of the level | holes, their length, level, lost treble, crooked head, print-through | better |
| Loss | RC-20 v2: sounds of small files | four kinds in the spectrum: music file, voice call, bad line, frozen frames | matched |
| Echo, space | RC-20: reverb, version 2 also an echo | 8 machines of Echowright, 8 rooms | matched |
| Tape machine | J37, Kramer: 7.5 and 15 inches a second, bias, noise, wow, flutter, three tapes | hysteresis with memory (Jiles and Atherton), 3¾ to 30 inches, four tapes, bias both ways, head bump, dirt, crosstalk, hiss (partials, treble and bump measured) | matched on paper, not compared with a real machine |
| Load | – | 8.6 % of one core at most, 7 % for the tape machine (measured) | |
| Tape stop | – | key with time down, time up and bend | more |
| Limits for wet and output | RC-20: low and high cut, width, magnitude slider | low and high cut, width, mix, and Wear for everything | matched |
| Window | RC-20: knobs on a grey box | labels on a worn box; each part draws what it does | own |
| Presets | RC-20: a large library and expansions; no number on the pages read | 100 in 11 banks | probably **far fewer** |
| Latency | RC-20: none known | the oversampling, always the same; Loss adds 11 ms while it is on and does not report it | **Loss comes late** |

Not compared by ear against the paid plugins: they are not on this PC.

Sources: xlnaudio.com/products/addictive_fx/effect/rc-20_retro_color; sweetwater.com (RC20plug); musicradar.com/reviews/tech/xln-audio-rc-20-retro-color-646595; pluginboutique.com/products/18184; waves.com/tape-emulation-plugins-compared-j37-vs-kramer-master-tape; musicradar.com/reviews/tech/waves-j37-tape-595177. Read on 2026-12-24.
