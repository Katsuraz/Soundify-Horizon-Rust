# Session state

**New AI: read [HANDOFF.md](HANDOFF.md) first.**

## 2026-12-17
- Created private repository `Katsuraz/Soundify-Horizon-Rust`.
- Pinned target to official Horizon Nightly 2026-12-13, game commit `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`.
- Pinned exact-build SDK label `sdk-7ec3f5b46c2cd06bff377e8080bffef3e7edff19`.
- Pinned horizon-mixins source to `e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, read from the pinned source tree's `mixins_tool::REV`.
- Added native package manifest, Cargo SDK dependency, `mod_api::Hooks` entrypoint, and debug-only PCM diagnostic tone.
- Split pure audio policy code into `src/core` so CI can test it without the SDK.
- Added the declared client Mixin inventory and specialist agents, including bytecode, config, performance, and release roles.
- Verified exact pinned API declarations at `crates/horizon-mod-vocab/src/host/effects.rs` and `crates/horizon-mod-vocab/src/client/types.rs`.
- Confirmed `ClientHost::play_local_pcm`, `play_local_sound`, `sound_source_pause`, `sound_source_stop`, and the `SoundPlay` model.
- Confirmed `sound_play` can edit base volume/pitch or cancel before subtitles/backend writes; it runs on the game thread and provides no Host/world borrow or reverb/DSP.
- CI formatting and pure-core tests passed on commits through `3a08d229d6a6832a62a7323251e8c2444073d667`; the latest docs/manifest-only run also passed both test steps and was completing.
- Native SDK fetch/build and in-game runtime test have not been run in this environment.

## 2026-12-17 (branch `sound-play-adapter`)
- Added `src/mixer.rs` to the pure core: `MixerRules::decide` returns Keep, Drop or Edit (volume, pitch, optional replacement identifier) with clamping and config validation. 8 unit tests, all passing with `cargo test --manifest-path src/core/Cargo.toml`.
- Added a `play_sound` adapter in `src/lib.rs` that applies the decision. Default rules change nothing.
- Found that `hooks/sound_events.rs` at `7ec3f5b` declares `play_sound` (`PlaySoundEvent`) with a mutable `Option<SoundPlay>`: identifier, volume, pitch, source, position, looping, delay, attenuation and relativeness are editable, and `None` cancels. This answers the open "event identifier replacement" question; `sound_play` (notes only) is the separate live-update hook.
- Signature `(&self, &dyn LoopContext, instance: u64, starting: bool, original: &SoundPlay, sound: &mut Option<SoundPlay>)` follows the flat target `native_play_sound` and the game's loop-hook tests (`wire_loopback/living_jump_power_hook.rs`). **Not compiled**: no network for the SDK in this environment. If it fails, read the generated `Hooks` trait in `.horizon/sdk/` and fix the adapter only.

## Resume checklist
1. Confirm the newest CI run finishes green.
2. On a Horizon-equipped machine, run `cargo horizon-mod check` then `cargo horizon-mod build`.
3. Run `horizon-launcher native-build . --instance <instance> --trust-native-code`.
4. If compile fails, use the exact SDK error and declarations; do not guess or retry blind.
5. Inspect exact `SoundPlayback` event signature and implement volume/pitch/cancel behavior.
6. Add config storage and profiles, then runtime test on Nightly `7ec3f5b`.
