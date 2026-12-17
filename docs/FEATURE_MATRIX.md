# Feature matrix

Status values: **Unmapped**, **Investigating**, **Mapped**, **Implemented**, **Verified**, **Blocked**.

| Feature family | Source evidence | Horizon mapping | Status |
|---|---|---|---|
| Custom PCM playback | SoundPlayback helpers and custom samples | `ClientHost::play_local_pcm`; signed 16-bit interleaved PCM, mono/stereo, 8–192 kHz, returns `SoundRef` | Mapped |
| Existing sound-event playback | SoundPlayback helpers | `ClientHost::play_local_sound(&SoundPlay, after)` | Mapped |
| Per-sound volume/pitch | Config stores volume/pitch; playback pitch policy | `play_sound` adapter applies source gain and identifier-fragment multipliers; on live refresh it recalculates from `event.original` so gains do not compound. Pinned-SDK rebuild and runtime verification pending | Mapped |

| Sound cancellation | Mixins alter sound start paths | `play_sound` adapter supports fragment-based suppression by setting `event.sound = None`; default rules are no-op until config is connected | Mapped |
| Sound replacement | Config contains replacement mappings | The `play_sound` hook (`PlaySoundEvent`, `hooks/sound_events.rs` at `7ec3f5b`) lets a mod edit `sound.identifier` on starts; a new identifier is resolved again with its own weighted pick. Pure policy: `MixerRules::replacements`. Adapter exists; pinned-SDK rebuild and runtime verification pending | Mapped |
| Positional/entity/player playback | Playback helper variants | `SoundPlay::at`, `SoundPlay::ui`, and `SoundRef::set_position` provide local positional/relative playback | Mapped |
| Delayed playback/stop instance | Playback helper variants | `play_local_sound`/PCM queue delay and `SoundRef` lifecycle controls | Mapped |
| Source pause/stop | Config includes source behavior | `sound_source_pause`, `sound_source_stop` | Mapped |
| Air/water reverb | ReverbSettings | No arbitrary per-source DSP/reverb hook documented; sound-play hook explicitly supplies no reverb/DSP | Blocked |
| Material reflection/absorption | ReverbSettings | No audio DSP hook or world/acoustics context inside `sound_play`; investigate custom-PCM-only processing as limited fallback | Blocked |
| Footsteps/block sounds | Source class and mixin inventory | Can observe/cancel/edit sound starts; event-to-feature mapping still required | Investigating |
| Combat/projectile | Source class and mixin inventory | Can observe/cancel/edit sound starts; event-to-feature mapping still required | Investigating |
| Inventory/crafting/GUI | Source class and mixin inventory | `play_local_sound` and `sound_play` hook; event mapping still required | Investigating |
| Movement/equipment | Source class and mixin inventory | `sound_play` hook and client hooks; event mapping still required | Investigating |
| Profiles/config UI/keybind | Source config/client entrypoint | Keybind/options-page hooks and config files exist; exact integration still pending | Investigating |
| Network/chat/BedWars | Source class and mixin inventory | Not yet mapped | Unmapped |

Do not promote a row to Implemented until code and tests exist. Do not promote to Verified without a pinned-Nightly runtime test.
