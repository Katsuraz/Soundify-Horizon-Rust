# Feature matrix

Status values: **Unmapped**, **Investigating**, **Mapped**, **Implemented**, **Verified**, **Blocked**.

| Feature family | Source evidence | Horizon mapping | Status |
|---|---|---|---|
| Custom sound playback | SoundPlayback helper family | Requires verified client audio API | Investigating |
| Sound replacement | Config contains replacements | Resource/audio hook unknown | Unmapped |
| Per-sound volume | Config contains per-sound volume | Audio gain hook unknown | Unmapped |
| Pitch ranges/policies | Playback helpers accept pitch policy; config ranges | Playback API unknown | Investigating |
| Positional/entity/player playback | Playback helper variants | Spatial playback API unknown | Unmapped |
| Delayed playback/stop instance | Playback helper variants | Instance lifecycle API unknown | Unmapped |
| Air/water reverb profiles | ReverbSettings | Filter/effect API unknown | Investigating |
| Material reflection/absorption | ReverbSettings | World/material query API unknown | Unmapped |
| Footsteps/block sounds | Source class and mixin inventory | Exact hooks pending | Unmapped |
| Combat/projectile | Source class and mixin inventory | Exact hooks pending | Unmapped |
| Inventory/crafting/GUI | Source class and mixin inventory | Exact hooks pending | Unmapped |
| Movement/equipment | Source class and mixin inventory | Exact hooks pending | Unmapped |
| Profiles/config UI/keybind | Soundify client startup/config entrypoint | UI/config API unknown | Unmapped |
| Network/chat/BedWars | Source class and mixin inventory | Server/client boundary pending | Unmapped |

Do not promote a row to Mapped until the exact Horizon SDK symbol and signature are recorded in `HORIZON_API_MAP.md`. Do not promote to Verified without an in-game test.
