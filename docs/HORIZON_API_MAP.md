# Horizon API map

**No API claims have been verified yet.** This file is intentionally a gate against invented hook names.

Target:
- Game commit: `7ec3f5b`
- SDK: `sdk-7ec3f5b46c2cd06bff377e8080bffef3e7edff19`

For every API entry, record:
1. Exact SDK file path.
2. Exact exported symbol/type/function signature.
3. Whether it is client-only or available on dedicated server.
4. Thread/callback constraints.
5. Ownership and lifetime rules.
6. Minimum supported Nightly.
7. A minimal example compiled against this exact SDK.

## Required surfaces
- Native mod manifest and entrypoint.
- Client audio event registration and sound playback.
- Positional audio and listener state.
- Audio instance stop/update lifecycle.
- Filters/effects/reverb if exposed.
- Resource pack/resource lookup and sound replacement.
- Config file access and migration.
- Keybind and UI/settings registration.
- Logging and error reporting.
- Build/package tooling and Windows target.

## Verified entries
None yet.
