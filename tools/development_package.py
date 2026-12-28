#!/usr/bin/env python3
"""Assemble development binaries or complete, offline-rebuildable source.

Run from the repository root. Uses only Python's standard library and Cargo/Git.
Never includes ignored working projects or external reference checkouts.
"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import platform
import plistlib
import re
import shutil
import subprocess
import tarfile
import tempfile
import tomllib
import zipfile
from installers import build_installer
from package_docs import copy_documentation
from package_files import COMMAND as EXECUTABLE, DISPLAY_NAME, write_checksum
from windows_icon_resources import verify as verify_windows_icons

ROOT = Path(__file__).resolve().parents[1]


def package_stem(commit):
    return f"{EXECUTABLE}-dev-{commit[:8]}"


TARGET_NAMES = {
    "x86_64-pc-windows-msvc": "windows-x64",
    "x86_64-unknown-linux-gnu": "linux-x64",
    "aarch64-apple-darwin": "macos-arm64",
    "x86_64-apple-darwin": "macos-x64",
}


def verify_windows_paths(stage, archive_name):
    """Allow Explorer's extra ZIP-named folder under a 64-character Downloads path."""
    for path in stage.rglob("*"):
        relative = path.relative_to(stage.parent).as_posix()
        # MAX_PATH includes the trailing NUL. Also leave room for directory creation.
        length = 64 + 1 + len(archive_name) + 1 + len(relative)
        if length >= 248:
            raise ValueError(f"Windows extraction path is too long ({length}): {relative}")


def copy_gui(destination, binaries, target, version):
    """Keep the existing bundle identifier so upgrades retain preferences."""
    executable = EXECUTABLE
    display_name = DISPLAY_NAME
    identifier = "io.github.vulcandth.polished-map-ng.unified"
    suffix = ".exe" if "windows" in target else ""
    gui = destination / (executable + suffix)
    bundle = None
    if "apple" in target:
        bundle = destination / (display_name + ".app")
        contents = bundle / "Contents"
        (contents / "MacOS").mkdir(parents=True)
        resources = contents / "Resources"
        resources.mkdir(exist_ok=True)
        shutil.copy2(ROOT / "crates/gui/assets/application/app.icns", resources / "app.icns")
        gui = contents / "MacOS" / executable
        with (contents / "Info.plist").open("wb") as file:
            plistlib.dump({"CFBundleName": display_name, "CFBundleDisplayName": display_name,
                          "CFBundleIdentifier": identifier, "CFBundleExecutable": executable,
                          "CFBundlePackageType": "APPL", "CFBundleVersion": version,
                          "CFBundleShortVersionString": version, "LSMinimumSystemVersion": "11.0",
                          "NSHighResolutionCapable": True, "CFBundleIconFile": "app.icns"}, file)
    elif "linux" in target:
        shutil.copy2(ROOT / "crates/gui/assets/application/app.png", destination / "polished-map-ng.png")
        (destination / "polished-map-ng.desktop").write_text(
            "[Desktop Entry]\nType=Application\nName=" + display_name
            + "\nComment=Map and tileset editor\nExec=" + executable + " %f\n"
            + "Icon=polished-map-ng\nTerminal=false\nCategories=Graphics;Development;\n"
            + "StartupWMClass=polished-map-ng-unified\n",
            encoding="utf-8")
    shutil.copy2(binaries / (executable + suffix), gui)
    return bundle


def run(*args, cwd=None):
    return subprocess.check_output(args, cwd=cwd, text=True, encoding="utf-8")


def select_packages(packages, graph):
    """Fail closed if Cargo's selected graph cannot be mapped to package sources."""
    selected = set(re.findall(r"^(\S+) v(\S+)", graph, re.MULTILINE))
    if not selected:
        raise ValueError("Empty production dependency graph")
    found = {}
    for package in packages:
        key = package["name"], package["version"]
        if key in selected:
            if key in found:
                raise ValueError(f"Ambiguous dependency source: {key}")
            found[key] = package
    if missing := selected - found.keys():
        raise ValueError(f"Missing production dependency sources: {sorted(missing)}")
    return [found[key] for key in sorted(found)]


def locked_packages(root):
    """Read the same offline Cargo metadata in CI, the source tree and target builds."""
    return json.loads(run("cargo", "metadata", "--locked", "--offline", "--all-features",
                          "--format-version", "1", cwd=root))["packages"]


def production_packages(target):
    # Include build generators/proc macros conservatively: generated code may be
    # embedded. Exclude dev-only crates, optional test features and other targets.
    graph = run("cargo", "tree", "--locked", "--offline", "--target", target,
                "-p", "polished-map-gui", "-p", "polished-map-cli",
                "--edges", "normal,build", "--prefix", "none", "--format", "{p}")
    # Metadata's platform filter can omit host build dependencies during cross
    # compilation. Let the tree select the host/target graph from full metadata.
    return select_packages(locked_packages(Path.cwd()), graph)


def source_commit():
    """A Git package must describe committed source, not a mixed working tree."""
    if run("git", "status", "--porcelain", "--untracked-files=normal").strip():
        raise ValueError("Commit or remove working-tree changes before packaging")
    return run("git", "rev-parse", "HEAD").strip()


def package_revision(kind, source_info):
    if source_info:
        # An extracted archive nested inside a Git checkout must not accidentally
        # archive that parent repository under the inherited source identity.
        if kind == "source":
            raise ValueError("Source packaging requires a Git checkout, not an extracted archive")
        commit = source_info.get("commit")
    else:
        commit = source_commit()
    if not isinstance(commit, str) or not re.fullmatch(r"[0-9a-f]{40}", commit):
        raise ValueError("BUILD-INFO needs a full source commit")
    return commit


def supplemental_notices(root=Path(".")):
    records = json.loads((root / "docs/dependency-notices.json").read_text(encoding="utf-8"))
    supplements = {}
    for record in records:
        key = record["name"], record["version"]
        if key in supplements or not record["files"]:
            raise ValueError(f"Duplicate or empty dependency notice: {key}")
        for file in record["files"]:
            actual = hashlib.sha256((root / file["path"]).read_bytes()).hexdigest()
            if actual != file["sha256"]:
                raise ValueError(f'Changed dependency notice: {file["path"]}')
        supplements[key] = record
    return supplements


def archive_tree(output, root, name, fmt, archive_name=None):
    archive_name = archive_name or name
    if fmt != "zip":
        return Path(shutil.make_archive(str(output / archive_name), fmt, root, name))
    archive = output / (archive_name + ".zip")
    # Cargo registry sources use reproducible epoch timestamps, predating ZIP's
    # 1980 limit. Clamp only archive metadata; retain exact license/asset bytes
    # and Unix executable modes (needed when macOS extracts the app bundle).
    with zipfile.ZipFile(archive, "w", compression=zipfile.ZIP_DEFLATED,
                         strict_timestamps=False) as zipped:
        for path in [root / name, *sorted((root / name).rglob("*"))]:
            zipped.write(path, path.relative_to(root))
    return archive


# Cargo can name an arbitrary license file. These rules apply only to additional
# documents found by convention, including nested font and third-party notices.
NOTICE_NAME = re.compile(r"(?:LICEN[CS]ES?|COPYING|COPYRIGHTS?|NOTICES?|AUTHORS)(?:[-_. ]|$)", re.I)
NON_DOCUMENT_SUFFIXES = {
    ".c", ".cc", ".cpp", ".h", ".hpp", ".js", ".py", ".rs", ".ts",
    ".bmp", ".gif", ".ico", ".jpeg", ".jpg", ".png", ".svg", ".webp",
}


def notice_files(package, root):
    """Keep declared terms and nested notices even inside source and test directories."""
    files = {root / package["license_file"]} if package.get("license_file") else set()
    for path in root.rglob("*"):
        if (NOTICE_NAME.match(path.name) and path.suffix.lower() not in NON_DOCUMENT_SUFFIXES
                and path.is_file()):
            files.add(path)
    for path in files:
        if not path.is_file() or not path.stat().st_size:
            raise ValueError(f"Missing or empty notice: {path}")
    return sorted(files)


def resolve_notices(packages, supplements):
    """Check every package before copying anything, including other platforms in CI."""
    resolved = []
    for package in packages:
        root = Path(package["manifest_path"]).parent
        files = notice_files(package, root)
        supplement = supplements.get((package["name"], package["version"]))
        if package["source"] and not files and not supplement:
            raise ValueError(f'No dependency notices collected for {package["name"]}-{package["version"]}')
        resolved.append((package, root, files, supplement))
    return resolved


def notices(destination, packages):
    """Keep selected dependencies' original notice bytes and pinned supplements."""
    inventory = []
    for package, root, files, original in resolve_notices(packages, supplemental_notices()):
        name = f'{package["name"]}-{package["version"]}'
        copied = []
        for path in files:
            relative = path.relative_to(root)
            target = destination / "dependencies" / name / relative
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copy2(path, target)
            copied.append(relative.as_posix())
        supplement = None
        if original:
            supplement = dict(original, files=[])
            for file in original["files"]:
                # Many crates share one upstream notice. Keep it once, with an
                # inventory path relative to LICENSES (not a missing source path).
                relative = Path(file["path"]).relative_to("LICENSES")
                target = destination / relative
                target.parent.mkdir(parents=True, exist_ok=True)
                shutil.copy2(file["path"], target)
                supplement["files"].append(dict(file, path=relative.as_posix()))
        inventory.append({"name": package["name"], "version": package["version"],
                          "license": package["license"], "source": package["source"],
                          "authors": package["authors"], "repository": package["repository"],
                          "supplement": supplement, "notices": copied})
    (destination / "dependency-inventory.json").write_text(
        json.dumps(inventory, indent=2) + "\n", encoding="utf-8")


def common(destination, info):
    copy_documentation(destination, info["commit"])
    guide = "testing-unified.md"
    # Keep the guide in docs/ so its relative links work offline. The package
    # root provides a short entry point instead of relocating the document.
    (destination / "TESTING.md").write_text(
        f"# Testing development builds\n\nStart with the [tester guide](docs/{guide}) "
        "for platform requirements, test steps and reporting instructions.\n",
        encoding="utf-8")
    (destination / "BUILD-INFO.json").write_text(json.dumps(info, indent=2) + "\n", encoding="utf-8")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("kind", choices=["source", "binary"])
    parser.add_argument("--target")
    parser.add_argument("--installer", action="store_true",
                        help="also wrap the verified binaries in a native installer or disk image")
    parser.add_argument("--output", type=Path, default=Path(".scratch/dist"))
    args = parser.parse_args()
    if args.kind == "binary" and not args.target:
        parser.error("binary requires --target")
    if args.kind == "source" and args.installer:
        parser.error("--installer requires binary")
    source_info = (json.loads(Path("BUILD-INFO.json").read_text(encoding="utf-8"))
                   if Path("BUILD-INFO.json").is_file() else {})
    if source_info and source_info.get("profile") not in ("ng", "unified"):
        raise ValueError("Expected Polished Map NG source archive")
    commit = package_revision(args.kind, source_info)
    version = tomllib.loads(Path("Cargo.toml").read_text(encoding="utf-8"))["workspace"]["package"]["version"]
    stem = package_stem(commit)
    args.output.mkdir(parents=True, exist_ok=True)
    output = args.output.resolve()
    info = {"commit": commit, "version": version, "development": True, "profile": "ng", "target": args.target,
            "commit_time": (source_info.get("commit_time") if source_info else
                            int(run("git", "show", "-s", "--format=%ct", commit))),
            "rustc": run("rustc", "-Vv").strip(), "build_host": platform.platform(),
            "source_archive": stem + "-source.tar.gz",
            "signing": "ad-hoc only" if args.target and "apple" in args.target else "unsigned"}
    with tempfile.TemporaryDirectory(prefix="polished-map-package-") as temporary:
        root = Path(temporary)
        archive_name = stem + ("-source" if args.kind == "source" else "-" + TARGET_NAMES[args.target])
        name = "polished-map-ng" + ("-source" if args.kind == "source" else "")
        stage = root / name
        stage.mkdir()
        if args.kind == "source":
            archive = root / "tracked.tar"
            subprocess.run(["git", "archive", "--format=tar", "HEAD", "-o", str(archive)], check=True)
            with tarfile.open(archive) as tar:
                tar.extractall(stage, filter="data")
            # Preserve the patched native crates in vendor/; registry dependencies
            # are separate. Cargo emits the exact source replacement configuration.
            config = run("cargo", "vendor", "--locked", "--versioned-dirs", "third-party", cwd=stage)
            (stage / ".cargo").mkdir(exist_ok=True)
            with (stage / ".cargo/config.toml").open("a", encoding="utf-8") as file:
                file.write("\n" + config)
            # A missing notice for another target must surface before any platform build.
            resolve_notices(locked_packages(stage), supplemental_notices(stage))
            shutil.copy2(stage / "docs/rebuild.md", stage / "REBUILD.md")
            (stage / "BUILD-INFO.json").write_text(json.dumps(info, indent=2) + "\n", encoding="utf-8")
        else:
            common(stage, info)
            notices(stage / "LICENSES", production_packages(args.target))
            suffix = ".exe" if "windows" in args.target else ""
            binaries = Path(os.environ.get("CARGO_TARGET_DIR", "target")) / args.target / "release"
            shutil.copy2(binaries / ("polished-map" + suffix), stage / ("polished-map" + suffix))
            bundle = copy_gui(stage, binaries, args.target, version)
            if "windows" in args.target:
                verify_windows_icons(stage / (EXECUTABLE + ".exe"))
            if bundle is not None:
                subprocess.run(["codesign", "--force", "--sign", "-", str(bundle)], check=True)
                subprocess.run(["codesign", "--verify", "--deep", "--strict", str(bundle)], check=True)
            # Run the shipped CLI, not a separate debug artifact.
            subprocess.run([str(stage / ("polished-map" + suffix)), "--help"], check=True, stdout=subprocess.DEVNULL)
        fmt = "zip" if args.target and ("windows" in args.target or "apple" in args.target) else "gztar"
        if args.target and "windows" in args.target:
            verify_windows_paths(stage, archive_name)
        archive = archive_tree(output, root, name, fmt, archive_name)
        write_checksum(archive)
        if args.installer:
            write_checksum(build_installer(stage, output / archive_name, info))


if __name__ == "__main__":
    main()
