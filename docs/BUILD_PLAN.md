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
**Gate:** native build and basic in-game loading pass.

## P2 — Domain/audio foundation
- [x] Pure playback request model.
- [x] Pitch/volume policy primitives.
- [x] Reverb profile interpolation model.
- [x] JSON config schema and validation for source gains, mute fragments, loudness, pitch, and replacements.
- [x] Register client config and apply valid load/reload events to the live mixer.
- [x] Named profiles with active-profile selection in JSON; legacy single-profile configs remain supported.
- [ ] Runtime-test named-profile switching.
- [ ] In-game profile selector/editor.
**Gate:** pure-core tests and native build pass; basic config load/reload runtime-tested.

## P3 — First user-visible vertical slice
- [x] Implement source and identifier-fragment volume/pitch rules through the `play_sound` adapter.
- [x] Implement fragment-based sound suppression/cancellation.
- [x] Implement start-time identifier replacement.
- [x] Register persistent client config and live reload.
- [x] Add named profiles and file-based profile selection.
- [x] Runtime-test volume adjustment, specific sound muting, and config reload without restarting (user-confirmed).
- [ ] Runtime-test pitch-specific rule.
- [ ] Runtime-test identifier replacement and looping behavior.
**Gate:** core mixer slice is implemented and basic volume/mute/reload behavior passes in Horizon.

## P4 — Custom playback and environmental audio
- [x] Inspect pinned API for resource-backed sound registration/loading, resource-layer merging, and Ogg/Vorbis decoding.
- [x] Add a local external-JAR importer that stages only assets/soundify-reborn without copying proprietary bytes into Git or the .hmod.
- [x] Audit the supplied archive: 332 events, 975 OGG files, 952 unique file refs, zero missing refs.
- [x] Extract 39 explicit vanilla mappings; add 13 unambiguous opt-in replacements and record ten ambiguous groups.
- [ ] Run the importer on the user's PC to stage the external asset layer.
- [x] Add fail-closed staging preflight: every configured destination must exist in the supplied archive's `sounds.json`; reject duplicate source IDs.
- [x] Reject empty or duplicate replacement source identifiers in runtime config parsing, matching the staging preflight policy.
- [ ] Add runtime fallback only if a future mod-facing API exposes the loaded sound-event registry. The current pinned hook has no supported existence lookup.
- [ ] Runtime-test the 13-entry replacement batch and custom sound audibility.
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
