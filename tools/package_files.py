"""Files shared by the portable archives, desktop installers and Flatpak."""

from dataclasses import dataclass
import hashlib
import json
from pathlib import Path
import re
import shutil


APP_ID = (Path(__file__).resolve().parents[1] / "crates/gui/app-id.txt").read_text(encoding="utf-8").strip()
COMMAND = "polished-map-ng"
CLI = "polished-map"
DISPLAY_NAME = "Polished Map NG"


@dataclass(frozen=True)
class Build:
    """Use the same source revision and channel for all files in a distribution."""

    version: str
    commit: str
    commit_time: int
    development: bool

    def __post_init__(self):
        if not isinstance(self.version, str) or not re.fullmatch(
                r"(?:0|[1-9][0-9]*)(?:\.(?:0|[1-9][0-9]*)){2}", self.version):
            raise ValueError("Expected a three-part release version")
        if not isinstance(self.commit, str) or not re.fullmatch(r"[0-9a-f]{40}", self.commit):
            raise ValueError("BUILD-INFO needs a full source commit")
        if type(self.commit_time) is not int or self.commit_time <= 0:
            raise ValueError("Expected a source commit timestamp")
        if type(self.development) is not bool:
            raise ValueError("Expected a Boolean development flag")

    @property
    def channel(self) -> str:
        return "development" if self.development else "stable"

    @property
    def stem(self) -> str:
        revision = f"dev-{self.commit[:8]}" if self.development else self.version
        return f"{COMMAND}-{revision}"

    @property
    def source_archive(self) -> str:
        return self.stem + "-source.tar.gz"

    @classmethod
    def from_info(cls, info: dict, target: str | None = None):
        """Reject unrelated sources, mixed channels and incorrect target files."""
        if info.get("profile") != "ng" or info.get("target") != target:
            raise ValueError("Incorrect package profile or target")
        build = cls(info.get("version"), info.get("commit"), info.get("commit_time"),
                    info.get("development"))
        if info.get("source_archive") != build.source_archive:
            raise ValueError("Source archive name does not match the build")
        return build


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
