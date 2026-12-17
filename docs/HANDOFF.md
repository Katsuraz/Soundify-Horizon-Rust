# Handoff savestate (2026-12-17)

Read this first, then `AGENTS.md`, `docs/LICENSING_AND_CLEAN_ROOM.md` and `docs/SESSION_STATE.md`.

## Goal
An independently written Rust native mod for Horizon that reproduces the user-visible sound behavior of the Fabric mod Soundify, where Horizon's API allows. Owner: GitHub user `Katsuraz`.

## Hard rules
- **Clean room.** The source Fabric jar is All Rights Reserved. Never commit, copy, decompile into the repo, or port its code, audio, textures or binaries. Document observable behavior only. Use only audio the owner has rights to, or CC0.
- **Exact pins, never mixed.** Game commit `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`; horizon-mixins `e59da9094f0c2fdda6c627fe9eff22dec6a906f0`.
- **No guessed API symbols.** Cite the exact declaration at the pinned commit for every hook or host call.
- Keep game-facing code in a thin adapter; keep logic in `src/core` (SDK-free and tested in CI).
- Update `docs/FEATURE_MATRIX.md` and `docs/SESSION_STATE.md` with every feature change. Do not mark Verified without a targeted in-game run.

## Active branch and build state
- Repo: `Katsuraz/Soundify-Horizon-Rust`; active branch `sound-play-adapter`. Keep `main` untouched.
- Latest code fix: `f86a7debeaaab2bddb3e52f0ef121e1a6f4ee2d6` (borrow-safe sound baseline handling).
- GitHub Actions run [50069335425](https://github.com/Katsuraz/Soundify-Horizon-Rust/actions/runs/50069335425) passed both pure-core tests and native package.
- Native job successfully ran `cargo horizon-mod check` and `cargo horizon-mod build`, and uploaded `soundify-horizon-rust-hmod` (artifact ID `17123193826`). Artifact ZIP SHA-256: `f2876326e95ada0be14ca82036236652db2d5d86c188326db0eadc0570757ac2`.
- User installed/opened the .hmod in Horizon. Confirmed: mod appears in list, normal Minecraft audio works, no crash/stability issue. Diagnostic tone: unconfirmed.
- This is a basic runtime smoke test only. It does **not** verify mixer config behavior, hot reload, profiles, mute, replacement, or complete Soundify parity.
- Horizon's builder packages source/metadata into .hmod; Horizon compiles it locally. Do not describe this artifact as a precompiled native binary.

## Current implementation
- `src/core`: playback request model, pitch policy, reverb interpolation, mixer decisions and validation.
- `src/config.rs`: JSON parsing/validation, named profiles (max 16), legacy single-profile compatibility.
- `src/lib.rs`: native `Hooks` entrypoint, config registration/load/reload, active-profile mixer, `play_sound` adapter, debug-only generated PCM tone.
- Mixer supports source gain, identifier-fragment loudness/pitch, mute fragments, and start-time identifier replacement. The hook uses the original baseline for live refreshes to avoid compounding.
- Config can be switched by editing `active_profile` in the JSON file. No in-game profile selector/editor yet.
- Reverb/DSP: arbitrary per-source DSP is not exposed by the inspected Horizon API; do not fake parity.

## Verified Horizon API facts
- Native mods are Rust source packed into .hmod; launcher compiles against the pinned game SDK.
- `play_sound` receives `&dyn LoopContext` and `&mut PlaySoundEvent<'_>`. The event permits sound identifier, source, volume, pitch, position, looping, delay, attenuation and relativeness edits; setting the optional sound to `None` cancels.
- `starting=true` is a new start or loop replay; `starting=false` is a live channel refresh. During refresh, `event.original` is the unedited baseline and `event.sound` contains cached edits.
- Config hooks: `register_configs`, `config_loading`, `config_reloading`; config files are scoped per mod and reload when edited.
- `ClientHost::play_local_pcm` accepts generated signed 16-bit interleaved PCM in supported mono/stereo sample rates.
- No arbitrary per-source DSP/reverb hook was found in the pinned API.

## Next steps
1. Map feature families from vanilla identifiers and documented behavior, keeping the mapping independently authored.
2. Add pure-core tests and config examples for the chosen feature families.
3. Inspect exact pinned SDK support for registering/loading custom sound assets and decoding supported formats.
4. Prepare a targeted in-game config test (one gain rule and one mute rule), then test hot reload and profile switching.
5. Investigate the exact pinned settings/UI APIs before adding in-game profile controls.
6. Keep unsupported reverb/DSP explicitly Blocked.

## Licensing
The reference archive is All Rights Reserved. Clean-room behavioral compatibility only. Never commit its jar, extracted source, asset files, or proprietary sound data.
