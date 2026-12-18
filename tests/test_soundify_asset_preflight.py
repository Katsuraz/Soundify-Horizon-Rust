import importlib.util
import json
import tempfile
import unittest
import zipfile
from pathlib import Path


SCRIPT = Path(__file__).resolve().parents[1] / "tools" / "prepare_soundify_assets.py"
SPEC = importlib.util.spec_from_file_location("prepare_soundify_assets", SCRIPT)
MODULE = importlib.util.module_from_spec(SPEC)
assert SPEC and SPEC.loader
SPEC.loader.exec_module(MODULE)


class SoundifyPreflightTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.root = Path(self.temp.name)
        self.jar = self.root / "soundify.jar"
        with zipfile.ZipFile(self.jar, "w") as archive:
            archive.writestr("fabric.mod.json", json.dumps({"id": "soundify-reborn"}))
            archive.writestr("assets/soundify-reborn/sounds.json", json.dumps({
                "sand_fall": {"sounds": ["sounds/sand_fall"]}
            }))
            archive.writestr("assets/soundify-reborn/sounds/sand_fall.ogg", b"fake-ogg")

    def tearDown(self):
        self.temp.cleanup()

    def config(self, entries):
        path = self.root / "replacements.json"
        path.write_text(json.dumps({"replacements": entries}), encoding="utf-8")
        return path

    def test_valid_target_passes(self):
        ok, reason, count = MODULE.validate_replacement_config(
            self.jar, self.config([{"from": "minecraft:block.sand.fall",
                                    "to": "soundify-reborn:sand_fall"}]))
        self.assertTrue(ok, reason)
        self.assertEqual(count, 1)

    def test_missing_target_fails_closed(self):
        ok, reason, count = MODULE.validate_replacement_config(
            self.jar, self.config([{"from": "minecraft:block.sand.fall",
                                    "to": "soundify-reborn:not_registered"}]))
        self.assertFalse(ok)
        self.assertIn("not registered", reason)
        self.assertEqual(count, 0)

    def test_duplicate_vanilla_source_fails_closed(self):
        entry = {"from": "minecraft:block.sand.fall",
                 "to": "soundify-reborn:sand_fall"}
        ok, reason, count = MODULE.validate_replacement_config(
            self.jar, self.config([entry, entry]))
        self.assertFalse(ok)
        self.assertIn("duplicate", reason)
        self.assertEqual(count, 0)

    def test_malformed_entry_fails_closed(self):
        ok, reason, count = MODULE.validate_replacement_config(
            self.jar, self.config([{"from": "minecraft:block.sand.fall"}]))
        self.assertFalse(ok)
        self.assertIn("needs non-empty", reason)
        self.assertEqual(count, 0)


if __name__ == "__main__":
    unittest.main()
