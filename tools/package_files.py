"""Files shared by the portable archives, desktop installers and Flatpak."""

import hashlib
import json
from pathlib import Path
import shutil


COMMAND = "polished-map-ng"
CLI = "polished-map"
DISPLAY_NAME = "Polished Map NG"


def write_checksum(artifact: Path) -> None:
    """Write a sha256sum-compatible sidecar after an artifact passes its checks."""
    with artifact.open("rb") as stream:
        digest = hashlib.file_digest(stream, "sha256").hexdigest()
    artifact.with_name(artifact.name + ".sha256").write_text(
        f"{digest}  {artifact.name}\n", encoding="utf-8", newline="\n")
    print(f"Packaged {artifact.name} ({artifact.stat().st_size:,} bytes)")


def stage_linux(package: Path, prefix: Path, desktop_id: str) -> None:
    """Lay out the checked Linux package under a Debian or Flatpak prefix."""
    info = json.loads((package / "BUILD-INFO.json").read_text(encoding="utf-8"))
    if info["profile"] != "ng" or info["target"] != "x86_64-unknown-linux-gnu":
        raise ValueError("Expected the x86-64 Linux NG archive")
    binaries = prefix / "bin"
    binaries.mkdir(parents=True)
    for name in (COMMAND, CLI):
        shutil.copy2(package / name, binaries / name)
    share = prefix / "share"
    desktop = share / "applications" / f"{desktop_id}.desktop"
    desktop.parent.mkdir(parents=True)
    entry = (package / f"{COMMAND}.desktop").read_text(encoding="utf-8")
    desktop.write_text(entry.replace(f"Icon={COMMAND}\n", f"Icon={desktop_id}\n"),
                       encoding="utf-8", newline="\n")
    icon = share / "icons/hicolor/256x256/apps" / f"{desktop_id}.png"
    icon.parent.mkdir(parents=True)
    shutil.copy2(package / f"{COMMAND}.png", icon)
    docs = share / "doc" / COMMAND
    docs.mkdir(parents=True)
    for item in package.iterdir():
        if item.name in {COMMAND, CLI, f"{COMMAND}.desktop", f"{COMMAND}.png"}:
            continue
        if item.is_dir():
            shutil.copytree(item, docs / item.name)
        else:
            shutil.copy2(item, docs / item.name)
