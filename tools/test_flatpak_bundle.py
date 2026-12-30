"""Test Flatpak package preparation on any host without network access."""

from dataclasses import asdict
import json
from pathlib import Path
import tarfile
import tempfile
import unittest
from unittest.mock import patch

from flatpak_bundle import RUNTIME, bundle, stage
from package_files import APP_ID, COMMAND, Build, write_checksum


class FlatpakTests(unittest.TestCase):
    def test_export_and_bundle_use_the_same_branch_as_the_linux_archive(self):
        for development in [False, True]:
            with self.subTest(development=development), tempfile.TemporaryDirectory() as tmp:
                directory = Path(tmp)
                release = Build("1.0.0", "a" * 40, 1001, development)
                info = dict(asdict(release), profile="ng", source_archive=release.source_archive,
                            target="x86_64-unknown-linux-gnu")
                metadata = directory / "BUILD-INFO.json"
                metadata.write_text(json.dumps(info), encoding="utf-8")
                archive = directory / (release.stem + "-linux-x64.tar.gz")
                with tarfile.open(archive, "w:gz") as out:
                    out.add(metadata, arcname=COMMAND + "/BUILD-INFO.json")
                write_checksum(archive)

                def prepare(package, build):
                    for path in (f"applications/{APP_ID}.desktop", f"icons/hicolor/256x256/apps/{APP_ID}.png"):
                        file = build / "export/share" / path
                        file.parent.mkdir(parents=True, exist_ok=True)
                        file.touch()

                with patch("flatpak_bundle.stage", side_effect=prepare), \
                        patch("flatpak_bundle.subprocess.run") as run, patch("flatpak_bundle.write_checksum"):
                    bundle(directory)
                calls = {call.args[0][1]: call.args[0] for call in run.call_args_list}
                for command in ["build-export", "build-bundle"]:
                    self.assertEqual(calls[command][-1], "development" if development else "stable")
                renamed = directory / "polished-map-ng-other-linux-x64.tar.gz"
                archive.rename(renamed)
                write_checksum(renamed)
                with self.assertRaisesRegex(ValueError, "archive name"):
                    bundle(directory)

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
