# Build plan

## P0 — Evidence and compatibility
- [x] Recheck the official Horizon Nightly index.
- [ ] Download and verify the exact-build SDK manifest and signed checksum files on the build machine.
- [ ] Verify SDK artifact hashes against the signed manifest.
- [x] Inspect pinned API source and exact audio declarations.
- [x] Document native package contract, game commit, and mixins tool pin.
**Gate:** API and package layout are documented; signed SDK artifact verification remains a local build prerequisite.

## P1 — Native hello-world
- [x] Create native Horizon manifest and Hooks entrypoint.
- [x] Add a debug-only generated PCM smoke test using `play_local_pcm`.
- [ ] Run `cargo horizon-mod check` and `cargo horizon-mod build` with the pinned SDK.
- [ ] Install into a clean test instance with native-code trust enabled.
- [ ] Verify load, diagnostic tone, restart behavior, and logs.
**Gate:** repeatable native build and successful in-game load.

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
- [x] Exact `play_sound` event signature and subscription requirements, verified at pinned commit `7ec3f5b`.
**Gate:** unit tests and verified API adapter.

## P3 — First user-visible vertical slice
- [x] Implement source and identifier-fragment volume/pitch rules through the `play_sound` adapter (pinned-SDK rebuild pending).
- [x] Implement fragment-based sound suppression/cancellation in the pure policy and adapter (config connection pending).
- [x] Implement start-time identifier replacement through the documented `PlaySoundEvent` identifier field (pinned-SDK rebuild pending).
- [x] Register persistent client config with a safe empty default and live reload.
- [x] Add named profiles and file-based profile selection.
- [ ] Add in-game profile selection UI.
- [ ] Runtime test on pinned Nightly.
**Gate:** pinned-SDK build succeeds, expected sound behavior is runtime-tested, no crash, config survives restart.

## P4 — Custom playback and environmental audio
- [ ] Resource-backed sound loading and replacement.
- [ ] PCM decoding and playback for supported formats.
- [ ] Determine whether any supported API permits per-source DSP.
- [ ] If global reverb is unavailable, document a custom-PCM-only fallback instead of faking parity.
- [ ] Add performance and edge-case tests.

## P5 — Feature families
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
