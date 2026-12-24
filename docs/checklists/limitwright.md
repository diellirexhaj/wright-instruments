# Limitwright against the best paid limiter

Rival: FabFilter Pro-L 2. Sources: https://www.fabfilter.com/products/pro-l-2-limiter-plug-in,
https://www.fabfilter.com/help/pro-l/using/advancedsettings

| Feature | Pro-L 2 | Limitwright |
|---|---|---|
| Kinds of limiting | 8 | 8: clear, punch, open, even, loud, dense, glue, safe |
| Look ahead, attack, release | yes | 0.1 to 5 ms, 1 ms to 1 s, 5 ms to 3 s |
| Separate link for peaks and for the slow part | yes | yes |
| True peaks | yes | yes, measured with the filter of ITU-R BS.1770 annex 2 and held |
| Oversampling | to 32x for everything | to 32x for the clipper; the gain itself is smooth over the whole look ahead and works at the plain rate, against peaks at 4x |
| Loudness | EBU R 128, BS.1770-4, ATSC A/85, short, momentary, integrated, range | momentary, short, integrated, range after BS.1770 and Tech 3341/3342 |
| Targets | scales for streaming and broadcast | 9 targets, distance from the target, and a button that sets the gain for it |
| K scales | yes | K-12, K-14, K-20, full scale, loudness |
| Dither and noise shaping | 3 shapes, 16 to 24 bits | 4 shapes, 8 to 24 bits |
| Centre the wave (DC filter) | yes | yes |
| Only what is taken, as loud as before | yes | yes |
| Side input | yes | yes |
| Clipper before it | no | yes, with its curve, soft corner and inner rate |
| Surround up to 9.1.6 | yes | no, stereo |
| Small and full screen view | yes | no, the window can be resized |
| Presets | many | 29 |

## Where it falls short

- Stereo only.
- The kinds of limiting are own designs; no blind listening test against the rival was made.
- Hosts learn a changed inner rate only when the sound is started again. The window says so.
