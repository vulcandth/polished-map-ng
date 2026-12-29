"""Test Flatpak package preparation on any host without network access."""

import json
from pathlib import Path
import tempfile
import unittest

from flatpak_bundle import RUNTIME, stage
from package_files import APP_ID, COMMAND


class FlatpakTests(unittest.TestCase):
    def test_stage_keeps_desktop_identity_sources_and_license_material(self):
        with tempfile.TemporaryDirectory() as temp:
            package = Path(temp) / COMMAND
            package.mkdir()
            info = {"profile": "ng", "target": "x86_64-unknown-linux-gnu"}
            (package / "BUILD-INFO.json").write_text(json.dumps(info), encoding="utf-8")
            (package / f"{APP_ID}.desktop").write_text(
                f"[Desktop Entry]\nIcon={APP_ID}\nExec={COMMAND} %f\n", encoding="utf-8")
            for name in [COMMAND, "polished-map", f"{APP_ID}.png", "NOTICE.md",
                         "REBUILD.md", "LICENSES/dependency-inventory.json"]:
                (package / name).parent.mkdir(exist_ok=True)
                (package / name).write_bytes(name.encode("utf-8"))
            build = Path(temp) / "build"
            stage(package, build)
            files = build / "files"
            self.assertIn(f"org.freedesktop.Platform/x86_64/{RUNTIME}",
                          (build / "metadata").read_text(encoding="utf-8"))
            desktop = files / "share/applications" / f"{APP_ID}.desktop"
            self.assertIn(f"Icon={APP_ID}", desktop.read_text(encoding="utf-8"))
            icon = files / "share/icons/hicolor/256x256/apps" / f"{APP_ID}.png"
            self.assertEqual(icon.read_bytes(), (package / f"{APP_ID}.png").read_bytes())
            for name in [COMMAND, "polished-map"]:
                self.assertEqual((files / "bin" / name).read_bytes(), (package / name).read_bytes())
            for name in ["NOTICE.md", "REBUILD.md", "LICENSES/dependency-inventory.json"]:
                self.assertEqual((files / "share/doc" / COMMAND / name).read_bytes(),
                                 (package / name).read_bytes())
            info["profile"] = "master"
            (package / "BUILD-INFO.json").write_text(json.dumps(info), encoding="utf-8")
            with self.assertRaises(ValueError):
                stage(package, Path(temp) / "other")
