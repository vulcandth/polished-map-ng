"""Validate the icon sources. Decode the supplied XPM images to RGBA8.

The inventory identifies each image and its source. The check uses no external checkout,
network or third-party Python packages.
Use --write to generate only the RGBA files from the verified XPM data.
See crates/gui/assets/icons/NOTICE.md for licenses and changes.
"""
import argparse
import hashlib
import json
from pathlib import Path
import re

ROOT = Path(__file__).resolve().parents[1]
ASSETS = ROOT / "crates/gui/assets/icons"


def decode(data, size=(16, 16)):
    lines = re.findall(r'^"(.*)"[,]?\r?$', data.decode("ascii"), re.M)
    width, height, colors, cpp = map(int, lines[0].split())
    if (width, height) != size or cpp != 1:
        raise ValueError("Expected the recorded dimensions and one-character XPM subset")
    palette = {}
    for line in lines[1:colors + 1]:
        if not re.fullmatch(r". c (None|#[0-9a-fA-F]{6})", line):
            raise ValueError("Unexpected XPM color")
        color = line[4:]
        palette[line[0]] = bytes(4) if color == "None" else bytes.fromhex(color[1:]) + b"\xff"
    rows = lines[colors + 1:]
    if len(rows) != height or any(len(row) < width for row in rows):
        raise ValueError("Incorrect XPM row dimensions")
    # The last row of two source XPM files exceeds the specified width by one character. Read
    # only the specified width as FLTK does.
    return b"".join(palette[pixel] for row in rows for pixel in row[:width])


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--write", action="store_true")
    args = parser.parse_args()
    inventory = json.loads((ROOT / "docs/icon-inventory.json").read_text(encoding="utf8"))
    for scale in ("1x", "2x"):
        fugue = inventory[f"fugue_{scale}_sha256"]
        sources = {p.name: p for p in (ASSETS / f"fugue-{scale}").glob("*.png")}
        if scale == "2x":
            sources["LICENSE-ICONS.md"] = ROOT / "LICENSES/fugue-2x-LICENSE-ICONS.md"
        if sources.keys() != fugue.keys():
            raise ValueError(f"Fugue {scale} files must exactly match the reviewed inventory")
        for name, path in sources.items():
            if hashlib.sha256(path.read_bytes()).hexdigest() != fugue[name]:
                raise ValueError(f"Fugue {scale} hash mismatch: {name}")
        print(f"Verified {len(sources)} Fugue {scale} files")
    imported = [item for item in inventory["icons"] if item.get("distribution")]
    expected = {Path(item["file"]).name for item in imported}
    if {p.name for p in ASSETS.glob("*.xpm")} != expected:
        raise ValueError("Imported XPM files must exactly match the reviewed inventory")
    for item in imported:
        source = ASSETS / Path(item["file"]).name
        data = source.read_bytes()
        if hashlib.sha256(data).hexdigest() != item["xpm_sha256"]:
            raise ValueError(f"Original XPM hash mismatch: {source.name}")
        pixels = decode(data)
        if hashlib.sha256(pixels).hexdigest() != item["rgba_sha256"]:
            raise ValueError(f"Decoded pixel hash mismatch: {source.name}")
        output = source.with_suffix(".rgba")
        if args.write:
            output.write_bytes(pixels)
        elif output.read_bytes() != pixels:
            raise ValueError(f"Rebuild RGBA pixels with --write: {output.name}")
    if {p.stem for p in ASSETS.glob("*.rgba")} != {Path(n).stem for n in expected}:
        raise ValueError("Unexpected RGBA assets")
    print(f"Verified {len(imported)} attributed XPM sources and {len(imported) * 256} RGBA pixels")


if __name__ == "__main__":
    main()
