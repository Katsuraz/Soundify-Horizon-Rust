# Project state

Updated: 2026-12-17

## Goal
Create an independently authored Rust native mod for Horizon that reproduces Soundify's user-visible sound behavior where the Horizon API permits.

## Current phase
**Phase 0: repository and source inventory.** No Horizon native package exists yet. No ABI or hook availability has been asserted.

## Source facts from inspected archive
- Mod id/version: `soundify-reborn` / `1.4.1`
- Target: Minecraft `~26.3`; Java `>=25`
- Fabric client entrypoint: `com.soundify.client.SoundifyClient`
- Client Mixin config: `soundify-reborn.client.mixins.json`
- 379 classes in `com/soundify/`; 108 client Mixins declared
- 978 sound resource files
- Audio, environmental, block/footstep, combat, UI, inventory/crafting, movement/equipment, profiles/configuration, and network-related feature families.

## Horizon target
- Nightly: `2026-12-13`
- Game source commit: `7ec3f5b`
- SDK label: `sdk-7ec3f5b46c2cd06bff377e8080bffef3e7edff19`
- Official release index: https://playhorizon.dev/releases

Recheck the release index before each new compatibility pin. The current official index may advance. Never mix an SDK from a different game commit.

## Current implementation
- Pure Rust domain crate skeleton: playback request, pitch/volume policy, reverb profile interpolation.
- No Horizon bindings, no native entrypoint, no mod manifest, no package output.

## Next action
Acquire and inspect the exact SDK manifest and API source for this Nightly. Extract the supported client audio hooks, event registration, config persistence, resource loading, and package build process. Record exact file paths and signatures in `docs/HORIZON_API_MAP.md` before writing adapter code.
