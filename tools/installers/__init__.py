"""Build optional native packages from the portable archive's staging tree."""

from pathlib import Path

from . import debian, macos, windows


def build_installer(package: Path, base: Path, info: dict) -> Path:
    """Use the same editor, CLI, documentation and notices on each install path."""
    builders = {
        "x86_64-pc-windows-msvc": windows.build,
        "x86_64-unknown-linux-gnu": debian.build,
        "aarch64-apple-darwin": macos.build,
        "x86_64-apple-darwin": macos.build,
    }
    return builders[info["target"]](package, base, info)
