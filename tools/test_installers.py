"""Test package contents on any host. Run each native installer on its CI platform."""

import hashlib
import json
from pathlib import Path
import subprocess
import tempfile
import unittest
from unittest.mock import patch

from installers import build_installer, debian, macos
from package_files import APP_ID, CLI, COMMAND, write_checksum


class InstallerTests(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name)
        self.package = self.root / "portable tree"
        self.package.mkdir()
        self.info = {"target": "x86_64-unknown-linux-gnu", "profile": "ng", "version": "0.1.0",
                     "commit": "31415926" * 5, "commit_time": 1798437600, "development": True}

    def test_windows_setup_uses_portable_tree_and_short_revision(self):
        self.info["target"] = "x86_64-pc-windows-msvc"
        base = self.root / "polished-map-ng-dev-31415926-windows-x64"
        with patch("subprocess.run") as run:
            output = build_installer(self.package, base, self.info)
        self.assertEqual(output.name, base.name + "-setup.exe")
        args = run.call_args.args[0]
        self.assertIn(f"/DPackageDir={self.package}", args)
        self.assertIn("/DDisplayVersion=0.1.0-dev-31415926", args)
        self.assertIn(f"/F{output.stem}", args)
        self.assertTrue(run.call_args.kwargs["check"])

    def test_stable_installers_keep_version_and_architecture(self):
        self.info.update(version="1.0.0", development=False)
        self.assertEqual(debian.version(self.info), "1.0.0")
        self.info["target"] = "x86_64-pc-windows-msvc"
        base = self.root / "polished-map-ng-1.0.0-windows-x64"
        with patch("subprocess.run") as run:
            output = build_installer(self.package, base, self.info)
        self.assertEqual(output.name, base.name + "-setup.exe")
        self.assertIn("/DDisplayVersion=1.0.0", run.call_args.args[0])
        for cpu, arch in [("x86_64", "x64"), ("aarch64", "arm64")]:
            self.info["target"] = cpu + "-apple-darwin"
            base = self.root / f"polished-map-ng-1.0.0-macos-{arch}"
            with patch.object(macos, "stage"), patch.object(macos, "verify"), patch("subprocess.run"):
                self.assertEqual(build_installer(self.package, base, self.info).name, base.name + ".dmg")

    def test_debian_version_orders_by_source_time_before_revision(self):
        first = debian.version(self.info)
        self.info.update(commit="0" * 40, commit_time=self.info["commit_time"] + 1)
        self.assertEqual(first, "0.1.0~dev1798437600+git31415926")
        self.assertLess(first, debian.version(self.info))
        self.info["commit_time"] = None
        with self.assertRaisesRegex(ValueError, "timestamp"):
            debian.version(self.info)

    def test_debian_keeps_both_executables_and_unmodified_notices(self):
        self.info.update(version="1.0.0", development=False)
        (self.package / "BUILD-INFO.json").write_text(json.dumps(self.info), encoding="utf-8")
        (self.package / "LICENSES").mkdir()
        for file in (COMMAND, CLI, "LICENSE.md", "LICENSES/NOTICE.txt", f"{APP_ID}.png"):
            (self.package / file).write_bytes(file.encode("utf-8"))
        desktop = f"[Desktop Entry]\nIcon={APP_ID}\nExec={COMMAND} %f\n"
        (self.package / f"{APP_ID}.desktop").write_bytes(desktop.encode("utf-8"))

        def check_build(args, **kwargs):
            self.assertTrue(kwargs["check"])
            if args[0] == "dpkg-deb":
                root = args[-2]
                control = (root / "DEBIAN/control").read_text(encoding="utf-8")
                self.assertIn("Version: 1.0.0\n", control)
                self.assertNotIn("development", control)
                self.assertIn("Depends: libc6 (>= 2.34)", control)
                self.assertIn("libxkbcommon-x11-0", control)
                self.assertEqual(control.count("libgl1"), 1)
                share = root / "usr/share"
                for name in (COMMAND, CLI):
                    self.assertEqual((root / "usr/bin" / name).read_bytes(), name.encode("utf-8"))
                self.assertEqual((share / f"applications/{APP_ID}.desktop").read_bytes(),
                                 desktop.encode("utf-8"))
                self.assertEqual((share / "doc" / COMMAND / "LICENSES/NOTICE.txt").read_bytes(),
                                 b"LICENSES/NOTICE.txt")

        with patch("subprocess.check_output", side_effect=[
                "amd64\n", "shlibs:Depends=libc6 (>= 2.34), libgl1 (>= 1.0)\n"]) as reader, \
                patch("subprocess.run", side_effect=check_build) as runner:
            package = build_installer(self.package, self.root / "polished-map-ng-1.0.0-linux-x64", self.info)
        self.assertEqual(package.name, "polished-map-ng-1.0.0-linux-x64.deb")
        self.assertEqual(runner.call_args.args[0][0], "dpkg-deb")
        self.assertEqual({Path(arg[2:]).name for arg in reader.call_args.args[0] if arg.startswith("-e")},
                         {COMMAND, CLI})

    def test_disk_image_contains_the_zip_app_and_its_sibling_files(self):
        # Simulate the system mount without the Windows symbolic link privilege.
        self.info["target"] = "aarch64-apple-darwin"
        bundle = self.package / macos.APP / "Contents"
        bundle.mkdir(parents=True)
        (bundle / "Info.plist").write_bytes(b"app")
        (self.package / CLI).write_bytes(b"cli")
        (self.package / "NOTICE.md").write_bytes(b"notice")
        staged = self.root / "contents"
        with patch.object(Path, "symlink_to") as link:
            macos.stage(self.package, staged)
        link.assert_called_once_with("/Applications", target_is_directory=True)
        with patch.object(Path, "readlink", return_value=Path("/Applications")), \
                patch("subprocess.run") as runner:
            macos.verify(self.package, staged)
            self.assertEqual(runner.call_count, 2)
            (staged / macos.EXTRAS / "NOTICE.md").write_bytes(b"changed")
            with self.assertRaisesRegex(ValueError, "NOTICE.md"):
                macos.verify(self.package, staged)

    def test_failed_disk_image_verification_still_detaches(self):
        self.info["target"] = "x86_64-apple-darwin"
        with patch.object(macos, "stage"), \
                patch.object(macos, "verify", side_effect=subprocess.CalledProcessError(1, "codesign")), \
                patch("subprocess.run") as runner:
            with self.assertRaises(subprocess.CalledProcessError):
                build_installer(self.package, self.root / "macos-x64", self.info)
        self.assertEqual(runner.call_args.args[0][:2], ["hdiutil", "detach"])

    def test_sidecars_remain_portable_for_every_format(self):
        for ext in ("zip", "tar.gz", "flatpak", "exe", "deb", "dmg"):
            archive = self.root / f"test.{ext}"
            archive.write_bytes(b"verified bytes")
            write_checksum(archive)
            digest = hashlib.sha256(archive.read_bytes()).hexdigest()
            self.assertEqual(Path(f"{archive}.sha256").read_bytes(),
                             f"{digest}  {archive.name}\n".encode("utf-8"))
