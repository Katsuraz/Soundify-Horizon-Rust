# Session state

**New AI: read [HANDOFF.md](HANDOFF.md) first.**

## 2026-12-17 (first successful native package and runtime smoke test)
- Fixed a Rust borrow conflict in `src/lib.rs` by copying the selected sound baseline fields before mutating the event.
- Commit `f86a7debeaaab2bddb3e52f0ef121e1a6f4ee2d6` on `sound-play-adapter`.
- GitHub Actions run [50069335425](https://github.com/Katsuraz/Soundify-Horizon-Rust/actions/runs/50069335425) passed both `pure-core` and `native-package`.
- Native CI successfully ran `cargo horizon-mod check` and `cargo horizon-mod build` against pinned SDK/game commit `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`.
- CI uploaded artifact `soundify-horizon-rust-hmod` (artifact ID `17123193826`); artifact ZIP SHA-256: `f2876326e95ada0be14ca82036236652db2d5d86c188326db0eadc0570757ac2`. The artifact contains `soundify_horizon_rust.hmod`.
- User installed/opened the .hmod in Horizon. Runtime smoke-test report: mod appears in Horizon (yes), normal Minecraft audio works (yes), stable/no crash (yes). Diagnostic tone is **unconfirmed** (user was not sure whether it played).
- This confirms package build and basic in-game loading, not yet the configured mixer rules, profile switching, sound suppression, identifier replacement, or full Soundify parity.
- Horizon SDK reports the package uses 65 API items and is portable across Nightlies while those API items remain unchanged.
- The .hmod is a source/metadata package that Horizon compiles on the user's machine; it is not a precompiled native executable.

## Existing implementation
- Pure core: playback models, reverb interpolation model, mixer rules and validation, JSON config parsing, and up to 16 named profiles. Legacy single-profile JSON remains compatible.
- Native adapter: client config registration/load/reload; selected profile applies to `play_sound`; source gain, identifier-fragment loudness/pitch, mute fragments, and start-time identifier replacement.
- `play_sound` live refresh calculations use the original baseline to prevent compounding. Identifier replacement is start-only.
- Debug builds attempt one short generated PCM diagnostic tone on first client tick. Whether it was audible remains unconfirmed.
- In-game profile editor/selector, custom asset loading/decoding, broader feature-family mappings, and DSP/reverb are not complete. Arbitrary per-source DSP/reverb is currently blocked by the documented Horizon API.

## Active branch and pins
- Repository: `Katsuraz/Soundify-Horizon-Rust`
- Active branch: `sound-play-adapter`; keep `main` untouched.
- Game/Horizon commit: `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`
- horizon-mixins source pin: `e59da9094f0c2fdda6c627fe9eff22dec6a906f0`

## Next work
1. Map vanilla sound identifiers into feature families using behavior-level research only; do not copy proprietary source tables.
2. Add targeted tests for each family/rule and document exact config examples.
3. Investigate exact pinned Horizon APIs for sound asset registration/loading and supported custom audio decoding before implementing custom playback.
4. Later, runtime-test an actual config rule (volume/pitch and mute), live reload, profile switching, replacement, and loops. Diagnostic tone can be checked separately.
5. Inspect exact settings/UI APIs before implementing an in-game profile selector/editor.

## Resume checklist
- Start on `sound-play-adapter`, never assume `main` contains this work.
- Read `AGENTS.md`, `docs/LICENSING_AND_CLEAN_ROOM.md`, this file, and `docs/HANDOFF.md`.
- Do not mark a feature Verified without a targeted in-game test.
- Keep original Soundify JAR/source/assets out of the repository.
