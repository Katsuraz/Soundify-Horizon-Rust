# Handoff savestate (2026-12-17)

Read this first, then `AGENTS.md`, `docs/LICENSING_AND_CLEAN_ROOM.md` and `docs/SESSION_STATE.md`.

## Goal
An independently written Rust native mod for Horizon that reproduces the user-visible sound behavior of the Fabric mod Soundify, where Horizon's API allows. Owner: GitHub user `Katsuraz`.

## Hard rules (do not break)
- **Clean room.** The source Fabric jar is a cracked copy of a paid mod, license All Rights Reserved. Never commit, copy, decompile into the repo, or port its code, audio, textures or binaries. Document observable behavior only. Use only audio the owner has rights to, or CC0.
- **Exact pins, never mixed.** Nightly 2026-12-13, game commit `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`, SDK `sdk-7ec3f5b46c2cd06bff377e8080bffef3e7edff19`, horizon-mixins `e59da9094f0c2fdda6c627fe9eff22dec6a906f0` (read from `mixins_tool::REV` in `crates/horizon-mod-package/src/mixins_tool.rs` at that commit).
- **No guessed API symbols.** Cite the exact declaration at the pinned commit for every hook or host call.
- Keep game-facing code in a thin adapter; keep logic in `src/core` (SDK-free, tested in CI).
- Update `docs/FEATURE_MATRIX.md` and `docs/SESSION_STATE.md` with every feature change. Do not mark Implemented without tests, or Verified without an in-game run.

## Where things are
- Repo: `Katsuraz/Soundify-Horizon-Rust` (private). `main` is the owner's skeleton. **Open branch `sound-play-adapter`** holds the active work; no PR opened yet. The current source includes live JSON config and named profiles. `main` remains untouched. CI passed on it, but CI tests only `src/core`.
- `src/core` plus `src/config.rs`, `src/mixer.rs`, `src/playback.rs`, `src/reverb.rs`: pure Rust. GitHub Actions run `50067297998` passed formatting and all pure-core tests after named-profile support.
- `src/lib.rs`: native entrypoint. Has the `play_sound` adapter, client config registration/load/reload, selected-profile mixer and a debug-only 440 Hz diagnostic tone.
- Official game source (read-only reference): `horizon-rust/horizon`, tag `nightly-source/2026-12-13-7ec3f5b`. Hooks live in `crates/horizon-mod-vocab/src/hooks/`, host methods in `crates/horizon-mod-vocab/src/host/`, the modding book in `docs/modding/src/`.

## Horizon facts that matter
- Native mods are Rust source packed into one `.hmod`; the launcher compiles it on the player's machine against the pinned game. Build: `cargo horizon-mod check`, then `cargo horizon-mod build`. Install into an instance: `horizon-launcher native-build . --instance <name> --trust-native-code`.
- Java and Fabric mods do not run on Horizon. The old mixin-bundle model, `.hnmod`, `horizon-native.json` and `native-hooks.json` are retired in official main.
- `play_sound` (`PlaySoundEvent`, `hooks/sound_events.rs`) is the key hook. It runs for every client sound, before the engine's checks. Edit `sound: &mut Option<SoundPlay>`: identifier, source, volume, pitch, position, looping, delay, attenuation, relative; set `None` to cancel. A new identifier is resolved again. Siblings: `play_sound_source`, `play_streaming_source`.
- Loop-context hooks take `&self, context: &dyn LoopContext`, then **one `&mut XxxEvent` struct** (not flat parameters). Read the event's fields from the game's own tests and `hooks.rs` for that hook; do not infer them from the internal `native_*` targets.
- Other useful hooks for later: `entity_footstep`, `living_jump`, `player_arm_swing`, `container_opened`, `container_click`, `toast_add`, `screen_opening`, `music`, `music_layers`. Host calls: `play_local_sound`, `play_local_pcm`, `sound_source_pause`, `sound_source_stop`.
- No arbitrary DSP or reverb hook exists; the reverb rows stay Blocked.

## Status and unknowns
- **First launcher build (Nightly `7ec3f5b`, Rust 1.99.1) failed with E0050**: my guessed `play_sound` signature had 6 parameters; the trait has 3. Fixed to `fn play_sound(&self, &dyn LoopContext, &mut PlaySoundEvent<'_>)`. The fixed code has **not been rebuilt yet**; the only SDK-level proof so far is that the core crate and the rest of `lib.rs` reached the compiler. Expect further compile errors until a build passes, and fix each from the compiler text only.
- Manifest `capabilities = ["registries"]` is the only documented value; an old note says the hook bundle needs a "hooks" capability. Unconfirmed; check the compiler or launcher message.
- Nothing has run in-game.

## Next steps, in order
1. Rebuild in the launcher (Mods page, Build, or `horizon-launcher native-build`). The build log is `native/build.log` under the launcher's data folder (Windows: `%APPDATA%\horizon-launcher`). Fix any compile error from the exact compiler text.
2. Open a PR from `sound-play-adapter` into `main` once it builds.
3. Add config: profiles, validation and persistence (`MixerRules` already has `validate`). Replace `rules()` in `src/lib.rs`, which currently returns no-op defaults.
4. Map sound events to feature families (footsteps, combat, GUI, inventory, movement, effects) and fill `docs/FEATURE_MATRIX.md`. Start from vanilla identifiers; do not copy the source mod's tables.
5. Add a runtime smoke test on Nightly `7ec3f5b`; record it before promoting any row to Verified.
6. Recheck the release index (https://playhorizon.dev/releases) before moving any pin.

## Environment notes
- Pushes to `horizon-rust/horizon` are not possible from the authoring sessions; read-only reference only.
- Do not commit `target/`, `src/core/target/` or `src/core/Cargo.lock` by accident: `.gitignore` only ignores a top-level `/target`.
- Commits and PRs made by Claude end with the attribution lines the session provides.
