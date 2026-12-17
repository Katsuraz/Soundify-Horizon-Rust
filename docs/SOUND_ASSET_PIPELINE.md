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

- Inspect the validated archive's full sounds.json and audio file inventory.
- Build an independently authored mapping from vanilla event IDs to the Soundify custom event IDs.
- Add the first small replacement batch to the default profile and core tests.
- Verify resource resolution and audible playback in Horizon.
- Add fallback behavior so a missing imported asset leaves the vanilla event intact.
- Only mark custom asset playback Verified after the user hears the intended sound in-game.

## Clean-room and distribution boundary

The original archive is marked All Rights Reserved. Private repository visibility does not change that license. This pipeline keeps the original JAR outside Git and outside the .hmod, and uses it as a local asset source. Do not publish the JAR, extracted OGG files, or a derivative package containing them without the required permission. This note is an engineering boundary, not legal advice.
