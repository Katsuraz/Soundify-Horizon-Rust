# Sound configuration

The native adapter registers one client config at:

`config/soundify_horizon_rust/sounds.json`

Horizon creates it with `{}` on first launch. Edit the JSON file and save it; Horizon's config reload hook applies a valid change without restarting the game. Invalid JSON, unknown keys, invalid categories or unsafe numeric values are rejected, and the last valid rules remain active.

## Named profiles

Keep several sound setups in one file and choose the active one with `active_profile`:

```json
{
  "active_profile": "cinematic",
  "profiles": {
    "cinematic": {
      "source_gain": { "music": 0.85, "blocks": 0.75 },
      "loudness": [{ "fragment": "entity.player.attack", "factor": 1.15 }]
    },
    "minimal": {
      "source_gain": { "music": 0.6, "ambient": 0.5 },
      "muted": ["minecraft:entity.bat.ambient"]
    },
    "vanilla": {}
  }
}
```

Change `active_profile` to `minimal` or `vanilla`, then save the file. Profile names may contain ASCII letters, numbers, underscores and hyphens, up to 32 characters. A file can contain up to 16 profiles. Profile switching is implemented in code; a dedicated in-game profile editor is not yet available, and profile switching still needs a targeted runtime test.

Existing single-profile JSON files remain supported and are treated as the `default` profile.

## Rule fields

```json
{
  "source_gain": { "blocks": 0.8, "hostile": 0.9, "ui": 0.7 },
  "muted": ["minecraft:entity.bat.ambient"],
  "loudness": [{ "fragment": "entity.player.attack", "factor": 1.2 }],
  "pitch": [{ "fragment": "block.note_block", "factor": 0.9 }],
  "replacements": [
    { "from": "minecraft:ui.button.click", "to": "soundify_horizon_rust:ui.click" }
  ]
}
```

All rule fields are optional. Omitted values keep their defaults.

## Source gain categories

`master`, `music`, `records`, `weather`, `blocks`, `hostile`, `neutral`, `players`, `ambient`, `voice`, `ui`.

## Rule behavior

- `source_gain`: multiplier by vanilla sound category.
- `muted`: identifier fragments to suppress.
- `loudness`: identifier fragments and positive volume multipliers.
- `pitch`: identifier fragments and positive pitch multipliers.
- `replacements`: exact sound identifier mappings. Replacement applies when a sound starts.

Matching for `muted`, `loudness` and `pitch` is case-sensitive substring matching. Multiple matching multipliers are multiplied together. Each rule list is limited to 256 entries and each match or replacement identifier to 256 bytes to keep the hot sound hook bounded. The adapter clamps volume to 0–2 and pitch to 0.5–2.

**Runtime-tested in Horizon:** volume adjustment, muting a specific sound, and config changes applying without restarting Minecraft. Exact replacement, pitch-specific rules, and profile switching still need targeted tests.

## Optional Soundify 1.4.1 event replacements

After staging the original archive as a local external asset layer using `tools/prepare_soundify_assets.py`, you can copy the `replacements` array from `config/soundify_replacements.json` into the active profile in `config/soundify_horizon_rust/sounds.json`.

This starter batch contains 13 one-to-one mappings explicitly declared by the supplied archive. It intentionally excludes ten vanilla identifiers that the archive maps to multiple Soundify events (for example, generic wood-step and explosion events). The current sound hook receives only the event identifier, so choosing among those variants without additional block/entity context would be unreliable.

Do not enable these replacements before the external JAR layer is installed. The config currently has no resource-presence fallback, so a missing target event may fail to play. The starter mapping is opt-in and is not enabled by the mod by default. See `assets/mappings/soundify_vanilla_mapping_audit.json` for the full candidate audit.
