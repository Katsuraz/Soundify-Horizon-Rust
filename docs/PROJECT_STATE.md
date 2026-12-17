# Project state

Updated: 2026-12-17

## Goal
Create an independently authored Rust native mod for Horizon that reproduces Soundify's user-visible sound behavior where the Horizon API permits.

## Current phase
**Phase 1: native skeleton and audio API mapping.** The repository now has a real Horizon native package manifest, a Rust Hooks entrypoint, and a debug-only PCM smoke test. It has not yet been built or loaded in a Horizon instance.

## Source facts from inspected archive
- Mod id/version: `soundify-reborn` / `1.4.1`
- Target: Minecraft `~26.3`; Java `>=25`
- Fabric client entrypoint: `com.soundify.client.SoundifyClient`
- Client Mixin config: `soundify-reborn.client.mixins.json`
- 379 classes in `com/soundify/`; 108 client Mixins declared
- 978 sound resource files
- Audio, environmental, block/footstep, combat, UI, inventory/crafting, movement/equipment, profiles/configuration, and network-related feature families.

## Horizon target
- Nightly: `2026-12-13`
- Game source commit: `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`
- SDK label: `sdk-7ec3f5b46c2cd06bff377e8080bffef3e7edff19`
- horizon-mixins source commit: `e59da9094f0c2fdda6c627fe9eff22dec6a906f0`
- Official release index: https://playhorizon.dev/releases

The mixins pin is the exact `mixins_tool::REV` from the pinned Horizon source. Recheck the release index before each new compatibility pin. Never mix an SDK from a different game commit.

## Current implementation
- Native Horizon package manifest and pinned `[native]` section.
- Native `mod_api::Hooks` entrypoint.
- Debug-only 100 ms generated PCM tone through `ClientHost::play_local_pcm` on first client tick.
- Pure Rust core for playback requests, pitch/volume validation, and air/water reverb profile interpolation.
- CI for the SDK-independent core only.
- Declared client Mixin inventory and clean-room licensing rules.

## Important API findings
- `ClientHost::play_local_pcm` accepts interleaved signed 16-bit PCM, 1–2 channels, 8–192 kHz.
- `play_local_sound`, `sound_source_pause`, and `sound_source_stop` are available.
- `sound_play` can transiently edit base volume/pitch or cancel before subtitles/backend writes.
- The `sound_play` hook runs on the game thread and exposes no Host/world borrow or arbitrary reverb/DSP.
- Arbitrary reverb across ordinary game sounds is not currently supported by the documented hook.

## Next action
Run `cargo horizon-mod check` and `cargo horizon-mod build` on a machine with the Horizon launcher, then `horizon-launcher native-build` for a test instance. Fix any compile errors from the exact SDK before implementing the `sound_play` hook adapter.
