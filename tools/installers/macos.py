"""Make a Mac disk image from the signed application in the portable package."""

import filecmp
from pathlib import Path
import shutil
import subprocess
import tempfile

from package_files import CLI, DISPLAY_NAME


APP = DISPLAY_NAME + ".app"
EXTRAS = "CLI and documentation"


def stage(package: Path, contents: Path) -> None:
    """Keep the signed bundle unchanged and the related files together."""
    shutil.copytree(package / APP, contents / APP)
    shutil.copytree(package, contents / EXTRAS, ignore=shutil.ignore_patterns(APP))
    (contents / "Applications").symlink_to("/Applications", target_is_directory=True)


def verify(package: Path, mounted: Path) -> None:
    if (mounted / "Applications").readlink() != Path("/Applications"):
        raise ValueError("Disk image has an incorrect Applications link")
    for original in package.rglob("*"):
        if original.is_file():
            relative = original.relative_to(package)
            folder = mounted if relative.parts[0] == APP else mounted / EXTRAS
            if not filecmp.cmp(original, folder / relative, shallow=False):
                raise ValueError(f"Disk image changed {relative}")
    subprocess.run(["codesign", "--verify", "--deep", "--strict", mounted / APP], check=True)
    subprocess.run([mounted / EXTRAS / CLI, "--help"], check=True, stdout=subprocess.DEVNULL)


def build(package: Path, base: Path, info: dict) -> Path:
    output = base.with_name(base.name + ".dmg")
    with tempfile.TemporaryDirectory() as tmp:
        contents, mounted = Path(tmp) / "contents", Path(tmp) / "mounted"
        stage(package, contents)
        mounted.mkdir()
        subprocess.run(["hdiutil", "create", "-volname", DISPLAY_NAME, "-srcfolder", contents,
                        "-format", "UDZO", "-fs", "HFS+", output], check=True)
        subprocess.run(["hdiutil", "verify", output], check=True)
        subprocess.run(["hdiutil", "attach", "-readonly", "-nobrowse", "-noautoopen",
                        "-mountpoint", mounted, output], check=True)
        try:
            verify(package, mounted)
        finally:
            subprocess.run(["hdiutil", "detach", mounted], check=True)
    return output
