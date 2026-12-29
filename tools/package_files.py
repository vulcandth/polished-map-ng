"""Files shared by the portable archives, desktop installers and Flatpak."""

import hashlib
import json
from pathlib import Path
import shutil


APP_ID = (Path(__file__).resolve().parents[1] / "crates/gui/app-id.txt").read_text(encoding="utf-8").strip()
COMMAND = "polished-map-ng"
CLI = "polished-map"
DISPLAY_NAME = "Polished Map NG"


def write_checksum(artifact: Path) -> None:
    """Write a checksum file for sha256sum after the package passes its checks."""
    with artifact.open("rb") as stream:
        digest = hashlib.file_digest(stream, "sha256").hexdigest()
    artifact.with_name(artifact.name + ".sha256").write_text(
        f"{digest}  {artifact.name}\n", encoding="utf-8", newline="\n")
    print(f"Packaged {artifact.name} ({artifact.stat().st_size:,} bytes)")


def stage_linux(package: Path, prefix: Path) -> None:
    """Install the verified Linux files under the Debian or Flatpak prefix."""
    info = json.loads((package / "BUILD-INFO.json").read_text(encoding="utf-8"))
    if info["profile"] != "ng" or info["target"] != "x86_64-unknown-linux-gnu":
        raise ValueError("Expected the x86-64 Linux NG archive")
    binaries = prefix / "bin"
    binaries.mkdir(parents=True)
    for name in (COMMAND, CLI):
        shutil.copy2(package / name, binaries / name)
    share = prefix / "share"
    desktop = share / "applications" / f"{APP_ID}.desktop"
    desktop.parent.mkdir(parents=True)
    shutil.copy2(package / desktop.name, desktop)
    icon = share / "icons/hicolor/256x256/apps" / f"{APP_ID}.png"
    icon.parent.mkdir(parents=True)
    shutil.copy2(package / icon.name, icon)
    docs = share / "doc" / COMMAND
    docs.mkdir(parents=True)
    for item in package.iterdir():
        if item.name in {COMMAND, CLI, desktop.name, icon.name}:
            continue
        if item.is_dir():
            shutil.copytree(item, docs / item.name)
        else:
            shutil.copy2(item, docs / item.name)
