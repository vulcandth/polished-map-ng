"""Build a Flatpak from a verified Linux package. Keep its release channel."""

import hashlib
import json
from pathlib import Path
import subprocess
import sys
import tarfile
import tempfile

from package_files import APP_ID, COMMAND, Build, stage_linux, write_checksum

RUNTIME = "25.08"


def stage(package: Path, build: Path) -> None:
    """Prepare a Flatpak from the existing binary without a second compiler SDK."""
    stage_linux(package, build / "files")
    (build / "metadata").write_text(
        f"[Application]\nname={APP_ID}\n"
        f"runtime=org.freedesktop.Platform/x86_64/{RUNTIME}\n"
        f"sdk=org.freedesktop.Sdk/x86_64/{RUNTIME}\n", encoding="utf-8")


def bundle(output: Path) -> None:
    archive, = output.glob(f"{COMMAND}-*-linux-x64.tar.gz")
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
        package = root / COMMAND
        info = json.loads((package / "BUILD-INFO.json").read_text(encoding="utf-8"))
        release = Build.from_info(info, "x86_64-unknown-linux-gnu")
        if archive.name != release.stem + "-linux-x64.tar.gz":
            raise ValueError("Linux archive name does not match the build")
        stage(package, build)
        # Projects can refer to adjacent directories and assembly files. Access to a single
        # document cannot cover all these files.
        subprocess.run(["flatpak", "build-finish", f"--command={COMMAND}",
                        "--share=ipc", "--socket=wayland", "--socket=fallback-x11",
                        "--device=dri", "--share=network", "--filesystem=home", build], check=True)
        for path in ["applications/" + APP_ID + ".desktop",
                     "icons/hicolor/256x256/apps/" + APP_ID + ".png"]:
            if not (build / "export/share" / path).is_file():
                raise ValueError(f"Missing Flatpak export: {path}")
        subprocess.run(["flatpak", "build-export", repo, build, release.channel], check=True)
        subprocess.run(["flatpak", "build-bundle",
                        "--runtime-repo=https://flathub.org/repo/flathub.flatpakrepo",
                        repo, result, APP_ID, release.channel], check=True)
        subprocess.run(["ostree", f"--repo={root / 'check'}", "init", "--mode=archive-z2"], check=True)
        subprocess.run(["flatpak", "build-import-bundle", root / "check", result], check=True)
    write_checksum(result)


if __name__ == "__main__":
    bundle(Path(sys.argv[1]).resolve())
