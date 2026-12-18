# Feature matrix

Status values: **Unmapped**, **Investigating**, **Mapped**, **Implemented**, **Verified**, **Blocked**.

| Feature family | Source evidence | Horizon mapping | Status |
|---|---|---|---|
| Custom PCM playback | Playback helper behavior | `ClientHost::play_local_pcm`; signed 16-bit interleaved PCM, mono/stereo, supported sample rates. Diagnostic tone is present but user could not confirm hearing it | Mapped |\n| Original Soundify sound assets | Soundify resource namespace and custom event families observed in prior runtime log | Horizon external-JAR asset layer limited to `assets/soundify-reborn`; local importer validates `sounds.json` and referenced OGG files before staging | Mapped (archive staging and playback pending) |
| Existing sound-event playback | Playback helper behavior | `ClientHost::play_local_sound(&SoundPlay, after)` | Mapped |
| Per-sound volume/pitch | Configurable source and identifier rules | Source gain/volume adjustment through live JSON config confirmed in Horizon; pitch-specific rule still needs its own targeted test | Verified (volume) |
| Sound cancellation | Sound suppression behavior | Specific sound muting through live JSON config confirmed in Horizon | Verified |
| Config reload | Persistent client config | Saving config changes applies without restarting Minecraft, confirmed in Horizon | Verified |
| Sound replacement | Sound identifier replacement behavior | Exact identifier replacements apply on starts; targeted runtime test pending | Implemented |
| Named profiles | Profile config behavior | Up to 16 profiles and active-profile selection in JSON; runtime profile switching not individually confirmed | Implemented |
| Positional/entity/player playback | Positional playback behavior | `SoundPlay::at`, `SoundPlay::ui`, and `SoundRef::set_position` provide local positional/relative playback | Mapped |
| Delayed playback/stop instance | Delayed playback behavior | `play_local_sound`/PCM queue delay and `SoundRef` lifecycle controls | Mapped |
| Source pause/stop | Source behavior | `sound_source_pause`, `sound_source_stop` | Mapped |
| Air/water reverb | Environmental audio behavior | No arbitrary per-source DSP/reverb hook documented; sound-play hook explicitly supplies no reverb/DSP | Blocked |
| Material reflection/absorption | Environmental acoustics behavior | No audio DSP hook or world/acoustics context inside `sound_play`; investigate custom-PCM-only processing as limited fallback | Blocked |
| Footsteps/block sounds | Footstep and block behavior | Can observe/cancel/edit sound starts; event-to-feature mapping still required Example profile `soft_footsteps` (config-examples/sounds.example.json) with unit tests; not runtime-tested. | Implemented |
| Combat/projectile | Combat and projectile behavior | Can observe/cancel/edit sound starts; event-to-feature mapping still required Example profile `combat_focus` with unit tests; not runtime-tested. | Implemented |
| Inventory/crafting/GUI | Interface sound behavior | `play_local_sound` and `play_sound` hook; event mapping still required Example profile `quiet_menus` (UI source and toast) with unit tests; not runtime-tested. | Implemented |
| Movement/equipment | Movement/equipment sound behavior | `play_sound` hook and client hooks; event mapping still required | Investigating |
| Profiles/config UI/keybind | Config/profile behavior | Client JSON config, hot reload, up to 16 named profiles, file-based active-profile selection implemented; in-game editor and keybinds remain pending | Implemented |
| Network/chat/BedWars | Network-driven sound behavior | Not yet mapped | Unmapped |

The user-confirmed runtime tests cover volume adjustment, specific sound muting, config reload without restart, normal audio continuity, and basic stability. They do not verify pitch, exact replacement, profile switching, custom PCM audibility, or full Soundify parity.
