"""Make optional native installers from the files for a portable package."""

from pathlib import Path

from . import debian, macos, windows


def build_installer(package: Path, base: Path, info: dict) -> Path:
    """Use the same editor, CLI, guides and notices for each installation method."""
    builders = {
        "x86_64-pc-windows-msvc": windows.build,
        "x86_64-unknown-linux-gnu": debian.build,
        "aarch64-apple-darwin": macos.build,
        "x86_64-apple-darwin": macos.build,
    }
    return builders[info["target"]](package, base, info)
