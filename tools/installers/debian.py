"""Make an amd64 Debian package with dependencies from the two executables."""

from pathlib import Path
import shutil
import subprocess
import tempfile

from package_files import APP_ID, CLI, COMMAND, stage_linux


def dependencies(root: Path, prefix: Path) -> str:
    """Get the ABI requirements from the build host. Add the libraries that the application opens
    at runtime.
    """
    (root / "debian").mkdir()
    (root / "debian/control").write_text(
        f"Source: {COMMAND}\n\nPackage: {COMMAND}\nArchitecture: amd64\n", encoding="utf-8")
    result = subprocess.check_output(
        ["dpkg-shlibdeps", "-O", *(f"-e{prefix / 'bin' / exe}" for exe in (COMMAND, CLI))],
        cwd=root, encoding="utf-8")
    linked, = (line.removeprefix("shlibs:Depends=") for line in result.splitlines()
               if line.startswith("shlibs:Depends="))
    if not linked.strip():
        raise ValueError("No shared library dependencies found")
    desktop = ("libegl1", "libgl1", "libwayland-client0", "libwayland-cursor0",
               "libwayland-egl1", "libx11-6", "libx11-xcb1", "libxcursor1", "libxi6",
               "libxkbcommon-x11-0", "libxrandr2", "libfontconfig1")
    names = {dep.split()[0] for dep in linked.split(",")}
    return ", ".join([linked, *(dep for dep in desktop if dep not in names)])


def version(info: dict) -> str:
    """Sort development builds by commit time before the stable version."""
    if not info["development"]:
        return info["version"]
    stamp = info["commit_time"]
    if not isinstance(stamp, int) or stamp <= 0:
        raise ValueError("The Debian package needs a source commit timestamp")
    return f"{info['version']}~dev{stamp}+git{info['commit'][:8]}"


def build(package: Path, base: Path, info: dict) -> Path:
    if subprocess.check_output(["dpkg", "--print-architecture"], encoding="utf-8").strip() != "amd64":
        raise ValueError("Build the Debian package on an amd64 host")
    output = base.with_name(base.name + ".deb")
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        tree = root / "package"
        prefix = tree / "usr"
        stage_linux(package, prefix)
        docs = prefix / "share/doc" / COMMAND
        shutil.copy2(docs / "LICENSE.md", docs / "copyright")
        subprocess.run(["desktop-file-validate", prefix / f"share/applications/{APP_ID}.desktop"],
                       check=True)
        size = sum((p.stat().st_size + 1023) // 1024 for p in prefix.rglob("*") if p.is_file())
        (tree / "DEBIAN").mkdir()
        qualifier = " (development build)" if info["development"] else ""
        (tree / "DEBIAN/control").write_text(
            f"Package: {COMMAND}\nVersion: {version(info)}\n"
            "Section: graphics\nPriority: optional\nArchitecture: amd64\n"
            "Maintainer: Polished Map NG contributors <vulcandth@users.noreply.github.com>\n"
            f"Installed-Size: {size}\nDepends: {dependencies(root, prefix)}\n"
            "Recommends: curl, fonts-liberation, xdg-desktop-portal\n"
            "Homepage: https://github.com/vulcandth/polished-map-ng\n"
            f"Description: Polished Map NG map and tileset editor{qualifier}\n"
            " Includes the graphical editor, command-line tools, documentation and notices.\n",
            encoding="utf-8")
        subprocess.run(["dpkg-deb", "--root-owner-group", "-Zxz", "--build", tree, output],
                       check=True)
    return output
