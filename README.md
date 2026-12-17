# Soundify Horizon Rust

A clean-room, behavior-level Rust port of Soundify for Horizon's native mod API.

> **Status: reverse-engineering and API-mapping phase.** This repository is not yet a working Soundify replacement. Do not install it as a mod until a release is explicitly marked playable.

## Target
- Game: Minecraft 26.3 as hosted by Horizon
- Horizon Nightly: `Nightly 2026-12-13`
- Game source commit: `7ec3f5b`
- Exact-build Mod SDK: `sdk-7ec3f5b46c2cd06bff377e8080bffef3e7edff19`
- Launcher app version is separate from the game Nightly and is not the compatibility pin.

The official release page is the source of truth. If a newer Nightly appears, update the pin only after obtaining its matching SDK manifest and verifying its asset checksums.

## Clean-room boundary
The supplied Fabric archive is marked All Rights Reserved. This project may document observable behavior, metadata, and independently derived feature requirements. It must not commit the original archive, extracted audio/assets, decompiled Java source, or bundled third-party binaries. Rust implementation must be independently authored against Horizon's public native API.

## Current known source profile
- Fabric mod id: `soundify-reborn`, version `1.4.1`
- Minecraft target: `~26.3`; Java requirement: `>=25`
- Client entrypoint: `com.soundify.client.SoundifyClient`
- Client Mixin configuration: `soundify-reborn.client.mixins.json`
- 379 classes under `com/soundify/`; 108 declared client Mixins
- 978 sound resource files and a sound catalog
- Major behavior areas include custom playback, replacement/volume/pitch, environmental audio and reverb, footsteps/blocks, combat/projectiles, inventory/crafting, GUI/input, movement/equipment, profiles and configuration.

Counts above describe the inspected archive, not files included in this repository.

## Build direction
1. Verify the exact Nightly SDK and extract its supported native-mod surface.
2. Map each source behavior to a supported Horizon hook; mark unsupported or uncertain items explicitly.
3. Build a small Rust native-mod skeleton and prove it loads before implementing features.
4. Implement audio primitives and configuration independently.
5. Add feature groups incrementally with tests and runtime smoke checks.

See [PROJECT_STATE](docs/PROJECT_STATE.md), [BUILD_PLAN](docs/BUILD_PLAN.md), [FEATURE_MATRIX](docs/FEATURE_MATRIX.md), and [AGENTS](AGENTS.md).

## Development
The build must fail closed if the SDK pin does not match the configured game commit. No guessed ABI, hook names, or package manifest fields are allowed. CI should verify formatting, tests, and SDK metadata before producing an artifact.
