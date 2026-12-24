# How a plugin is made here

Every plugin is one `Spec` in one of the crates `keys`, `drums`, `plucked`, `bows`, `synths`, `mix`, `polish`, `voice`, `space`, `rhythm`. Hammerwright (`crates/keys/src/hammer/`) is the example: `mod.rs` (parameters, engine, `SPEC`), `face.rs` (window), `sounds.rs` (presets). The rest of the program (hosts, windows, saving, the app) is done by `wright-core`, `wright-shell` and `wright-suite`.

## The bar

- A plugin is finished when it has at least the features, effects and library of the best paid plugin of its kind. Look up what that one can do, write it into `docs/checklists/<id>.md` as a table (feature, paid plugin, ours) with the sources, and work until every row is matched or beaten. Where that is not possible, the row says plainly what is missing. Paid plugins may be named there, never inside a plugin.
- Sounds are calculated. No samples, no downloads, no network, no new dependencies.
- It has to sound right, not only make noise. Measure what matters: tuning, spectrum, attack, decay, gain curves, frequency responses, aliasing, latency.
- It has to look like a finished product with a character of its own that fits what it does. All drawn in code. Two plugins must not look alike.

## What every plugin gets for free

Volume, bypass, two LFOs, four macros, a six-slot modulation matrix, MIDI learn, undo and redo, A/B, a preset browser with search, favourites, saving, variations and random sounds, a resizable window, smoothing of all controls. Instruments also get: EQ, compressor, drive, phaser, chorus, tremolo, delay, reverb, width, temperaments and Scala files, MPE, velocity curves, a safety limiter at the end. **Don't build these again**; use them in presets through `Preset::fx(DEFS.len(), &[(C::REVERB, 1.0), …])` and `.moved(DEFS.len(), slot, source, P::X, amount)`.

## The parts

- `params! { P { "Page" { NAME = Def::pct("id", "Name", 0.5), … } … } }` makes the enum `P` and `DEFS`. Ids are short, lower case, unique, never like one in `common.rs`. Names are plain words in sentence case. Read values with `v[P::X]`, `v.on(P::X)`, `v.pick(P::X)`; they are already smoothed per slice of at most 32 samples.
- `Engine::event` gets notes, bends, pedals (`Cc`; 64, 66 and 67 are not handled for you), `Panic`. `Engine::render` adds to silence (instrument) or changes what is there (effect). `Slots` hands out voices.
- **`event` and `render` never allocate, lock, print, read files or do long work.** Slow work (responses, wavetables) goes to `Spec::heavy`: `ctx.order(…)` asks for it, `Engine::receive` takes it. `receive` also runs on the sound thread: swap the contents and give the same box back (`let mut new = new.downcast::<T>().ok()?; std::mem::swap(&mut self.t, &mut *new); Some(new)`), never `Box::new`.
- Tables (`shared.set_array`, `shared.edit`, `shared.copy`, `Preset::array`) hold steps, curves, drawn waves. The engine copies them with `shared.copy` when `shared.changed` moved. They are saved with the project.
- `ctx.probe(i, x)` sends numbers to the face (`pn.probe(i)`), 2048 of them. `wright_dsp::analyse::Analyser` with `pn.spectrum` shows a spectrum.
- `ctx.tuning` gives the pitch of a key. `ctx.beat`, `ctx.tempo`, `ctx.playing` follow the host. `ctx.out` sends notes on (`sends: true`). `io.side` is the second input (`side: true`).
- `Engine::latency` tells the delay; bypass and hosts are corrected with it. Effects mix their dry part with the same delay.
- The face draws with `Panel` (`crates/core/src/ui/panel.rs`) in logical units, below the header; text `y` is the middle of the line. Every parameter must be reachable: use tabs (`pn.num` / `pn.set_num`) when one page is full. Useful: `knob`, `knob_as`, `knob_grid`, `fader`, `drawbar`, `slider`, `switch_named`, `choice`, `pick`, `xy`, `envelope`, `bars`, `cell`, `plot`, `spectrum`, `meter`, `needle`, `seven`, `keys`, `surface`, `glow`, `path`, `shape`, `write`.
- Building blocks for sound are in `crates/dsp`: read what is there before writing another.

## Rules

- Use the profile `quick` while you work: it builds fast and runs fast, which the tests need.
- No names of brands, products, artists or songs in a plugin: not in names, presets, comments.
- Comments say why, in plain words. No `unwrap` in the sound.

## Workbench

```
cargo build --profile quick -p wright-keys --features pictures --example bench-keys
target/quick/examples/bench-keys look <id> play target/look/<id>.png
     … look <id> <play|effects|movement|keyboard|sounds> <file.png> [sound or -] [scale] [tab=1]…
     … hear <id> <sound> <file.wav> [lowest key]
     … levels <id>      level and brightness of every sound
     … scale <id> [sound]   level, brightness, decay of every sixth key at three strengths
     … load <id>        share of one processor core
     … check <id>       the common checks
cargo test --profile quick -p wright-keys
```

## Done means

1. `check` passes for every plugin (it is also a test in `src/tests.rs`), and there are tests of your own for what the plugin promises: in tune over the range, the ratio of a compressor, the notes of a sequencer, the reduction at a frequency.
2. `levels`: instruments average -18 dB ±3 with peaks below 0 dB in every preset; effects leave the level of music within ±3 dB unless the preset is meant to change it.
3. `load` below 15 % for instruments and 8 % for effects, better far less. Measure again when a number surprises you: other programs slow it down.
4. At least 40 presets for an instrument, 60 for a synthesizer, 25 for an effect, each one worth having and clearly different, in sensible banks, with the best one first.
5. You have looked at pictures of every tab and page with your own eyes, at least twice, and fixed what looked cheap: nothing overlaps, nothing is cut off, no empty areas, clear order, enough contrast.
6. The checklist is written, with honest gaps.
7. The plugin is in `ALL` of its crate.
