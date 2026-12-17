#!/usr/bin/env python3
"""Stage Soundify's original audio namespace as a local Horizon external-jar layer.

No proprietary bytes are copied into this repository or the .hmod. The launcher
keeps the referenced JAR in its local Horizon home and layers only
assets/soundify-reborn at runtime.
"""
from __future__ import annotations

import argparse
import json
import subprocess
import sys
import tempfile
import zipfile
from pathlib import Path


ASSET_PREFIX = "assets/soundify-reborn/"
SOUNDS_JSON = ASSET_PREFIX + "sounds.json"
TAKE = "assets/soundify-reborn"


def inspect_archive(path: Path) -> tuple[bool, str, int, int]:
    """Return (usable, reason, ogg_count, missing_sound_refs)."""
    try:
        with zipfile.ZipFile(path) as archive:
            names = set(archive.namelist())
            if SOUNDS_JSON not in names:
                return False, f"missing {SOUNDS_JSON}", 0, 0
            try:
                metadata = json.loads(archive.read("fabric.mod.json"))
            except (KeyError, UnicodeDecodeError, json.JSONDecodeError) as exc:
                return False, f"missing or invalid fabric.mod.json: {exc}", 0, 0
            if metadata.get("id") != "soundify-reborn":
                return False, "fabric.mod.json does not declare id soundify-reborn", 0, 0
            oggs = {n for n in names if n.startswith(ASSET_PREFIX + "sounds/") and n.lower().endswith(".ogg")}
            if not oggs:
                return False, "no OGG files under assets/soundify-reborn/sounds/", 0, 0
            try:
                sounds = json.loads(archive.read(SOUNDS_JSON))
            except (KeyError, UnicodeDecodeError, json.JSONDecodeError) as exc:
                return False, f"invalid sounds.json: {exc}", len(oggs), 0

            refs: set[str] = set()
            def visit(value: object) -> None:
                if isinstance(value, list):
                    for item in value:
                        visit(item)
                elif isinstance(value, dict):
                    sound_type = value.get("type", "file")
                    name = value.get("name")
                    if isinstance(name, str) and sound_type != "event":
                        refs.add(name)
                    # Do not treat metadata such as type, volume, pitch or stream
                    # as resource identifiers.
                    nested = value.get("sounds")
                    if nested is not None:
                        visit(nested)
                elif isinstance(value, str):
                    # Sound entries may be shorthand strings in a "sounds" array.
                    refs.add(value)

            if isinstance(sounds, dict):
                for event in sounds.values():
                    if isinstance(event, dict) and isinstance(event.get("sounds"), list):
                        visit(event["sounds"])

            missing = 0
            for ref in refs:
                namespace, sep, resource = ref.partition(":")
                if not sep:
                    namespace, resource = "soundify-reborn", ref
                if namespace != "soundify-reborn":
                    continue
                if not resource.lower().endswith(".ogg"):
                    resource += ".ogg"
                expected = ASSET_PREFIX + resource
                if expected not in names:
                    missing += 1
            return True, "sound namespace found", len(oggs), missing
    except (OSError, zipfile.BadZipFile) as exc:
        return False, f"not a readable JAR/ZIP: {exc}", 0, 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("archive", type=Path, help="Soundify JAR, or ZIP containing the original JAR")
    parser.add_argument("--allow-missing", action="store_true", help="stage even if sounds.json references missing OGG files")
    args = parser.parse_args()

    source = args.archive.expanduser().resolve()
    if not source.is_file():
        parser.error(f"file not found: {source}")

    usable, reason, ogg_count, missing = inspect_archive(source)
    staged_jar = source
    temp = None

    if not usable:
        # The common download shape is a ZIP wrapper containing the actual JAR.
        try:
            outer = zipfile.ZipFile(source)
            candidates = [n for n in outer.namelist() if n.lower().endswith(".jar")]
        except zipfile.BadZipFile:
            candidates = []

        found = None
        for candidate in candidates:
            with tempfile.NamedTemporaryFile(suffix=".jar", delete=False) as handle:
                temp_path = Path(handle.name)
                with zipfile.ZipFile(source) as outer:
                    handle.write(outer.read(candidate))
            check = inspect_archive(temp_path)
            if check[0]:
                found = (temp_path, check)
                break
            temp_path.unlink(missing_ok=True)

        if found is None:
            print(f"Cannot prepare Soundify assets: {reason}", file=sys.stderr)
            if candidates:
                print("The ZIP contains JAR files, but none contains the expected Soundify sound namespace.", file=sys.stderr)
            return 2
        staged_jar, (usable, reason, ogg_count, missing) = found
        temp = staged_jar

    if missing and not args.allow_missing:
        print(f"Found {ogg_count} Soundify OGG files, but sounds.json references {missing} missing file(s).", file=sys.stderr)
        print("Fix/use a complete authorized asset archive, or rerun with --allow-missing for diagnosis only.", file=sys.stderr)
        if temp:
            temp.unlink(missing_ok=True)
        return 3

    print(f"Validated {ogg_count} OGG files in {staged_jar.name}.")
    if missing:
        print(f"Warning: {missing} referenced OGG file(s) are absent.")

    root = Path(__file__).resolve().parents[1]
    command = ["cargo", "horizon-mod", "use-jar", str(staged_jar), "--take", TAKE]
    try:
        subprocess.run(command, cwd=root, check=True)
    except FileNotFoundError:
        print("cargo was not found. Install Rust and cargo-horizon-mod, then rerun this script.", file=sys.stderr)
        return 4
    except subprocess.CalledProcessError as exc:
        print(f"cargo horizon-mod use-jar failed with exit code {exc.returncode}.", file=sys.stderr)
        return exc.returncode or 5
    finally:
        if temp:
            temp.unlink(missing_ok=True)

    print("Done. The manifest now references the local original JAR as an external asset layer.")
    print("The JAR bytes are staged in the Horizon home; they are not copied into Git or the .hmod.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
