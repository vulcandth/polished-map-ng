"""Test packages with fixed timestamps from Cargo sources."""
import os
from dataclasses import asdict
import hashlib
import json
import plistlib
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch
from urllib.parse import unquote, urlsplit
import zipfile

from package_release import (archive_tree, build_identity, common, compile_binaries, copy_gui,
                             notices, select_packages, source_commit, supplemental_notices,
                             verify_windows_paths)
from package_docs import LINK, USER_DOCS, rewrite_links
from package_files import APP_ID, Build

COMMIT = "1234567890abcdef1234567890abcdef12345678"


class ReleaseArchiveTests(unittest.TestCase):
    def test_stable_version_and_development_revision_cannot_collide(self):
        with patch("package_release.source_commit", return_value=COMMIT), \
                patch("package_release.run", return_value="1001"):
            dev = build_identity("source", None, "1.0.0", None)
            stable = build_identity("source", None, "1.0.0", "stable")
        self.assertEqual(dev.source_archive, "polished-map-ng-dev-12345678-source.tar.gz")
        self.assertEqual(stable.source_archive, "polished-map-ng-1.0.0-source.tar.gz")
        self.assertEqual(dev.channel, "development")
        self.assertEqual(stable.channel, "stable")

    def test_build_sets_or_removes_the_development_channel(self):
        for development in [True, False]:
            build = Build("1.0.0", COMMIT, 1001, development)
            with patch.dict(os.environ, {"POLISHED_MAP_DEV_COMMIT": "old",
                                         "CARGO_TARGET_DIR": "out"}), \
                    patch("package_release.subprocess.run") as run:
                folder = compile_binaries(build, "x86_64-pc-windows-msvc")
                self.assertEqual(folder, Path("out/x86_64-pc-windows-msvc/release"))
                self.assertEqual(run.call_args.kwargs["env"].get("POLISHED_MAP_DEV_COMMIT"),
                                 COMMIT if development else None)
                self.assertTrue(run.call_args.kwargs["check"])
                for arg in ("--offline", "--locked", "--release", "polished-map-cli", "polished-map-gui"):
                    self.assertIn(arg, run.call_args.args[0])
                self.assertEqual(os.environ["POLISHED_MAP_DEV_COMMIT"], "old")

    def test_short_windows_paths_include_explorer_outer_folder(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            stage = root / "polished-map-ng"
            path = stage / ("LICENSES/dependency-supplements/rust-dark-light_rust-dark-light/"
                            "ff54a35edf9ee9665b15a964f5a879f1176c455b/Cargo.toml.orig")
            path.parent.mkdir(parents=True)
            path.write_bytes(b"license")
            name = Build("1.0.0", COMMIT, 1001, True).stem + "-windows-x64"
            verify_windows_paths(stage, name)
            archive = archive_tree(root, root, stage.name, "zip", name)
            with zipfile.ZipFile(archive) as data:
                self.assertEqual([i.filename for i in data.infolist() if not i.is_dir()],
                                 [path.relative_to(root).as_posix()])
            with self.assertRaisesRegex(ValueError, "too long"):
                verify_windows_paths(stage, name + "x" * 100)

    def test_desktop_packages_share_the_application_id(self):
        self.assertEqual(APP_ID, "io.github.vulcandth.PolishedMapNG")
        for target in ["x86_64-pc-windows-msvc", "x86_64-unknown-linux-gnu",
                       "aarch64-apple-darwin", "x86_64-apple-darwin"]:
            with self.subTest(target=target), tempfile.TemporaryDirectory() as temporary:
                root = Path(temporary)
                binaries, destination = root / "bin", root / "package"
                binaries.mkdir()
                destination.mkdir()
                suffix = ".exe" if "windows" in target else ""
                executable, display = "polished-map-ng", "Polished Map NG"
                source = binaries / (executable + suffix)
                source.write_bytes(executable.encode("utf-8"))
                source.chmod(0o755)
                bundle = copy_gui(destination, binaries, target, "1.2.3")
                output = destination / (executable + suffix)
                if "apple" in target:
                    self.assertEqual(bundle.name, display + ".app")
                    with (bundle / "Contents/Info.plist").open("rb") as file:
                        plist = plistlib.load(file)
                    self.assertEqual(plist["CFBundleExecutable"], executable)
                    self.assertEqual(plist["CFBundleDisplayName"], display)
                    self.assertEqual(plist["CFBundleVersion"], "1.2.3")
                    self.assertEqual(plist["CFBundleShortVersionString"], "1.2.3")
                    self.assertEqual(plist["CFBundleIconFile"], "app.icns")
                    self.assertEqual((bundle / "Contents/Resources/app.icns").read_bytes(),
                                     Path("crates/gui/assets/application/app.icns").read_bytes())
                    self.assertEqual(plist["CFBundleIdentifier"], APP_ID)
                    output = bundle / "Contents/MacOS" / executable
                else:
                    self.assertIsNone(bundle)
                    if "linux" in target:
                        desktop = (destination / f"{APP_ID}.desktop").read_text(encoding="utf-8")
                        self.assertIn(f"Name={display}\n", desktop)
                        self.assertIn(f"StartupWMClass={APP_ID}\n", desktop)
                        self.assertIn(f"Icon={APP_ID}\n", desktop)
                        self.assertIn(f"Exec={executable} %f\n", desktop)
                        self.assertEqual((destination / f"{APP_ID}.png").read_bytes(),
                                         Path("crates/gui/assets/application/app.png").read_bytes())
                source = binaries / (executable + suffix)
                self.assertEqual(output.read_bytes(), source.read_bytes())
                self.assertEqual(output.stat().st_mode, source.stat().st_mode)

    def test_missing_launcher_never_substitutes_master(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            (root / "polished-map-gui").write_bytes(b"master")
            with self.assertRaises(FileNotFoundError):
                copy_gui(root, root, "x86_64-unknown-linux-gnu", "1.2.3")

    def test_user_guides_in_the_documentation_index_are_available_offline(self):
        # Checking the contents against USER_DOCS alone cannot detect an omitted guide.
        index = Path("docs/README.md").read_text(encoding="utf-8")
        section = index.split("## Use the editor\n", 1)[1].split("\n## ", 1)[0]
        with tempfile.TemporaryDirectory() as temporary:
            destination = Path(temporary)
            common(destination, {"development": False, "profile": "ng", "commit": COMMIT})
            for match in LINK.finditer(section):
                url = urlsplit((match["url"] or match["ref_url"]).strip("<>"))
                if url.path and not url.scheme and not url.netloc:
                    guide = destination / "docs" / unquote(url.path)
                    self.assertTrue(guide.is_file(), url.path)
            for guide in ("usage.md", "menus.md", "testing.md", "cli.md"):
                text = (destination / "docs" / guide).read_text(encoding="utf-8")
                self.assertIn("](project-configuration.md", text, guide)

    def test_binary_tester_entry_points_preserve_offline_guide_links(self):
        with tempfile.TemporaryDirectory() as temporary:
            destination = Path(temporary)
            common(destination, {"development": True, "profile": "ng", "commit": COMMIT})
            entry = (destination / "TESTING.md").read_text(encoding="utf-8")
            self.assertIn("](docs/testing.md)", entry)
            self.assertTrue((destination / "docs/testing.md").is_file())
            self.assertEqual([p.name for p in (destination / "docs").glob("testing*.md")],
                             ["testing.md"])
            self.assertEqual(sorted(p.name for p in (destination / "docs").iterdir()),
                             sorted(USER_DOCS))
            self.assertTrue((destination / "REBUILD.md").is_file())
            for missing in ["docs/roadmap.md", "docs/compatibility.md", "docs/images",
                            "crates/gui/src", "Cargo.lock", "tools", "target"]:
                self.assertFalse((destination / missing).exists(), missing)
            for document in destination.rglob("*.md"):
                for match in LINK.finditer(document.read_text(encoding="utf-8")):
                    target = (match["url"] or match["ref_url"]).strip("<>")
                    url = urlsplit(target)
                    if not url.scheme and not url.netloc and url.path:
                        self.assertTrue((document.parent / unquote(url.path)).exists(),
                                        f"{document.relative_to(destination)}: {target}")
            text = (destination / "docs/usage.md").read_text(encoding="utf-8")
            self.assertIn(f"/blob/{COMMIT}/docs/compatibility.md", text)

    def test_binary_assets_keep_notices_without_loose_runtime_files(self):
        with tempfile.TemporaryDirectory() as temporary:
            destination = Path(temporary)
            common(destination, {"development": True, "commit": COMMIT})
            source = Path("crates/gui/assets")
            expected = sorted(source.rglob("NOTICE.md"))
            self.assertTrue(expected)
            copied = sorted(p for p in (destination / source).rglob("*") if p.is_file())
            self.assertEqual([p.relative_to(destination) for p in copied], expected)
            for notice in expected:
                self.assertEqual((destination / notice).read_bytes(), notice.read_bytes())
            self.assertTrue((destination / "LICENSES/egui-fonts/NotoSansSymbols2-OFL.txt").is_file())
            self.assertTrue((destination / "vendor/NOTICE.md").is_file())
            for license in ["LICENSE.md", "LICENSES/GPL-3.0.txt", "vendor/licenses/SCTK-MIT.txt"]:
                self.assertEqual((destination / license).read_bytes(), Path(license).read_bytes())

    def test_relocated_help_links_and_source_only_links(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            (root / "docs").mkdir()
            for name in ["docs/rebuild.md", "docs/usage.md", "Cargo.toml", "file with spaces.md"]:
                (root / name).touch()
            text = ("[help](usage.md#saving) [source](../Cargo.toml) "
                    "[space](<../file with spaces.md>) [local](#heading)\n"
                    "[source-ref]: ../Cargo.toml\n[remote](https://example.com)\n")
            copies = {Path("docs/usage.md"): Path("docs/usage.md")}
            result = rewrite_links(text, Path("docs/rebuild.md"), Path("REBUILD.md"), copies, COMMIT, root)
            self.assertIn("[help](docs/usage.md#saving)", result)
            self.assertIn(f"/blob/{COMMIT}/Cargo.toml", result)
            self.assertIn("file%20with%20spaces.md>", result)
            self.assertIn("[local](#heading)", result)
            self.assertIn("[remote](https://example.com)", result)
            with self.assertRaisesRegex(ValueError, "Broken documentation link"):
                rewrite_links("[lost](missing.md)", Path("docs/rebuild.md"), Path("REBUILD.md"), {}, COMMIT, root)

    def test_production_graph_is_target_specific_and_fails_closed(self):
        packages = [{"name": name, "version": "1.0.0"} for name in
                    ["polished-map-gui", "normal", "generator", "test-only", "other-os"]]
        graph = "polished-map-gui v1.0.0 (/workspace)\nnormal v1.0.0\ngenerator v1.0.0\nnormal v1.0.0 (*)\n"
        self.assertEqual({p["name"] for p in select_packages(packages, graph)},
                         {"polished-map-gui", "normal", "generator"})
        for candidate, text in [(packages[1:], graph), (packages + [packages[0]], graph), (packages, "")]:
            with self.assertRaises(ValueError):
                select_packages(candidate, text)

    def test_notice_collection_distinguishes_documents_from_sources_and_assets(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            crate = root / "example"
            dest = root / "LICENSES"
            dest.mkdir()
            package = dict(name="example", version="1.0", manifest_path=str(crate / "Cargo.toml"),
                           source="registry", license=None, authors=[], repository=None)

            def populate(names):
                for name in names:
                    path = crate / name
                    path.parent.mkdir(parents=True, exist_ok=True)
                    path.write_bytes(name.encode("utf-8") + b"\r\n")

            populate(["tests/snapshots/licensed-icon-atlas.png", "src/copying.rs",
                      "src/tests/copying.rs", "icons/NOTICE.svg", "license_report.py",
                      "authorship.md", "licensed-work.txt"])
            with self.assertRaisesRegex(ValueError, "No dependency notices"):
                notices(dest, [package])

            expected = ["LICENSE", "license-apache-2.0", "LICENSE.APACHE", "COPYING.LIB",
                        "LICENSE-Apache-2.0_WITH_LLVM-exception", "LICENCE-MIT.txt",
                        "src/spin/LICENSE", "tests/COPYRIGHT", "fonts/NOTICE.md",
                        "NOTICES.md", "AUTHORS", "legal/terms.custom"]
            populate(expected)
            package["license_file"] = "legal/terms.custom"
            notices(dest, [package])
            inventory, = json.loads((dest / "dependency-inventory.json").read_text(encoding="utf-8"))
            copied = dest / "dependencies/example-1.0"
            self.assertCountEqual(inventory["notices"], expected)
            self.assertCountEqual((p.relative_to(copied).as_posix()
                                   for p in copied.rglob("*") if p.is_file()), expected)
            for name in expected:
                self.assertEqual((copied / name).read_bytes(), (crate / name).read_bytes())

    def test_shared_supplements_are_stored_once_with_resolvable_inventory_paths(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            packages = []
            # These two published crates share AccessKit's pinned notices.
            for name, version in [("accesskit", "0.25.2"), ("accesskit_atspi_common", "0.21.1")]:
                crate = root / name
                crate.mkdir()
                packages.append(dict(name=name, version=version, manifest_path=str(crate / "Cargo.toml"),
                                     source="registry", license="MIT OR Apache-2.0", authors=[], repository=None))
            dest = root / "LICENSES"
            dest.mkdir()
            notices(dest, packages)
            inventory = json.loads((dest / "dependency-inventory.json").read_text(encoding="utf-8"))
            first, second = [r["supplement"]["files"] for r in inventory]
            self.assertEqual(first, second)
            self.assertEqual(len(list(dest.rglob("LICENSE-APACHE"))), 1)
            for file in first:
                self.assertEqual(hashlib.sha256((dest / file["path"]).read_bytes()).hexdigest(), file["sha256"])

    def test_platform_notices_resolve_before_any_package_is_copied(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            dest = root / "LICENSES"
            dest.mkdir()
            packages = []
            for name, version in [("portable", "1.0"), ("objc2-foundation", "0.2.2"),
                                  ("objc2-foundation", "0.3.2")]:
                crate = root / f"{name}-{version}"
                crate.mkdir()
                path = crate / ("LICENSE" if name == "portable" else "copying.rs")
                path.write_bytes(b"fixture")
                packages.append(dict(name=name, version=version, manifest_path=str(crate / "Cargo.toml"),
                                     source="registry", license="MIT", authors=[], repository=None))
            with patch("package_release.supplemental_notices", return_value={}):
                with self.assertRaisesRegex(ValueError, "objc2-foundation-0.2.2"):
                    notices(dest, packages)
                self.assertEqual(list(dest.iterdir()), [])
            notices(dest, packages)
            inventory = json.loads((dest / "dependency-inventory.json").read_text(encoding="utf-8"))
            self.assertEqual(inventory[0]["notices"], ["LICENSE"])
            for record in inventory[1:]:
                self.assertEqual(record["notices"], [])
                self.assertEqual(record["version"], record["supplement"]["version"])
                self.assertTrue(record["supplement"]["files"])

    def test_git_packaging_rejects_a_mixed_working_tree(self):
        with patch("package_release.run", return_value=" M NOTICE.md\n"):
            with self.assertRaisesRegex(ValueError, "working-tree changes"):
                source_commit()
        with patch("package_release.run", side_effect=["", COMMIT + "\n"]):
            self.assertEqual(source_commit(), COMMIT)

    def test_archive_identity_cannot_select_an_unrelated_parent_git_checkout(self):
        stable = Build("1.0.0", COMMIT, 1001, False)
        info = dict(asdict(stable), source_archive=stable.source_archive, profile="ng", target=None)
        with patch("package_release.source_commit") as git:
            self.assertEqual(build_identity("binary", info, "1.0.0", None), stable)
            with self.assertRaisesRegex(ValueError, "not an extracted archive"):
                build_identity("source", info, "1.0.0", None)
            for commit in [None, "old", "../../outside", 123]:
                with self.assertRaisesRegex(ValueError, "full source commit"):
                    build_identity("binary", dict(info, commit=commit), "1.0.0", None)
            for invalid in [{}, dict(info, development=True), dict(info, development="false"),
                            dict(info, target="x86_64-pc-windows-msvc"), dict(info, profile="other"),
                            dict(info, version="../1.0.0"), dict(info, commit_time=-1)]:
                with self.assertRaises(ValueError):
                    build_identity("binary", invalid, "1.0.0", None)
            for version, channel in [("0.9.0", "stable"), ("1.0.0", "development")]:
                with self.assertRaisesRegex(ValueError, "Version or channel"):
                    build_identity("binary", info, version, channel)
            git.assert_not_called()

    def test_pinned_upstream_notices_match_the_provenance_manifest(self):
        supplemental_notices(Path(__file__).resolve().parents[1])

    def test_changed_upstream_license_text_blocks_packaging(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            (root / "docs").mkdir()
            notice = root / "LICENSE.txt"
            notice.write_bytes(b"Original upstream license\n")
            record = {"name": "example", "version": "1.0.0", "files": [
                {"path": "LICENSE.txt", "sha256": hashlib.sha256(notice.read_bytes()).hexdigest()}]}
            (root / "docs/dependency-notices.json").write_text(json.dumps([record]), encoding="utf-8")
            self.assertIn(("example", "1.0.0"), supplemental_notices(root))
            for malformed in [[record, record], [dict(record, files=[])]]:
                (root / "docs/dependency-notices.json").write_text(json.dumps(malformed), encoding="utf-8")
                with self.assertRaisesRegex(ValueError, "Duplicate or empty"):
                    supplemental_notices(root)
            (root / "docs/dependency-notices.json").write_text(json.dumps([record]), encoding="utf-8")
            notice.write_bytes(b"Accidentally replaced text\n")
            with self.assertRaisesRegex(ValueError, "Changed dependency notice"):
                supplemental_notices(root)

    def test_old_dependency_notices_and_executable_modes_survive_zip(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            (root / "candidate/Contents/MacOS").mkdir(parents=True)
            notice = root / "candidate/LICENSE.txt"
            notice.write_bytes(b"Copyright example\r\nLicense bytes\x00\xff")
            os.utime(notice, (1, 1))
            executable = root / "candidate/Contents/MacOS/editor"
            executable.write_bytes(b"test executable")
            executable.chmod(0o755)
            archive = archive_tree(root, root, "candidate", "zip")
            with zipfile.ZipFile(archive) as zipped:
                self.assertEqual(zipped.read("candidate/LICENSE.txt"), notice.read_bytes())
                self.assertEqual(zipped.getinfo("candidate/LICENSE.txt").date_time[0], 1980)
                stored = zipped.getinfo("candidate/Contents/MacOS/editor")
                self.assertEqual(stored.external_attr >> 16, executable.stat().st_mode)
                self.assertEqual(zipped.testzip(), None)


if __name__ == "__main__":
    unittest.main()
