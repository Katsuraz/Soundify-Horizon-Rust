# Feature matrix

Status values: **Unmapped**, **Investigating**, **Mapped**, **Implemented**, **Verified**, **Blocked**.

| Feature family | Source evidence | Horizon mapping | Status |
|---|---|---|---|
| Custom PCM playback | Playback helper behavior | `ClientHost::play_local_pcm`; signed 16-bit interleaved PCM, mono/stereo, supported sample rates. Diagnostic tone is present but user could not confirm hearing it | Mapped |
| Existing sound-event playback | Playback helper behavior | `ClientHost::play_local_sound(&SoundPlay, after)` | Mapped |
| Per-sound volume/pitch | Configurable source and identifier rules | `play_sound` adapter applies source gain and identifier-fragment multipliers from validated live JSON config; refresh uses `event.original` to avoid compounding. Native build and basic mod loading pass; configured rule not yet tested in-game | Implemented |
| Sound cancellation | Sound suppression behavior | `play_sound` adapter supports fragment-based suppression by setting `event.sound = None`; config connection implemented, targeted runtime test pending | Implemented |
| Sound replacement | Sound identifier replacement behavior | `play_sound` applies exact identifier replacements on starts from live JSON config; targeted runtime test pending | Implemented |
| Positional/entity/player playback | Positional playback behavior | `SoundPlay::at`, `SoundPlay::ui`, and `SoundRef::set_position` provide local positional/relative playback | Mapped |
| Delayed playback/stop instance | Delayed playback behavior | `play_local_sound`/PCM queue delay and `SoundRef` lifecycle controls | Mapped |
| Source pause/stop | Source behavior | `sound_source_pause`, `sound_source_stop` | Mapped |
| Air/water reverb | Environmental audio behavior | No arbitrary per-source DSP/reverb hook documented; sound-play hook explicitly supplies no reverb/DSP | Blocked |
| Material reflection/absorption | Environmental acoustics behavior | No audio DSP hook or world/acoustics context inside `sound_play`; investigate custom-PCM-only processing as limited fallback | Blocked |
| Footsteps/block sounds | Footstep and block behavior | Can observe/cancel/edit sound starts; event-to-feature mapping still required | Investigating |
| Combat/projectile | Combat and projectile behavior | Can observe/cancel/edit sound starts; event-to-feature mapping still required | Investigating |
| Inventory/crafting/GUI | Interface sound behavior | `play_local_sound` and `play_sound` hook; event mapping still required | Investigating |
| Movement/equipment | Movement/equipment sound behavior | `play_sound` hook and client hooks; event mapping still required | Investigating |
| Profiles/config UI/keybind | Config/profile behavior | Client JSON config, hot reload, up to 16 named profiles, file-based active-profile selection implemented; in-game editor and keybinds remain pending | Implemented |
| Network/chat/BedWars | Network-driven sound behavior | Not yet mapped | Unmapped |

The first in-game smoke test confirms that Horizon loads the mod, normal audio remains functional, and no crash was observed. It does not verify configured mixer behavior. Do not promote any feature row to **Verified** without a targeted in-game test.
