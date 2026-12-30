#!/usr/bin/env python3
"""Prepare stable or development packages from one source revision.

Run from the repository root. Use the Python standard library, Cargo and Git.
Exclude ignored projects and external reference checkouts.
"""
import argparse
from dataclasses import asdict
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
from package_files import APP_ID, COMMAND as EXECUTABLE, DISPLAY_NAME, Build, write_checksum
from windows_icon_resources import verify as verify_windows_icons

ROOT = Path(__file__).resolve().parents[1]


TARGET_NAMES = {
    "x86_64-pc-windows-msvc": "windows-x64",
    "x86_64-unknown-linux-gnu": "linux-x64",
    "aarch64-apple-darwin": "macos-arm64",
    "x86_64-apple-darwin": "macos-x64",
}


def verify_windows_paths(stage, archive_name):
    """Allow space for the folder that Explorer creates under a 64-character Downloads path."""
    for path in stage.rglob("*"):
        relative = path.relative_to(stage.parent).as_posix()
        # MAX_PATH includes the final NUL. Reserve space for directory creation.
        length = 64 + 1 + len(archive_name) + 1 + len(relative)
        if length >= 248:
            raise ValueError(f"Windows extraction path is too long ({length}): {relative}")


def copy_gui(destination, binaries, target, version):
    """Copy the executable and prepare the desktop files for the target system."""
    executable = EXECUTABLE
    display_name = DISPLAY_NAME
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
                          "CFBundleIdentifier": APP_ID, "CFBundleExecutable": executable,
                          "CFBundlePackageType": "APPL", "CFBundleVersion": version,
                          "CFBundleShortVersionString": version, "LSMinimumSystemVersion": "11.0",
                          "NSHighResolutionCapable": True, "CFBundleIconFile": "app.icns"}, file)
    elif "linux" in target:
        shutil.copy2(ROOT / "crates/gui/assets/application/app.png", destination / f"{APP_ID}.png")
        (destination / f"{APP_ID}.desktop").write_text(
            "[Desktop Entry]\nType=Application\nName=" + display_name
            + "\nComment=Map and tileset editor\nExec=" + executable + " %f\n"
            + f"Icon={APP_ID}\nTerminal=false\nCategories=Graphics;Development;\n"
            + f"StartupWMClass={APP_ID}\n",
            encoding="utf-8")
    shutil.copy2(binaries / (executable + suffix), gui)
    return bundle


def run(*args, cwd=None):
    return subprocess.check_output(args, cwd=cwd, text=True, encoding="utf-8")


def select_packages(packages, graph):
    """Stop if a package source is missing for a dependency that Cargo selected."""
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
    """Use the same offline Cargo metadata in CI, the source tree and platform builds."""
    return json.loads(run("cargo", "metadata", "--locked", "--offline", "--all-features",
                          "--format-version", "1", cwd=root))["packages"]


def production_packages(target):
    # Include build tools and procedural macros because their output can enter the binary.
    # Exclude test dependencies, optional test features and unrelated targets.
    graph = run("cargo", "tree", "--locked", "--offline", "--target", target,
                "-p", "polished-map-gui", "-p", "polished-map-cli",
                "--edges", "normal,build", "--prefix", "none", "--format", "{p}")
    # A platform filter on metadata can exclude host tools during a cross build.
    # Use the dependency tree to select host and target packages from the complete metadata.
    return select_packages(locked_packages(Path.cwd()), graph)


def source_commit():
    """A package from Git must match the files in its commit."""
    if run("git", "status", "--porcelain", "--untracked-files=normal").strip():
        raise ValueError("Commit or remove working-tree changes before packaging")
    return run("git", "rev-parse", "HEAD").strip()


def build_identity(kind, source_info, version, channel):
    """An extracted archive keeps its original identity, even inside another Git checkout."""
    if source_info is not None:
        if kind == "source":
            raise ValueError("Source packaging requires a Git checkout, not an extracted archive")
        build = Build.from_info(source_info)
        if version != build.version or (channel is not None and channel != build.channel):
            raise ValueError("Version or channel differs from the source archive")
        return build
    commit = source_commit()
    timestamp = int(run("git", "show", "-s", "--format=%ct", commit))
    return Build(version, commit, timestamp, channel != "stable")


def compile_binaries(build, target):
    """Build both executables in the selected channel before copying any files."""
    env = os.environ.copy()
    if build.development:
        env["POLISHED_MAP_DEV_COMMIT"] = build.commit
    else:
        env.pop("POLISHED_MAP_DEV_COMMIT", None)
    subprocess.run(["cargo", "build", "--offline", "--release", "--locked", "--target", target,
                    "-p", "polished-map-gui", "-p", "polished-map-cli"], env=env, check=True)
    return Path(env.get("CARGO_TARGET_DIR", "target")) / target / "release"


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
    # Cargo source timestamps can precede the 1980 ZIP limit. Adjust only the archive dates.
    # Keep the exact file bytes and Unix permissions so that macOS can run the extracted
    # application.
    with zipfile.ZipFile(archive, "w", compression=zipfile.ZIP_DEFLATED,
                         strict_timestamps=False) as zipped:
        for path in [root / name, *sorted((root / name).rglob("*"))]:
            zipped.write(path, path.relative_to(root))
    return archive


# Cargo can specify any license filename. These rules find additional notices, including nested
# fonts and third-party terms.
NOTICE_NAME = re.compile(r"(?:LICEN[CS]ES?|COPYING|COPYRIGHTS?|NOTICES?|AUTHORS)(?:[-_. ]|$)", re.I)
NON_DOCUMENT_SUFFIXES = {
    ".c", ".cc", ".cpp", ".h", ".hpp", ".js", ".py", ".rs", ".ts",
    ".bmp", ".gif", ".ico", ".jpeg", ".jpg", ".png", ".svg", ".webp",
}


def notice_files(package, root):
    """Keep declared licenses and nested notices, including files in source and test directories."""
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
    """Validate each package before the first copy. Include packages for other CI targets."""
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
    """Keep the original notices and recorded supplements for the selected dependencies."""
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
                # Crates can share a notice. Keep one copy and record its path relative to
                # LICENSES.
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
    # Keep the relative links in the guide valid in the offline package.
    (destination / "TESTING.md").write_text(
        "# Test Polished Map NG\n\n"
        "See the [test guide](docs/testing.md) for test steps and problem reports.\n",
        encoding="utf-8")
    (destination / "BUILD-INFO.json").write_text(json.dumps(info, indent=2) + "\n", encoding="utf-8")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("kind", choices=["source", "binary"])
    parser.add_argument("--target", choices=TARGET_NAMES)
    parser.add_argument("--channel", choices=("development", "stable"),
                        help="A checkout defaults to development. An archive keeps its channel.")
    parser.add_argument("--installer", action="store_true",
                        help="also wrap the verified binaries in a native installer or disk image")
    parser.add_argument("--output", type=Path, default=Path(".scratch/dist"))
    args = parser.parse_args()
    if args.kind == "binary" and not args.target:
        parser.error("binary requires --target")
    if args.kind == "source" and (args.installer or args.target):
        parser.error("--installer and --target require binary")
    manifest = Path("BUILD-INFO.json")
    source_info = None
    if manifest.exists():
        source_info = json.loads(manifest.read_text(encoding="utf-8"))
        if not isinstance(source_info, dict):
            parser.error("Invalid source metadata")
    version = tomllib.loads(Path("Cargo.toml").read_text(encoding="utf-8"))["workspace"]["package"]["version"]
    build = build_identity(args.kind, source_info, version, args.channel)
    stem = build.stem
    args.output.mkdir(parents=True, exist_ok=True)
    output = args.output.resolve()
    info = {**asdict(build), "profile": "ng", "target": args.target,
            "rustc": run("rustc", "-Vv").strip(), "build_host": platform.platform(),
            "source_archive": build.source_archive,
            "signing": "ad-hoc only" if args.target and "apple" in args.target else "unsigned"}
    with tempfile.TemporaryDirectory(prefix="polished-map-package-") as temporary:
        root = Path(temporary)
        archive_name = stem + ("-source" if args.kind == "source" else "-" + TARGET_NAMES[args.target])
        name = "polished-map-ng" + ("-source" if args.kind == "source" else "")
        stage = root / name
        stage.mkdir()
        if args.kind == "source":
            archive = root / "tracked.tar"
            subprocess.run(["git", "archive", "--format=tar", build.commit, "-o", str(archive)], check=True)
            with tarfile.open(archive) as tar:
                tar.extractall(stage, filter="data")
            # Keep patched native crates in vendor/ and registry sources in another directory.
            # Cargo supplies the source replacement configuration.
            config = run("cargo", "vendor", "--locked", "--versioned-dirs", "third-party", cwd=stage)
            (stage / ".cargo").mkdir(exist_ok=True)
            with (stage / ".cargo/config.toml").open("a", encoding="utf-8") as file:
                file.write("\n" + config)
            # Examine notices for all targets before the first platform build.
            resolve_notices(locked_packages(stage), supplemental_notices(stage))
            (stage / "BUILD-INFO.json").write_text(json.dumps(info, indent=2) + "\n", encoding="utf-8")
        else:
            binaries = compile_binaries(build, args.target)
            common(stage, info)
            notices(stage / "LICENSES", production_packages(args.target))
            suffix = ".exe" if "windows" in args.target else ""
            shutil.copy2(binaries / ("polished-map" + suffix), stage / ("polished-map" + suffix))
            bundle = copy_gui(stage, binaries, args.target, version)
            if "windows" in args.target:
                verify_windows_icons(stage / (EXECUTABLE + ".exe"))
            if bundle is not None:
                subprocess.run(["codesign", "--force", "--sign", "-", str(bundle)], check=True)
                subprocess.run(["codesign", "--verify", "--deep", "--strict", str(bundle)], check=True)
            cli = str(stage / ("polished-map" + suffix))
            expected = version + ("-dev" if build.development else "")
            if run(cli, "--version").strip() != f"polished-map {expected}":
                raise ValueError("CLI version differs from the expected package version")
            subprocess.run([cli, "--help"], check=True, stdout=subprocess.DEVNULL)
        fmt = "zip" if args.target and ("windows" in args.target or "apple" in args.target) else "gztar"
        if args.target and "windows" in args.target:
            verify_windows_paths(stage, archive_name)
        archive = archive_tree(output, root, name, fmt, archive_name)
        write_checksum(archive)
        if args.installer:
            write_checksum(build_installer(stage, output / archive_name, info))


if __name__ == "__main__":
    main()
