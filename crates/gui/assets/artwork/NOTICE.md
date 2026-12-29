# Original application and message artwork

Rangi42 (Rangi) and contributors supplied these images in [Polished Map](https://github.com/Rangi42/polished-map/tree/8b9bdc2b8aac8c865809516c2123af69c498da0b/res).
The [original repository license](https://github.com/Rangi42/polished-map/blob/8b9bdc2b8aac8c865809516c2123af69c498da0b/LICENSE.md)
and the project credits accompany this source.

| Original files | Description |
|---|---|
| `error.xpm`, `warning.xpm`, `success.xpm` | 48 × 48 message symbols |
| `app.xpm` | Original 48 × 48 About image. Its pixels match the 48 × 48 frame in the original ICO. |
| `app-icon.xpm` | Original 16 × 16 Linux icon |
| `app.ico` | Original Windows frames at 16, 24, 32, 48 and 64 pixels |

Remy Oukaour introduced the message symbols in `5b6e80603c3478b794fb6db89ed9967f48422093`.
The same author added the repository LGPL grant in `01a374288d3ba6261c978ac1d71f54eefae00a22`.
The reference revision keeps the original image bytes.

Polished Map NG uses the message symbols in dialogs.
The [application icon and About image](../application/NOTICE.md) use separate files.
The source keeps the original XPM and ICO files and the decoded RGBA8 pixels.
`docs/artwork-inventory.json` contains the hashes.
`tools/artwork_assets.py` verifies the images and can generate the decoded pixels again.

The original source of the underlying application artwork is uncertain.
Polished Map NG makes no claim of authorship or independent clearance of that artwork.
Attribution does not change the rights to the images.
No endorsement by upstream or any other rights holder is implied.

Keep this notice and the original license with source, binaries and snapshots that contain these images.
Keep the original files and inventory in the matching source archive.
