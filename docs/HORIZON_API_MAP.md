# Horizon API map

Target:
- Game commit: `7ec3f5b`
- Exact SDK: `sdk-7ec3f5b46c2cd06bff377e8080bffef3e7edff19`
- Official release: https://github.com/horizon-rust/horizon/releases/tag/sdk-7ec3f5b46c2cd06bff377e8080bffef3e7edff19

## Verified pinned API declarations

Pinned source files:
- [Host effects declarations](https://github.com/horizon-rust/horizon/blob/7ec3f5b46c2cd06bff377e8080bffef3e7edff19/crates/horizon-mod-vocab/src/host/effects.rs)
- [SoundPlay and SoundSource types](https://github.com/horizon-rust/horizon/blob/7ec3f5b46c2cd06bff377e8080bffef3e7edff19/crates/horizon-mod-vocab/src/client/types.rs)
- [sound_play hook notes](https://github.com/horizon-rust/horizon/blob/7ec3f5b46c2cd06bff377e8080bffef3e7edff19/crates/horizon-mod-vocab/src/hooks/sound_play.rs)
- [Native mod package guide](https://github.com/horizon-rust/horizon/blob/7ec3f5b46c2cd06bff377e8080bffef3e7edff19/docs/modding/src/how-to/native-mods.md)

### Local playback
In `crates/horizon-mod-vocab/src/host/effects.rs`:
```rust
fn play_local_sound(&self, sound: &SoundPlay, after: u32) -> Option<SoundRef>;

fn play_local_pcm(
    &self,
    sound: &SoundPlay,
    samples: &[i16],
    rate: u32,
    channels: u16,
    start: u32,
    after: u32,
) -> Option<SoundRef>;

fn sound_source_pause(&self, source: SoundSource, paused: bool) -> bool;
fn sound_source_stop(&self, source: SoundSource) -> bool;
```

In `crates/horizon-mod-vocab/src/client/types.rs`, `SoundPlay` carries:
- `identifier: String`, `source: SoundSource`
- `volume: f32`, `pitch: f32`
- `position: [f64; 3]`
- `looping: bool`, `delay: i32`
- `attenuation: SoundAttenuation`, `relative: bool`

It provides `SoundPlay::ui(identifier)`, `SoundPlay::at(identifier, source, position)`, `with_volume`, `with_pitch`, and `looping`.

The `play_local_pcm` contract is:
- Signed 16-bit PCM, interleaved.
- 1 or 2 channels; sample rate 8,000–192,000 frames/sec.
- `start` is a frame offset; samples are copied during the call.
- Maximum 28,800,000 samples (ten minutes of mono at 48 kHz).
- Returns `None` on server or invalid/empty/out-of-range input.
- The event identifier is not loaded; it labels the play for hooks and muffle exemptions.

### Sound instance control
`SoundRef` follows one play and is not reused. The API documentation describes `state`, `stop`, `fade`, `set_pitch`, and `set_position`. Handles become stopped/stale when the sound ends, is stopped, or levels are cleared. Confirm exact receiver signatures before implementing the adapter.

### Intercepting ordinary game sounds
Pinned hook notes at `crates/horizon-mod-vocab/src/hooks/sound_play.rs` describe `sound_play`:
- Intercepts actual client sound starts and live parameter updates.
- `SoundPlayback` identifies the instance, event, source, position, relative flag, and whether it is starting.
- A mod may edit base volume/pitch transiently or cancel before subtitles/backend writes.
- Invalid edits cancel.
- No Host/world borrow and no reverb/DSP are supplied.
- Runs on the game thread.
- Requires the bundle's `hooks` capability.

This is the main path for per-sound gain/pitch and suppression. It is **not** a documented arbitrary DSP or event-identifier replacement interface.

### `play_sound` (PlaySoundEvent)
Declared in `crates/horizon-mod-vocab/src/hooks/sound_events.rs` at `7ec3f5b`. Fires at the start of vanilla's `SoundEngine.play`, before the engine's own checks, for every sound the client plays, and again each tick for a sound still playing.
- **Trait signature (confirmed by the launcher's compiler, E0050):** `fn play_sound(&self, context: &dyn LoopContext, event: &mut PlaySoundEvent<'_>)`. The flat `native_play_sound(context, instance, starting, original, sound)` is the game's internal target, not the mod's signature.
- Fields used by the game's own tests (`horizon-client-render/src/sound_engine/hooks.rs`): `event.instance: u64`, `event.starting: bool` (false on tick refreshes), `event.original` (the sound as asked for, read-only), `event.sound: &mut Option<SoundPlay>` (starts as a copy of `original`).
- Edit `event.sound`'s identifier, source, volume, pitch, position, looping, delay, attenuation or `relative`, or write `*event.sound = None` to play nothing. A changed identifier is resolved again with its own weighted pick.
- Because the hook also runs on tick refreshes of a playing sound, an edit must be a pure function of the sound; otherwise the live channel flips between values.
- Later mods see earlier mods' edits in `event.sound` and the original in `event.original`. Client-side only; keep it fast.
- Sibling notices: `play_sound_source` (non-streamed sound started on a channel) and `play_streaming_source` (music, records).

### Source controls
`SoundSource` values in pinned `client/types.rs`: Master, Music, Records, Weather, Blocks, Hostile, Neutral, Players, Ambient, Voice, Ui.

Pausing/stopping is client-local and applies at the next audio update. Source pause is shared among mods rather than reference-counted; source stop does not cancel sounds still waiting out their delay.

## Verified API surface vs remaining unknowns
| Surface | Evidence | Status |
|---|---|---|
| Play custom PCM | `play_local_pcm` exact declaration and docs | Verified |
| Play a sound event | `play_local_sound` exact declaration and docs | Verified |
| Per-source pause/stop | Exact declarations and behavior docs | Verified |
| Edit/cancel sound starts | `sound_play` hook notes | Verified at behavior level; exact event struct signature still to record |
| Arbitrary per-source DSP/reverb | Hook notes explicitly say no reverb/DSP | Unavailable through this hook |
| Change event identifier in-place | Not documented among mutable fields | Unknown |
| Resource-pack sound assets | Native mod content reader, external JAR asset layers, sounds.json merger and Ogg/Vorbis decoder inspected at the pinned commit | Verified for passive resource loading; original archive staging and audible replacement remain pending |
| Config persistence and UI | Some API surfaces identified; package wiring pending | Investigating |

### Custom sound resources and external JAR layers

At the pinned commit:
- Native mod resources load through the same content reader as content mods.
- A mod's assets use assets/<namespace>/... paths; sounds.json is merged across resource layers.
- The audio backend resolves the selected sound file from assets/<namespace>/<path> and decodes Ogg/Vorbis.
- play_local_sound accepts a registered resource event ID; play_local_pcm remains available for generated/decoded samples.
- Native mods may declare ordered [[jar]] asset layers. The cargo-horizon-mod use-jar command records the source JAR's id, version and SHA-512, stages its bytes in the local Horizon home, and can limit loading to selected asset prefixes with --take.
- External JAR layers expose passive assets/data only. Java classes and the source JAR's own pack metadata do not run or load. The JAR bytes are not copied into the .hmod.

Soundify's observed asset namespace is soundify-reborn, with custom event IDs under soundify-reborn:custom_replacement_events/. The repository now contains tools/prepare_soundify_assets.py and docs/SOUND_ASSET_PIPELINE.md for validating and staging only assets/soundify-reborn from the user's local original archive. This has not yet been run against the archive or heard in-game.

## SDK artifact identities
Official GitHub release metadata:
- `api-source.tar.xz` SHA-256: `8df4ab67df84006732fc49ef6de68fb02136a10ade4747e61c4202354237862a`
- `api-x86_64-pc-windows-gnu.tar.xz` SHA-256: `08a8ac37089edfdb1709a0efcfa7d97316417c74ca656445b318544e27ce32bc`
- `sdk.json` SHA-256: `01913d2ff792c6576a09511dd779378412b83c840c60a005871d1385dd3866e6`
- `surface.json` SHA-256: `1bb50067af03ad3f40321d0ac1657f14951696d43e3c790b3ffe9b9677d7b463`
- `calls.json` SHA-256: `b7fd8392170f62dfc5185f483941b7300e3178b7c3359d43e4ab37719ec144c9`

The release also provides signed `SHA256SUMS` and `SHA256SUMS.sig`. Verify signatures and downloaded file hashes before use. Do not commit large SDK binaries to this project.

## Next
Inspect exact `SoundRef` and hook event signatures, then inspect a minimal native-mod example and package format. Only then wire this pure core into Horizon.
