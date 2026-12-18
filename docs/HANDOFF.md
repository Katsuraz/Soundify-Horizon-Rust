# Handoff savestate (2026-12-17)

Read this first, then `AGENTS.md`, `docs/LICENSING_AND_CLEAN_ROOM.md` and `docs/SESSION_STATE.md`.

## Goal
An independently written Rust native mod for Horizon that reproduces Soundify's user-visible sound behavior where Horizon's API allows.

## Hard rules
- **Clean room.** The source Fabric jar is All Rights Reserved. Never commit, copy, decompile into the repo, or port its code, audio, textures or binaries. Document observable behavior only. Use only audio the owner has rights to, or CC0.
- **Exact pins.** Game commit `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`; horizon-mixins `e59da9094f0c2fdda6c627fe9eff22dec6a906f0`.
- **No guessed API symbols.** Cite exact pinned declarations for every hook or host call.
- Keep game-facing code in a thin adapter; keep logic in `src/core`.
- Update `docs/FEATURE_MATRIX.md` and `docs/SESSION_STATE.md` with every feature change. Only mark Verified after a targeted in-game test.

## Active branch and build state
- Repo: `Katsuraz/Soundify-Horizon-Rust`; active branch `sound-play-adapter`. Keep `main` untouched.
- Latest code fix: `f86a7debeaaab2bddb3e52f0ef121e1a6f4ee2d6`.
- GitHub Actions run [50069335425](https://github.com/Katsuraz/Soundify-Horizon-Rust/actions/runs/50069335425) passed pure-core and native-package jobs. Native job ran `cargo horizon-mod check` and `cargo horizon-mod build`.
- Artifact `soundify-horizon-rust-hmod`, ID `17123193826`; ZIP SHA-256 `f2876326e95ada0be14ca82036236652db2d5d86c188326db0eadc0570757ac2`.
- User confirmed Horizon loads the mod, normal audio remains intact, and the game is stable.
- User also confirmed configured volume adjustment, muting a specific sound, and applying config changes without restarting. These behaviors are runtime-verified.
- Diagnostic tone audibility is unconfirmed. Exact replacement, pitch-specific rule, profile switching and looping behavior are not individually runtime-verified.
- The .hmod is a source/metadata package compiled by Horizon locally, not a precompiled native executable.

## Current implementation
- `src/core`: playback request model, pitch policy, reverb interpolation, mixer decisions and validation.
- `src/config.rs`: JSON parsing/validation, up to 16 named profiles, legacy single-profile compatibility.
- `src/lib.rs`: native Hooks entrypoint, config registration/load/reload, active-profile mixer, `play_sound` adapter, debug-only generated PCM tone.
- Mixer supports source gain, identifier-fragment loudness/pitch, mute fragments, and start-time identifier replacement.
- Config can switch profiles by editing `active_profile`; no in-game profile selector/editor yet.
- Arbitrary per-source DSP/reverb is not exposed by the inspected Horizon API; do not fake parity.

## Verified Horizon API facts
- Native mods are Rust source packed into .hmod; launcher compiles against the pinned game SDK.
- `play_sound` receives `&dyn LoopContext` and `&mut PlaySoundEvent<'_>`; event fields permit sound identifier, source, volume, pitch, position, looping, delay, attenuation and relativeness edits; setting the optional sound to `None` cancels.
- `starting=true` is a new start or loop replay; `starting=false` is a live channel refresh. During refresh, `event.original` is the unedited baseline and `event.sound` contains cached edits.
- Config hooks: `register_configs`, `config_loading`, `config_reloading`.
- `ClientHost::play_local_pcm` accepts generated signed 16-bit interleaved PCM in supported mono/stereo sample rates.
- No arbitrary per-source DSP/reverb hook was found in the pinned API.

## Latest checkpoint (2026-12-18)
- Added a regression test for all 13 checked-in replacement destinations against the expected event registry fixture. This checks config/registry consistency, not sound accuracy. Commit `6fadd5982573340938d923c878c78f2e04c318e6`; CI pending.
- Latest previous CI run [50244778049](https://github.com/Katsuraz/Soundify-Horizon-Rust/actions/runs/50244778049) passed both core and native package jobs.
- Mapping audit wording now distinguishes explicit source metadata from independently verified acoustic correctness. The audit lives at `config/soundify_vanilla_mapping_audit.json`.
- Latest documentation checkpoint: `afe48bbb40ada37540ca0c1a678d3187aa8da14e`; CI run `50256785689` is queued at handoff update time.

## Next steps
1. The importer now performs a fail-closed staging preflight: every replacement target must exist as an event key in the supplied `sounds.json`, and duplicate vanilla source IDs are rejected. Rust runtime config parsing also rejects empty and duplicate source identifiers. This is not a runtime fallback.
2. The pinned mod-facing API does not expose the loaded sound registry for an `exists` query from `play_sound`; do not invent a host API. Revisit true runtime fallback only if a later SDK exposes that lookup.
3. Once the external JAR layer is staged locally, test Soundify event audibility, then test each of the 13 opt-in mappings. Source metadata association alone is not proof of an acoustically correct replacement.
4. Investigate the ten ambiguous vanilla IDs using additional block/entity context; do not choose candidates based on guesswork. If the pinned hook cannot obtain enough context, document those cases as unsupported rather than selecting arbitrary candidates.
5. Add core tests and continue mapping the remaining feature families; runtime-test pitch, exact replacement, profile switching, looping, and custom sound audibility.
6. Inspect exact settings/UI APIs before adding in-game profile controls.
7. Keep unsupported reverb/DSP explicitly Blocked.

## Licensing
The reference archive is All Rights Reserved. Clean-room behavioral compatibility only. Never commit its jar, extracted source, asset files, or proprietary sound data.
