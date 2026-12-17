# Bytecode observations

These are high-level observations from inspection, not source code to port.

- `SoundifyClient` implements Fabric's client initializer, registers a config key mapping, delegates startup initialization, and opens a custom config screen.
- `SoundPlayback` centralizes playback helpers for coordinates, entities, players, UI, direct instances, delayed instances, and stopping instances. Playback paths accept a pitch policy.
- `ReverbSettings` has separate air and water profiles, material reflection/absorption values, quality, environmental/material influence, and transition duration. Observed bounds: transition duration 0.05–3.0 seconds; influence 0–1.
- `SoundifyConfig` includes replacements, per-sound volumes, pitch ranges, custom sound folders/trims, active profile, language, resource-pack priority, GUI scaling, underwater audio, killstreak, swing cooldown, crafting sound toggle, and join-suggestion state.

The observations guide independent requirements only. Do not copy or translate implementation details from bytecode.
