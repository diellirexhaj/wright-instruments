# Esswright against Pro-DS and Weiss Deess

Sources: https://fabfilter.com/help/pro-ds/using/overview and https://www.softube.com/manuals/weiss-deess, read on 2026-12-24. "Measured" is from `crates/polish/src/tests.rs`.

| Feature | Pro-DS | Weiss Deess | Ours | |
|---|---|---|---|---|
| Threshold, range | yes | yes, and ratio, knee, makeup | yes; with 9 dB of range an s goes down by 8.6 to 9.0 dB and the vowels by 0.00 dB (measured) | matched; **no ratio** |
| Knows an s from a bright tone | "Single vocal" | no | yes: share of the highs and noisiness; a tone at 7 kHz as loud as an s loses 0.00 dB (measured) | matched |
| Mode for everything that is no voice | "Allround" | yes | "Anything" | matched |
| Kinds of voice | no | in the presets | low, middle, high, child, whisper | better |
| Whole sound or only the highs | yes | bands only | yes | matched |
| Only the peaks of the s itself | no | no | yes, in the spectrum | better |
| Two bands | no | two, freely placed | s and a second region for harshness | matched |
| Threshold follows the voice | no | no | yes; the same words 15 dB quieter are treated the same to 0.1 dB (measured) | better |
| Breaths | no | no | yes: a breath goes down by 12.0 of 12 dB, words by 0.00 dB (measured) | better |
| Pops of p and b | no | no | yes: 18.0 of 18 dB (measured) | better |
| Look-ahead | up to 15 ms | no | up to 5 ms; the first 8 ms of an s are cut by 8.6 of 9 dB (measured) | matched in effect |
| Attack, release | automatic | attack, two releases, average, hold | attack, hold (not when only the s is cut), release | **no second release** |
| Side input | yes | yes | yes | matched |
| Link, only middle, only sides | yes | yes, with own settings for each | yes, one set of settings | **no own settings for each side** |
| Listen to the trigger, to what is taken away | yes | yes | yes | matched |
| Oversampling | up to 4 times | no | not needed: the gain moves slower than the sound | |
| Low delay | look-ahead off | 51 samples | "Live": 0 samples; there the start of an s slips through (2.8 of 9 dB in the first 8 ms, measured) | matched |
| Picture | level with the s marked | spectrum | both: the last seconds with s, breaths and pops in colour, and the spectrum | better |
| Switching the way it works while the host runs | yes | yes | **no**, it waits until the host switches the plugin on again | missing in wright-core |
| Undo, A/B, MIDI learn | yes | A/B | yes, and LFOs and macros | matched |
| Ready settings | not counted | yes | 30 | |

Tested with made vowels and noises, not with recordings of real voices, and not compared by ear against the paid plugins: neither is on this PC.
