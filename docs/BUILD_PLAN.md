# Build plan

## P0 — Evidence and compatibility
- [x] Recheck the official Horizon Nightly index.
- [x] Inspect pinned API source and exact audio declarations.
- [x] Document native package contract, game commit, and mixins tool pin.
**Gate:** pinned API and package layout documented.

## P1 — Native hello-world
- [x] Create native Horizon manifest and Hooks entrypoint.
- [x] Add debug-only generated PCM diagnostic tone using `play_local_pcm`.
- [x] Run `cargo horizon-mod check` and `cargo horizon-mod build` in pinned-SDK GitHub Actions.
- [x] Install/open the .hmod in Horizon; user confirms mod appears in list.
- [ ] Confirm diagnostic tone audibility and inspect runtime logs.
**Gate:** native build and basic in-game loading pass; diagnostic playback still unconfirmed.

## P2 — Domain/audio foundation
- [x] Pure playback request model.
- [x] Pitch/volume policy primitives.
- [x] Reverb profile interpolation model.
- [x] JSON config schema and validation for source gains, mute fragments, loudness, pitch, and replacements.
- [x] Register client config and apply valid load/reload events to the live mixer.
- [x] Named profiles with active-profile selection in JSON; legacy single-profile configs remain supported.
- [ ] In-game profile selector/editor.
- [ ] Resource identifiers and replacement resolver.
- [ ] Audio-thread-safe event/state design.
**Gate:** pure-core tests pass; native adapter builds. Runtime rule behavior remains to be tested.

## P3 — First user-visible vertical slice
- [x] Implement source and identifier-fragment volume/pitch rules through the `play_sound` adapter.
- [x] Implement fragment-based sound suppression/cancellation in the pure policy and adapter.
- [x] Implement start-time identifier replacement through the documented `PlaySoundEvent` identifier field.
- [x] Register persistent client config with a safe empty default and live reload.
- [x] Add named profiles and file-based profile selection.
- [ ] Runtime-test a non-default volume/pitch rule and a mute rule.
- [ ] Runtime-test live config reload and profile switching.
- [ ] Runtime-test identifier replacement and looping behavior.
**Gate:** targeted configured behavior passes in Horizon, with no audio regressions.

## P4 — Custom playback and environmental audio
- [ ] Inspect pinned API for resource-backed sound registration/loading.
- [ ] Determine supported PCM decoding formats and implement a clean-room asset pipeline.
- [ ] Determine whether any supported API permits per-source DSP.
- [ ] If global reverb is unavailable, document a custom-PCM-only fallback instead of faking parity.
- [ ] Add performance and edge-case tests.

## P5 — Feature families
- [ ] Map vanilla sound identifiers into independently authored feature families.
- [ ] Footsteps and block interactions.
- [ ] Combat and projectile sounds.
- [ ] Inventory, crafting, and GUI sounds.
- [ ] Movement/equipment sounds.
- [ ] In-game profile UI, keybinds and settings.
- [ ] Network/server-triggered sounds.

## P6 — Release
- [ ] Full regression matrix.
- [ ] Compatibility metadata exact-match.
- [ ] Licensing and dependency audit.
- [ ] Reproducible artifact and SHA-256.
- [ ] Release notes state supported and missing features.
