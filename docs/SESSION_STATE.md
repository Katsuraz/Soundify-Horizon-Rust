# Session state

**New AI: read [HANDOFF.md](HANDOFF.md) first.**

## 2026-12-18 (replacement preflight safety)
- Updated `tools/prepare_soundify_assets.py` to validate every configured replacement destination against the actual `assets/soundify-reborn/sounds.json` event keys before invoking `cargo horizon-mod use-jar`.
- Rejects malformed entries and duplicate vanilla source IDs; a mismatch stops staging with a clear error. This is a fail-closed staging-time guard, not a runtime fallback.
- Inspected the pinned public Horizon mod API and confirmed the loaded sound-event registry is not exposed to this hook for a runtime `exists` query. Do not invent a host call or claim runtime fallback until the SDK exposes one.
- Commit: `95233e273e005b5c148d13ff60a3324e3fa20762`.

## 2026-12-18 (Soundify archive inventory and first mapping batch)
- Inspected the user-supplied `Soundify [26.3+1.2].jar` (mod ID `soundify-reborn`, version `1.4.1`).
- Parsed 332 sound events, 1,006 sound references, 952 unique file references, 20 event-type references, and 975 OGG files. All 952 unique Soundify file references resolve; 23 OGG files are unreferenced.
- Found 39 explicit `vanilla` metadata entries. Thirteen are unambiguous one-to-one mappings; ten vanilla identifiers have multiple candidate Soundify events and are intentionally excluded from automatic replacement.
- Added `assets/mappings/soundify_vanilla_mapping_audit.json` and opt-in `config/soundify_replacements.json`. The replacement batch is not enabled by default because the external JAR layer has not yet been staged and resource-presence fallback is not implemented.
- No original JAR or audio bytes were committed. Commit: `526828b02614a425ef597947544e59bf2028bf93` (audit) and `9bf18a64951fabe7a37caa3956d07807e9947a8a` (starter config).

## 2026-12-17 (Soundify asset-layer research and importer)
- Verified the pinned Horizon resource path: native mod assets share the content reader; sounds.json is merged; the audio backend resolves asset paths and decodes Ogg/Vorbis.
- Verified native mods can reference external Java JAR asset layers with cargo horizon-mod use-jar and restrict them to assets/soundify-reborn. The JAR is staged in the local Horizon home and is not packed into the .hmod.
- Added tools/prepare_soundify_assets.py to validate the Soundify mod ID, sounds.json, OGG inventory and referenced files before staging. Added docs/SOUND_ASSET_PIPELINE.md.
- Observed custom event namespace soundify-reborn:custom_replacement_events in the user's earlier runtime log. Exact vanilla-to-Soundify mappings are not yet authored; prior log also contained missing-file warnings.
- Not yet run against the original archive; no original Soundify audio has been loaded or heard in Horizon.

## 2026-12-17 (native build, Horizon smoke test, and mixer runtime tests)
- Fixed a Rust borrow conflict in `src/lib.rs` by copying selected sound baseline fields before mutating the event. Fix commit: `f86a7debeaaab2bddb3e52f0ef121e1a6f4ee2d6`.
- GitHub Actions run [50069335425](https://github.com/Katsuraz/Soundify-Horizon-Rust/actions/runs/50069335425) passed both pure-core tests and native package. The native job ran `cargo horizon-mod check` and `cargo horizon-mod build` against pinned game/SDK commit `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`.
- Uploaded artifact `soundify-horizon-rust-hmod` (artifact ID `17123193826`); artifact ZIP SHA-256: `f2876326e95ada0be14ca82036236652db2d5d86c188326db0eadc0570757ac2`.
- User installed the .hmod in Horizon. Confirmed it appears in the mod list, normal Minecraft audio works, and the game remains stable.
- User then confirmed the actual configured mixer test works: volume adjustment, muting a specific sound, and applying config changes without restarting. Mark these behaviors runtime-verified.
- Diagnostic PCM tone remains unconfirmed. Identifier replacement, pitch-specific rule, named-profile switching, and loop behavior have not been individually confirmed in-game.
- The .hmod is a source/metadata package that Horizon compiles on the user's machine, not a precompiled native executable.
- Horizon SDK reported 65 API items used and portable Nightly compatibility while those API items remain unchanged.

## Implementation
- Pure core: playback models, reverb interpolation model, mixer decisions and validation, JSON config parsing, and up to 16 named profiles. Legacy single-profile JSON remains compatible.
- Native adapter: client config registration/load/reload; selected profile applies to `play_sound`; source gain, identifier-fragment loudness/pitch, mute fragments, and start-time identifier replacement.
- `play_sound` live refresh calculations use the original baseline to prevent compounding. Identifier replacement is start-only.
- Debug builds attempt one short generated PCM diagnostic tone on first client tick.
- In-game profile editor/selector, archive-specific Soundify event mappings, custom asset runtime playback, broader feature-family mappings, and DSP/reverb are not complete. The external-JAR asset pipeline is implemented as a local staging helper; original assets have not yet been staged or heard in-game. Arbitrary per-source DSP/reverb is currently blocked by the documented Horizon API.

## Active branch and pins
- Repository: `Katsuraz/Soundify-Horizon-Rust`
- Active branch: `sound-play-adapter`; keep `main` untouched.
- Game/Horizon commit: `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`
- horizon-mixins source pin: `e59da9094f0c2fdda6c627fe9eff22dec6a906f0`

## Next work
1. Map vanilla sound identifiers into feature families using behavior-level research only; do not copy proprietary source tables.
2. Add targeted tests for each family/rule and document exact config examples.
3. Stage the original archive as a local external asset layer on the user's PC; the importer now preflights all 13 opt-in targets against that archive before staging. Keep replacements opt-in until they are runtime-tested. Add true runtime fallback only if a mod-facing sound-registry lookup becomes available.
4. Runtime-test identifier replacement, pitch rules, profile switching, and looping behavior.
5. Inspect exact settings/UI APIs before implementing an in-game profile selector/editor.

## Resume checklist
- Start on `sound-play-adapter`, never assume `main` contains this work.
- Read `AGENTS.md`, `docs/LICENSING_AND_CLEAN_ROOM.md`, this file, and `docs/HANDOFF.md`.
- Do not mark a feature Verified without a targeted in-game test.
- Keep original Soundify JAR/source/assets out of the repository.


## 2026-12-18 (replacement config hardening)
- Verified CI run `50240759186`: both `pure-core` and `native-package` passed, including importer syntax, four Python preflight tests, Horizon SDK check, native build, and .hmod upload.
- Hardened Rust config parsing to reject empty replacement identifiers and duplicate vanilla source IDs. This prevents ambiguous first-match behavior if a user edits the config manually.
- Added parser regression cases for duplicate and empty sources.
- Commit: `df73dda005cd60351bf74da2d6332e8f3e9a9115`.
- Next: wait for CI on this commit; then audit the current 13 mappings for semantic correctness before expanding footsteps/combat groups. Do not activate replacements by default before local asset staging and runtime audio verification.


## 2026-12-18 (CI verification and mapping evidence clarification)
- Latest workflow run [50244778049](https://github.com/Katsuraz/Soundify-Horizon-Rust/actions/runs/50244778049) passed both `pure-core` and `native-package`; importer syntax, preflight tests, Rust formatting/core tests, pinned Horizon SDK check, native package build, and `.hmod` artifact upload all passed.
- Clarified that the 13 one-to-one replacement pairs come from explicit source-archive `vanilla` metadata. That is evidence of the archive author's intended association, not independent acoustic verification. The pairs remain opt-in until heard in-game.
- Corrected the audit document path to `config/soundify_vanilla_mapping_audit.json`.
- No runtime sound replacement or original Soundify asset playback has yet been confirmed.


## 2026-12-18 (shipped replacement batch regression test)
- Added a regression test that loads the repository's actual `config/soundify_replacements.json` and validates all 13 destinations against a fixture Soundify `sounds.json` registry.
- The test fails if a future mapping points to an event absent from the expected registry fixture or if the batch count changes unexpectedly. Existing fail-closed tests remain in place.
- This is config/registry consistency coverage only; it does not prove the real archive's acoustic correctness or runtime playback.
- Commit: `6fadd5982573340938d923c878c78f2e04c318e6`. CI pending.
