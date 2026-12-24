# Punchwright against Spiff, Transient Designer, Transient Master and Trigger 2

Sources: https://oeksound.com/manuals/spiff, https://www.plugin-alliance.com/en/products/spl_transient_designer_plus.html, https://www.native-instruments.com/ni-tech-manuals/transient-master-manual/en/welcome-to-transient-master (the last one only as a search result) and shop pages about Trigger 2, read on 2026-12-24. "Measured" is from `crates/polish/src/tests/punch.rs`.

| Feature | Paid plugins | Ours | |
|---|---|---|---|
| Attack and sustain, however loud the sound is | Designer, Master | yes, ±24 dB; a hit 20 dB quieter is shaped the same (measured) | matched |
| Length of both | no | yes | better |
| Bands | Spiff works on single frequencies, the others on everything | 1 to 4, attack, sustain and level for each | better |
| Finds clicks at single frequencies, up or down | Spiff | yes: strength, how fine, decay, from, to | matched in kind |
| Five bands of sensitivity for that, choice of window | Spiff | **no**, a range from and to | missing |
| Steady tones do not pump | - | yes (measured) | |
| Gate for bleed | Trigger 2: leakage suppression | gate with look-ahead, hold and its own filters | matched for one track, **no suppression from other tracks** |
| Notes from hits | Trigger 2 | yes; each hit once, in time to 0.2 ms with look-ahead and 0.9 ms without (measured) | matched |
| Drums of its own | Trigger 2: large library, 8 layers, layers for velocity | 8 made by calculation, two at once, vary by strength and a little by chance | **no recordings, two layers** |
| Clipper | Designer Plus: soft limiter | yes, 8 times oversampled, knee and ceiling | matched |
| Side input as the key, listening to it | Designer Plus | yes | matched |
| Mix, trim, difference, middle or sides, link | Spiff | yes | matched |
| Waves before and after | no | yes, running or standing still at each hit | better |
| No delay | Designer, Master | "Live": 0 samples and the clipper | matched |
| Undo, A/B, MIDI learn, LFOs | some | yes | better |
| Ready settings | not counted | 36 | |

Not compared by ear against the paid plugins: none of them is on this PC.
