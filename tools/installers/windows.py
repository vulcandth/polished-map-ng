"""Compile Windows Setup for the current user. Exclude the compiler from the package."""

import os
from pathlib import Path
import subprocess


def build(package: Path, base: Path, info: dict) -> Path:
    output = base.with_name(base.name + "-setup.exe")
    display = info["version"]
    if info["development"]:
        display += "-dev-" + info["commit"][:8]
    subprocess.run([
        os.environ.get("NG_ISCC", "ISCC.exe"), "/Qp",
        f"/O{output.parent}", f"/F{output.stem}", f"/DPackageDir={package}",
        f"/DVersion={info['version']}", f"/DDisplayVersion={display}",
        str(Path(__file__).with_name("windows.iss")),
    ], check=True)
    return output
