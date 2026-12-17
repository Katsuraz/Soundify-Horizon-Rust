# Native mod setup

This repository follows Horizon's native .hmod source layout.

## Pinned build
- Horizon game commit: `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`
- horizon-mixins source commit: `e59da9094f0c2fdda6c627fe9eff22dec6a906f0`
- Game version: `26.3`

These are separate pins. The mixins pin is the exact `mixins_tool::REV` declared by the pinned Horizon source tree, not the latest mixins repository HEAD.

## Build commands
From the project root on a machine with the Horizon launcher and its `cargo horizon-mod` subcommand:

```sh
cargo horizon-mod check
cargo horizon-mod hooks play_sound
cargo horizon-mod build
```

The tool fetches the SDK into `.horizon/sdk/` when needed. The hooks command prints the exact pinned hook contract; the `play_sound` adapter is now implemented, but still needs a native SDK build and runtime test. The package output is:
`target/horizon-mod/soundify_horizon_rust.hmod`.

For a selected game instance, the launcher performs the native compilation against that instance's exact SDK:

```sh
horizon-launcher native-build . --instance <instance> --trust-native-code
```

Native code runs with the player's rights, outside a sandbox. Only trust and build this package if you are comfortable with the source and dependencies.

## Debug PCM smoke test
Debug builds play one 100 ms, 440 Hz sine tone on the first client tick through
`ClientHost::play_local_pcm`. It is generated in Rust and does not use any Soundify
asset. Release builds do not play the diagnostic tone.

The CI job tests `src/core` independently because the SDK is fetched by Horizon's
launcher tooling, not committed to this repository.
