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
- First build on the launcher (Nightly `7ec3f5b`, Rust 1.99.1) rejected my guessed 6-parameter signature (E0050). The real trait method is `fn play_sound(&self, &dyn LoopContext, &mut PlaySoundEvent<'_>)`; the adapter now uses it, with fields read from the game's own tests. Not yet rebuilt after this fix.

## 2026-12-17 (adapter review and refresh fix)
- Reviewed the official pinned implementation at `horizon-client-render/src/sound_engine/hooks.rs` and the public hook contract at `horizon-mod-vocab/src/hooks/sound_events.rs`.
- Confirmed `starting=true` means a new start or loop replay; `starting=false` means a live channel refresh. During a live refresh, Horizon rebuilds `event.original` from the instance's base settings but seeds `event.sound` from cached prior edits.
- Fixed `src/lib.rs`: starts use the current `event.sound` so earlier listeners' edits are respected; live refreshes calculate multipliers from `event.original`, preventing source gain and pitch multipliers from compounding on every tick. Identifier replacement is applied only on starts; `Drop` still cancels a start or stops a live channel.
- Added a pure-core regression test proving repeated decisions from the same unedited baseline are stable.
- Follow-up guard: when a live refresh only matches a start-time identifier replacement, the adapter leaves the existing live volume/pitch untouched instead of overwriting another listener's live edit.
- Config API research: verified exact `register_configs`, `config_loading` and `config_reloading` signatures and `ConfigFile` event fields against the pinned Horizon implementation. Client config files are loaded at startup and reloaded when edited; the per-mod `Host::config_files()` service has checked paths and atomic writes.
- Updated the feature matrix and build plan to reflect the adapter work.
- This environment has no Rust toolchain, so no local Cargo run was possible. GitHub Actions is the available pure-core verification path. The native SDK build and in-game test remain pending.

## 2026-12-17 (live JSON config)
- Added `src/config.rs` to parse and validate the mixer config independently of Horizon, using serde_json. Unknown fields/categories, malformed values, empty fragments and unsafe factors are rejected.
- Added parser tests for all rule types, defaults and invalid input; wired the parser into the pure-core crate.
- Registered `config/soundify_horizon_rust/sounds.json` as a client config. `config_loading` and `config_reloading` apply valid rules to a shared `RwLock<MixerRules>`; invalid reloads leave the last valid rules active.
- Added `docs/CONFIGURATION.md` with the JSON schema and example. Updated README, feature matrix and build plan.
- Bounded each rule family to 256 entries and each match/replacement string to 256 bytes so a local config cannot make the per-sound hook unbounded; added an oversized-input rejection test.
- GitHub Actions run `50066252098` passed formatting and all pure-core tests for the bounded parser after runner-side rustfmt; the normal strict-format workflow is being rechecked on the committed formatted source.
- CI is running for the new parser and adapter changes. No local Rust toolchain is available here; native SDK compile/package and in-game reload behavior remain unverified.
- Added validated named profiles: up to 16 profiles, with 1-32 character ASCII names and an `active_profile` selector. Existing single-profile JSON remains backward-compatible as the `default` profile.
- Updated the native adapter to use the selected profile immediately on config load/reload; changing `active_profile` and saving switches setups without restarting.
- Added parser tests for profile selection, legacy migration and invalid profile data. Updated configuration guide, README, build plan and feature matrix.
- GitHub Actions run `50067297998` passed strict formatting and all pure-core tests on the committed named-profile implementation. Temporary rustfmt diagnostic workflow steps were removed.
- In-game profile selector/editor, import/export UX and config error reporting are still pending.

## 2026-12-17 (native CI build pipeline)
- Added a separate GitHub Actions `native-package` job. It installs `cargo-horizon-mod` from the exact pinned Horizon source commit, installs the wasm check target, runs `cargo horizon-mod check`, then `cargo horizon-mod build`, and uploads the resulting `.hmod`.
- This uses Horizon's documented signed SDK fetch path instead of copying or trusting an arbitrary SDK archive. The pure-core job remains separate.
- Workflow run `50067968946`: pure-core job passed; native-package job was still installing the pinned builder at the last check. No native build result or `.hmod` artifact is confirmed yet.

## Resume checklist
1. Confirm CI passes for the latest branch head.
2. Rebuild on a Horizon-equipped machine with `cargo horizon-mod check` then `cargo horizon-mod build`.
3. Run `horizon-launcher native-build . --instance <instance> --trust-native-code`.
4. If compilation fails, use the exact SDK compiler error and pinned declarations; do not guess or retry blind.
5. Fix any CI or pinned-SDK errors from the new config hooks and serde_json parser.
6. Inspect exact pinned settings/UI APIs before adding an in-game profile selector/editor.
7. Runtime-test config load/reload, named profile switching, sound start, live volume/pitch refresh, cancellation, identifier replacement and looping on Nightly `7ec3f5b`.
