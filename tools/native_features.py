"""Check headless dependencies and native GUI adapters without dev edges.

This verifies compile-time wiring, not OS clipboard or browser operation. Run
on each CI host, or supply --target to inspect another supported target graph.
"""
import argparse
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parents[1]


def run(*args):
    return subprocess.check_output(args, cwd=ROOT, text=True, encoding="utf-8")


def production_graph(crate, target):
    """Inspect a single entry point so GUI features cannot leak into headless checks."""
    graph = run(
        "cargo", "tree", "--locked", "-p", crate,
        "--target", target, "--edges", "normal,build", "--prefix", "none",
        "--format", "{p}|{f}",
    )
    packages = {}
    for line in graph.splitlines():
        package, features = line.split("|", 1)
        name = package.split()[0]
        packages.setdefault(name, set()).update(
            features.removesuffix(" (*)").split(",")
        )
    return packages, graph.splitlines()


CORE = "polished-map-core"
PROJECT = "polished-map-project"
CLI = "polished-map-cli"
HEADLESS = {CORE: {CORE}, PROJECT: {CORE, PROJECT}, CLI: {CORE, PROJECT, CLI}}
DESKTOP = {
    "polished-map-gui", "polished-map-platform", "egui", "egui-winit",
    "eframe", "winit", "wgpu", "wgpu-core", "wgpu-hal", "rfd", "arboard",
}


def headless_errors(crate, packages):
    """Core stays independent of file I/O. The CLI shares the project and core crates."""
    expected = HEADLESS[crate]
    errors = []
    if missing := expected.difference(packages):
        errors.append(f"{crate} missing: {', '.join(sorted(missing))}")
    if unexpected := DESKTOP.union(HEADLESS).difference(expected).intersection(packages):
        errors.append(f"{crate} unexpectedly includes: {', '.join(sorted(unexpected))}")
    return errors


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--target", help="Rust target triple (default: rustc host)")
    args = parser.parse_args()
    target = args.target or next(
        line.removeprefix("host: ")
        for line in run("rustc", "-vV").splitlines()
        if line.startswith("host: ")
    )
    errors = []
    for crate in HEADLESS:
        packages, _ = production_graph(crate, target)
        errors.extend(headless_errors(crate, packages))

    packages, entries = production_graph("polished-map-gui", target)
    required = {
        "eframe": {"clipboard", "links"},
        "egui-winit": {"clipboard", "arboard", "links", "webbrowser"},
        "arboard": {"image-data"},
        "webbrowser": set(),
    }
    if "linux" in target:
        required["egui-winit"].update({"smithay-clipboard", "wayland"})
        required["winit"] = {"wayland", "x11"}
        required["arboard"].add("wayland-data-control")
        required["image"] = {"png", "bmp"}
        required["smithay-clipboard"] = set()
    if "linux" in target and "sctk-adwaita" in packages.get("winit", set()):
        errors.append("Wayland opacity requires the adapted fallback client frame, not sctk-adwaita")
    pinned = {"winit": "0.30.13", "egui-winit": "0.37.0", "eframe": "0.37.0", "arboard": "3.7.0"}
    if "linux" in target:
        pinned["smithay-clipboard"] = "0.7.3"
    for name, version in pinned.items():
        pins = [line.split("|", 1)[0] for line in entries if line.startswith(name + " ")]
        if not pins or any(not entry.startswith(f"{name} v{version} ")
                              or f"/vendor/{name}-{version}" not in entry.replace("\\", "/")
                              for entry in pins):
            errors.append(f"{name} must use the audited local {version} native adapter")
    for name, features in required.items():
        if name not in packages:
            errors.append(f"Missing production dependency: {name}")
        elif missing := features - packages[name]:
            errors.append(f"{name} missing features: {', '.join(sorted(missing))}")
    if errors:
        raise SystemExit(f"Production dependency checks failed for {target}:\n" + "\n".join(errors))
    print(f"Verified headless core/project/CLI and production GUI adapters for {target}")


if __name__ == "__main__":
    main()
