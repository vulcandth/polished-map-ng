# Application artwork

The maintainer supplied `cherry-tree-32.png` and `cherry-tree-48.png` on November 15, 2026.
Polished Map NG keeps the supplied PNG bytes.
Sylvie (Rangi42) supplied the gamma-correct reduction `cherry-tree-16.png` in [issue #59](https://github.com/vulcandth/polished-map-ng/issues/59).
`tools/application_assets.py` gives the SHA-256 hashes of the three files.

The Windows ICO contains frames of 16, 24, 32, 48, 64, 128 and 256 pixels.
The 16, 32 and 48 pixel frames keep the supplied pixels.
The other sizes use nearest-neighbor scaling of one complete tree.
The 64 × 64 window icon uses the 32 × 32 image at twice its size.
The About image uses the 48 × 48 source.

The Mac frames use the 32 and 48 pixel images.
A mask gives the grass rounded corners. A transparent margin leaves space for the application switcher.
The Polished Map ICO stays in the source for reference.

The selection of these images does not establish a license or change the underlying artwork rights.
Keep the [Polished Map artwork notice](../artwork/NOTICE.md) and the source record in `docs/assets.md`.
The selection does not include other game graphics.

`hashes.json` records the output files, including the Linux icon.
Run `python tools/application_assets.py` to test the files with the Python standard library.
To regenerate the files with `--write`, use Pillow 11.2.1. This operation also checks the ICO and ICNS frames.
