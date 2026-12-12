"""Build a local NG Flatpak from the verified Linux development package."""

import hashlib
import json
from pathlib import Path
import shutil
import subprocess
import sys
import tarfile
import tempfile

APP_ID = "io.github.vulcandth.PolishedMapNG"
RUNTIME = "25.08"
BRANCH = "development"
COMMAND = "polished-map-ng"


def stage(package: Path, build: Path) -> None:
    """Prepare a precompiled Flatpak without installing a second compiler SDK."""
    info = json.loads((package / "BUILD-INFO.json").read_text(encoding="utf-8"))
    if info["profile"] != "ng" or info["target"] != "x86_64-unknown-linux-gnu":
        raise ValueError("Expected the x86-64 Linux NG archive")
    files = build / "files"
    (files / "bin").mkdir(parents=True)
    for name in [COMMAND, "polished-map"]:
        shutil.copy2(package / name, files / "bin" / name)
    share = files / "share"
    desktop = share / "applications" / f"{APP_ID}.desktop"
    desktop.parent.mkdir(parents=True)
    entry = (package / f"{COMMAND}.desktop").read_text(encoding="utf-8")
    desktop.write_text(entry.replace(f"Icon={COMMAND}\n", f"Icon={APP_ID}\n"), encoding="utf-8")
    icon = share / "icons/hicolor/256x256/apps" / f"{APP_ID}.png"
    icon.parent.mkdir(parents=True)
    shutil.copy2(package / f"{COMMAND}.png", icon)
    shutil.copytree(package, share / "doc" / COMMAND, ignore=shutil.ignore_patterns(
        COMMAND, "polished-map", "*.desktop"))
    (build / "metadata").write_text(
        f"[Application]\nname={APP_ID}\n"
        f"runtime=org.freedesktop.Platform/x86_64/{RUNTIME}\n"
        f"sdk=org.freedesktop.Sdk/x86_64/{RUNTIME}\n", encoding="utf-8")


def bundle(output: Path) -> None:
    archive, = output.glob("polished-map-ng-dev-*-linux-x64.tar.gz")
    expected = Path(f"{archive}.sha256").read_text(encoding="utf-8").split()[0]
    with archive.open("rb") as handle:
        if hashlib.file_digest(handle, "sha256").hexdigest() != expected:
            raise ValueError("Linux archive digest mismatch")
    result = archive.with_name(archive.name.removesuffix(".tar.gz") + ".flatpak")
    with tempfile.TemporaryDirectory() as directory:
        root = Path(directory)
        with tarfile.open(archive) as source:
            source.extractall(root, filter="data")
        build = root / "build"
        repo = root / "repo"
        stage(root / COMMAND, build)
        # Projects reference sibling directories and ASM includes. A single
        # document portal grant cannot supply those files.
        subprocess.run(["flatpak", "build-finish", f"--command={COMMAND}",
                        "--share=ipc", "--socket=wayland", "--socket=fallback-x11",
                        "--device=dri", "--share=network", "--filesystem=home", build], check=True)
        for path in ["applications/" + APP_ID + ".desktop",
                     "icons/hicolor/256x256/apps/" + APP_ID + ".png"]:
            if not (build / "export/share" / path).is_file():
                raise ValueError(f"Missing Flatpak export: {path}")
        subprocess.run(["flatpak", "build-export", repo, build, BRANCH], check=True)
        subprocess.run(["flatpak", "build-bundle",
                        "--runtime-repo=https://flathub.org/repo/flathub.flatpakrepo",
                        repo, result, APP_ID, BRANCH], check=True)
        subprocess.run(["ostree", f"--repo={root / 'check'}", "init", "--mode=archive-z2"], check=True)
        subprocess.run(["flatpak", "build-import-bundle", root / "check", result], check=True)
    with result.open("rb") as handle:
        digest = hashlib.file_digest(handle, "sha256").hexdigest()
    Path(f"{result}.sha256").write_text(f"{digest}  {result.name}\n", encoding="utf-8")


if __name__ == "__main__":
    bundle(Path(sys.argv[1]).resolve())
