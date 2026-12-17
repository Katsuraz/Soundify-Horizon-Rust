# Sound configuration

The native adapter registers one client config at:

`config/soundify_horizon_rust/sounds.json`

Horizon creates it with `{}` on first launch. Edit the JSON file and save it; Horizon's config reload hook applies a valid change without restarting the game. Invalid JSON, unknown keys, invalid categories or unsafe numeric values are rejected, and the last valid rules remain active.

## Example

```json
{
  "source_gain": {
    "blocks": 0.8,
    "hostile": 0.9,
    "ui": 0.7
  },
  "muted": [
    "minecraft:entity.bat.ambient"
  ],
  "loudness": [
    {
      "fragment": "entity.player.attack",
      "factor": 1.2
    }
  ],
  "pitch": [
    {
      "fragment": "block.note_block",
      "factor": 0.9
    }
  ],
  "replacements": [
    {
      "from": "minecraft:ui.button.click",
      "to": "soundify_horizon_rust:ui.click"
    }
  ]
}
```

All fields are optional. Omitted values keep their defaults.

## Source gain categories

`master`, `music`, `records`, `weather`, `blocks`, `hostile`, `neutral`, `players`, `ambient`, `voice`, `ui`.

## Rule behavior

- `source_gain`: multiplier by vanilla sound category.
- `muted`: identifier fragments to suppress.
- `loudness`: identifier fragments and positive volume multipliers.
- `pitch`: identifier fragments and positive pitch multipliers.
- `replacements`: exact sound identifier mappings. Replacement applies when a sound starts.

Matching for `muted`, `loudness` and `pitch` is case-sensitive substring matching. Multiple matching multipliers are multiplied together. Each rule list is limited to 256 entries and each match or replacement identifier to 256 bytes to keep the hot sound hook bounded. The adapter clamps volume to 0–2 and pitch to 0.5–2.

This is the first configuration slice, not the final profile editor. Named profiles, import/export, and an in-game configuration UI are still planned. The native SDK build and runtime reload test are also still pending.
