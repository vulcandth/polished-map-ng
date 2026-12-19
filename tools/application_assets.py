"""Package the maintainer-supplied single-tree artwork for desktop applications.

Regeneration requires Pillow 11.2.1. Normal verification is standard-library-only.
Original attachments remain byte-for-byte intact; scaling uses nearest-neighbor
pixels, never repetition/tiling of the complete image.
"""
import argparse
import hashlib
import json
from pathlib import Path
import struct

ROOT = Path(__file__).resolve().parents[1]
DEST = ROOT / 'crates/gui/assets/application'
SOURCES = {
    16: ('cherry-tree-16.png', '5905bbd5318a995aebb3c4a46353bc2dea202bcfd80f7db6b96ca3bed765e48e'),
    32: ('cherry-tree-32.png', '2c0a1476fe6e23d8be72eb7bb9f0c099b1fa609727fd267e7628fb272c7290cf'),
    48: ('cherry-tree-48.png', '27b41271b2f8eb3b6ec8800b0cf0b21c8f6840902910f379c97fa86f82b3b10f'),
}
ICON_SIZES = (16, 24, 32, 48, 64, 128, 256)
# Use the Retina representations for 16 and 32 pt. Separate small 1× PNGs
# decode incorrectly in iconutil even when Pillow reads them back unchanged.
MAC_FRAMES = {
    b'ic11': 32, b'ic12': 64,
    b'ic07': 128, b'ic13': 256, b'ic08': 256, b'ic14': 512,
    b'ic09': 512, b'ic10': 1024,
}
OUTPUTS = {'app.ico', 'app.icns', 'app.png', 'window.rgba', 'about.rgba'}


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def frames():
    from PIL import Image
    originals = {size: Image.open(DEST / name).convert('RGBA') for size, (name, _) in SOURCES.items()}
    result = {}
    for size in sorted(set(ICON_SIZES) | {512, 1024}):
        # Preserve all supplied sizes exactly, including Sylvie's 16px reduction.
        source = originals.get(size, originals[32 if size == 64 else 48])
        result[size] = source.resize((size, size), Image.Resampling.NEAREST)
    return result


def mac_frame(image):
    """Fit the grass to the Mac tile while leaving the switcher inset outside it."""
    from PIL import Image, ImageDraw
    size = image.width
    margin = round(size * 100 / 1024)
    side = size - 2 * margin
    # A square inside the inset gets shrunk onto a second, light tile on
    # macOS 26. Antialias just the corner mask, keeping the pixel art sharp.
    edge = side * 4
    mask = Image.new('L', (edge, edge))
    ImageDraw.Draw(mask).rounded_rectangle((0, 0, edge - 1, edge - 1),
                                           radius=round(edge * 0.225), fill=255)
    tile = image.resize((side, side), Image.Resampling.NEAREST)
    tile.putalpha(mask.resize(tile.size, Image.Resampling.BOX))
    canvas = Image.new('RGBA', image.size)
    canvas.paste(tile, (margin, margin))
    return canvas


def verify_mac(data):
    """Check the shipped ICNS slots and PNG dimensions even without Pillow."""
    assert data[:4] == b'icns' and len(data) == int.from_bytes(data[4:8], 'big')
    offset = 8
    frames = {}
    while offset < len(data):
        tag, length = struct.unpack_from('>4sI', data, offset)
        assert 8 <= length <= len(data) - offset
        if tag != b'TOC ':
            payload = data[offset + 8:offset + length]
            assert tag not in frames and payload.startswith(b'\x89PNG\r\n\x1a\n')
            width, height = struct.unpack_from('>II', payload, 16)
            assert width == height
            frames[tag] = width
        offset += length
    assert frames == MAC_FRAMES, frames


def write_mac(images):
    from PIL import Image
    mac = {size: mac_frame(images[size]) for size in sorted(set(MAC_FRAMES.values()))}
    mac[1024].save(DEST / 'app.icns', append_images=list(mac.values()))
    with Image.open(DEST / 'app.icns') as icon:
        for representation in icon.info['sizes']:
            image = icon.icns.getimage(representation).convert('RGBA')
            size = image.width
            assert image.tobytes() == mac[size].tobytes()
            inset = round(size * 100 / 1024)
            assert image.getbbox() == (inset, inset, size - inset, size - inset)
            assert image.getpixel((inset, inset))[3] == 0
            assert image.getpixel((inset, size // 2))[3] == 255


def write():
    images = frames()
    images[256].save(DEST / 'app.ico', sizes=[(s, s) for s in ICON_SIZES],
                     append_images=[images[s] for s in ICON_SIZES])
    # Pillow leaves PNG-frame color planes unspecified (zero). Windows rc.exe
    # records one plane in RT_GROUP_ICON; write that explicitly so the ICO and
    # executable resource metadata match as well as their image payloads.
    ico = bytearray((DEST / 'app.ico').read_bytes())
    for index in range(len(ICON_SIZES)):
        struct.pack_into('<H', ico, 6 + index * 16 + 4, 1)
    (DEST / 'app.ico').write_bytes(ico)
    from PIL import Image
    write_mac(images)
    images[256].save(DEST / 'app.png')
    (DEST / 'window.rgba').write_bytes(images[64].tobytes())
    (DEST / 'about.rgba').write_bytes(images[48].tobytes())
    # Check the container writer actually used every supplied frame rather than
    # silently regenerating small representations from its largest image.
    with Image.open(DEST / 'app.ico') as icon:
        assert icon.ico.sizes() == {(s, s) for s in ICON_SIZES}
        for size in ICON_SIZES:
            assert icon.ico.getimage((size, size)).convert('RGBA').tobytes() == images[size].tobytes()
    hashes = {name: digest(DEST / name) for name in sorted(OUTPUTS)}
    (DEST / 'hashes.json').write_text(json.dumps(hashes, indent=2) + '\n', encoding='utf-8', newline='\n')


def verify():
    for name, expected in SOURCES.values():
        assert digest(DEST / name) == expected, f'Supplied artwork changed: {name}'
    hashes = json.loads((DEST / 'hashes.json').read_text(encoding='utf-8'))
    assert hashes.keys() == OUTPUTS, 'Incomplete application icon inventory'
    for name, expected in hashes.items():
        assert digest(DEST / name) == expected, name
    verify_mac((DEST / 'app.icns').read_bytes())
    assert (DEST / 'window.rgba').stat().st_size == 64 * 64 * 4
    assert (DEST / 'about.rgba').stat().st_size == 48 * 48 * 4
    print('Verified application assets derived from the supplied single-tree images.')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--write', action='store_true')
    args = parser.parse_args()
    if args.write:
        write()
    verify()
