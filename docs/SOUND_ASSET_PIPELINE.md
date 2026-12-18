# Sound asset pipeline

## Decision

Use Horizon's native resource-pack loader for Soundify's sound namespace. Do not copy the original audio files into this repository or the .hmod.

The pinned Horizon build supports an external Java-JAR asset layer:
- cargo horizon-mod use-jar <original.jar> --take assets/soundify-reborn
- The command records the JAR identity and SHA-512 in horizon-mod.toml.
- The JAR bytes are staged in the player's local Horizon home under jars/<sha512>.jar.
- Only passive assets/ and data/ files are layered; Java classes and the original mod's code do not run.
- The .hmod does not contain the external JAR bytes.

The importer is tools/prepare_soundify_assets.py. It accepts either the original JAR or a ZIP wrapper containing that JAR. Before staging, it checks:
1. fabric.mod.json declares soundify-reborn.
2. assets/soundify-reborn/sounds.json exists and parses.
3. At least one OGG exists under assets/soundify-reborn/sounds/.
4. Every referenced Soundify-namespace OGG in sounds.json exists, unless the diagnostic-only --allow-missing flag is used.

Run from the repository root on the PC that has the original archive:

~~~powershell
python tools/prepare_soundify_assets.py "C:\path\to\Soundify-original.jar"
~~~

If the download is a ZIP containing the JAR, pass the ZIP path instead. The script extracts only the matching JAR to a temporary file, calls cargo horizon-mod use-jar, and deletes the temporary copy. The CLI stages the hash-addressed JAR in the Horizon home.

## Verified Horizon behavior

At pinned game/SDK commit 7ec3f5b46c2cd06bff377e8080bffef3e7edff19:
- Native mod resources load through the same content reader as content mods.
- Asset paths use assets/<namespace>/....
- sounds.json files are merged by the resource-pack merger.
- The audio backend resolves sound files from assets/<namespace>/<path> and decodes Ogg/Vorbis.
- ClientHost::play_local_sound accepts a registered event ID from the resource set.
- The existing play_sound hook can replace a sound identifier on its start, so the mixer can route a vanilla event to a Soundify event once the exact mapping is established.

The user's earlier runtime log identifies Soundify's namespace and event family names, including:
- Namespace: soundify-reborn
- Custom event examples: soundify-reborn:custom_replacement_events/axe_impact, default_select, tab_click, concrete_walk, concrete_run, and leaves_through.

That log also contains missing-file warnings. It is diagnostic evidence only; it does not prove that every original OGG is present in the source archive or the installed resource layer. The importer checks the actual archive before staging.

## Remaining work

- [x] Inspect the supplied 1.4.1 archive's full sounds.json and OGG inventory: 332 event definitions, 975 OGG files, 1,006 sound references, 952 unique file references, 20 event-type references, zero missing Soundify OGG references, and 23 unreferenced OGG files.
- [x] Extract the archive's 39 explicit vanilla metadata mappings. Thirteen are one-to-one and ten source IDs are ambiguous because they point to multiple Soundify events.
- [x] Add the independent audit at `config/soundify_vanilla_mapping_audit.json` and the opt-in 13-entry config at `config/soundify_replacements.json`.
- [x] Add a fail-closed staging preflight: every configured replacement destination must be an event key in the supplied archive's `sounds.json`; duplicate vanilla source IDs are rejected before the external JAR is staged.
- [ ] Add runtime fallback only if a supported mod-facing resource/event lookup API becomes available. The pinned public mod API does not currently expose the loaded sound registry to this hook, so a runtime existence check cannot be honestly implemented here.
- [ ] Verify resource resolution and audible playback in Horizon.
- [ ] Runtime-test the opt-in replacement batch.
- Only mark custom asset playback Verified after the user hears the intended sound in-game.

## Clean-room and distribution boundary

The original archive is marked All Rights Reserved. Private repository visibility does not change that license. This pipeline keeps the original JAR outside Git and outside the .hmod, and uses it as a local asset source. Do not publish the JAR, extracted OGG files, or a derivative package containing them without the required permission. This note is an engineering boundary, not legal advice.


## Archive mapping audit (2026-12-18)

The user-supplied Soundify 1.4.1 archive was inspected locally. Its 332 sound-event definitions contain 39 entries with an explicit `vanilla` field. Thirteen vanilla identifiers are explicitly associated with exactly one Soundify event by the archive metadata and are listed in `config/soundify_replacements.json`. This is source-metadata evidence, not independent acoustic verification; the unusual-looking pairs must be heard and compared before being described as semantically correct. Ten identifiers map to multiple candidate events; these are deliberately excluded from the ready config and retained in the audit JSON for later context-aware work.

The archive contains 975 OGG files. Across all sound definitions there are 1,006 sound references: 952 unique file references and 20 references typed as event links. All 952 unique Soundify file references resolve to an OGG in the archive; 23 OGG files are not referenced by the parsed sound definitions. No original audio bytes were copied into the repository.

The replacement config is opt-in. The importer checks that every configured target is a registered event key in the supplied archive's `sounds.json`, and rejects duplicate source IDs before staging. This validates destination registration, not whether a source-to-target pair sounds correct. This prevents known-bad mappings from being activated against the wrong archive. It is a staging-time guard, not a runtime fallback: the pinned mod-facing API does not expose the loaded sound-event registry for an existence query. If runtime lookup becomes available in a later SDK, add a true per-start fallback there. The current hook only sees the sound identifier, so ambiguous source IDs cannot safely choose between block-specific variants.


## 2026-12-18 (shipped replacement batch regression test)
- Added a regression test that loads the repository's actual `config/soundify_replacements.json` and validates all 13 destinations against a fixture Soundify `sounds.json` registry.
- The test fails if a future mapping points to an event absent from the expected registry fixture or if the batch count changes unexpectedly. Existing fail-closed tests remain in place.
- This is config/registry consistency coverage only; it does not prove the real archive's acoustic correctness or runtime playback.
- Commit: `6fadd5982573340938d923c878c78f2e04c318e6`. CI pending.
