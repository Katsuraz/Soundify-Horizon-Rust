# Soundify Horizon Rust

A clean-room, behavior-level Rust port of Soundify for Horizon's native mod API.

> **Status: native mod skeleton + tested pure-Rust audio core.** This is not yet a complete Soundify replacement. The first native slice is a debug-only PCM diagnostic tone; the full sound behavior is still being mapped and implemented.

## Target
- Game: Minecraft 26.3
- Horizon Nightly: 2026-12-13
- Game source commit: `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`
- Exact-build Mod SDK: `sdk-7ec3f5b46c2cd06bff377e8080bffef3e7edff19`
- Pinned horizon-mixins tool source: `e59da9094f0c2fdda6c627fe9eff22dec6a906f0`

The launcher app version is separate from the game Nightly. Recheck the official release index before changing any pins.

## Clean-room boundary
The supplied Fabric archive is marked All Rights Reserved. This project may document observable behavior, metadata, and independently derived feature requirements. It must not commit the original archive, extracted audio/assets, decompiled Java source, or bundled third-party binaries. Rust implementation is independently authored against Horizon's public native API.

## What is in the repo
- `horizon-mod.toml`: native Horizon package and exact Nightly pins.
- `src/lib.rs`: native mod entrypoint using `mod_api::Hooks`.
- `src/core/`: pure Rust audio domain crate, testable without the game SDK.
- `docs/CONFIGURATION.md`: sound rule JSON format and live reload behavior.
- `docs/reverse-engineering/`: source inventory and high-level behavior notes.
- `docs/HORIZON_API_MAP.md`: verified audio API declarations and limitations.
- `agents/` and `AGENTS.md`: specialized agent roles and workflow.

## Source profile
- Fabric mod id/version: `soundify-reborn` / `1.4.1`
- Minecraft target: `~26.3`; Java requirement: `>=25`
- Client entrypoint: `com.soundify.client.SoundifyClient`
- Client Mixin config: `soundify-reborn.client.mixins.json`
- 379 classes, 108 declared client Mixins, 978 sound resource files.

Counts describe the inspected archive; proprietary assets and source are not included.

## Build
The Horizon launcher supplies the pinned SDK and compiler. From this project folder, use:
```sh
cargo horizon-mod check
cargo horizon-mod build
```
This creates `target/horizon-mod/soundify_horizon_rust.hmod`. To build/install the native code into an instance:
```sh
horizon-launcher native-build . --instance <instance> --trust-native-code
```
Native mods run with the user's rights and require explicit native-code trust. See [native build notes](docs/NATIVE_MOD_SETUP.md).

The pure core can be tested independently:
```sh
cargo test --manifest-path src/core/Cargo.toml
```

## Development order
1. Prove the native package loads on the exact pinned Nightly.
2. Complete the `play_sound` event adapter and config model.
3. Finish named profiles and a player-facing configuration UI.
4. Implement resource-backed and custom PCM playback.
5. Map remaining feature families; mark unsupported DSP/reverb honestly.

See [PROJECT_STATE](docs/PROJECT_STATE.md), [BUILD_PLAN](docs/BUILD_PLAN.md), [FEATURE_MATRIX](docs/FEATURE_MATRIX.md), and [HORIZON_API_MAP](docs/HORIZON_API_MAP.md).
