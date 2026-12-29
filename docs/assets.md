# Asset sources and terms

[NOTICE.md](../NOTICE.md) gives the project credits.
The code license is LGPL-3.0-only. The artwork, fonts and other material can have different terms.
A source hash identifies the file. It gives no evidence of permission for redistribution.
See [the release review](https://github.com/vulcandth/polished-map-ng/issues/175) for items with incomplete evidence.

## Application and dialog artwork

| Item | Source and use |
|---|---|
| Application icon and About image | [Three cherry tree images](../crates/gui/assets/application/NOTICE.md) at 16, 32 and 48 pixels |
| Error, warning and success symbols | [Polished Map artwork](../crates/gui/assets/artwork/NOTICE.md) at 48 pixels |
| Polished Map application images and Windows ICO | [Reference inventory](artwork-inventory.json) in the source archive |
| Toolbar and menu icons | [Icon notice](../crates/gui/assets/icons/NOTICE.md) and [component inventory](icon-inventory.json) |

The editor shows one tree.
The Windows executable has seven icon sizes.
On macOS, the bundle uses a rounded tile with transparent margins.
The window fallback has 64 × 64 pixels. The About image has 48 × 48 pixels.

The source archive includes the Polished Map ICO and About XPM for comparison.
[Application tests](https://github.com/vulcandth/polished-map-ng/issues/26) cover the actual system icons.

## Command icons

The inventory covers the 42 XPM references in `src/icons.h` of Polished Map.
The source archive keeps 41 images. A blank menu entry needs no image.
The editor uses the grid colors from Polished Map.
The [icon notice](../crates/gui/assets/icons/NOTICE.md) identifies the active replacements and the reference XPM files.

Fugue Icons are copyright © 2013 Yusuke Kamiyamane, under [CC BY 3.0](../LICENSES/CC-BY-3.0.txt).
The [Fugue 3.5.6 archive](https://p.yusukekamiyamane.com/icon/downloads/fugue-icons-3.5.6.zip)
has SHA-256 `59d54804343b9add8c96ea03bfb2fa3ff48f692459cf426c920a5612e771c37a`.
Its terms have exceptions for some project and logo icons.
The [2× source](../upstream.lock.toml) has its [own notice](../LICENSES/fugue-2x-LICENSE-ICONS.md).

The PNG inventory lists 24 files at 1× and 26 at 2×.
Each set includes the blue Resize Blockset image from Sylvie (Rangi42).
For the application artwork and some command icons from Polished Map, the records do not establish the underlying artwork rights.
Keep the source credits and the limits in the notices.

### Open, Load and Load Palettes composite review

The comparison uses the Polished Map XPM files and components in the Fugue archive.

| Command | Evidence |
|---|---|
| Open | The arrow has the same 28 mask pixels as `arrow-000-small` at (4, 3), for alpha above 127. |
| Load | The common base has 222 matching pixels after three folder color substitutions. The arrow has a second point. |
| Load Palettes | The folder strip has 112 pixels. The bulb has 32 matching mask pixels at (3, 1), for alpha above 74. |

The [comparison tool](../tools/icon_components.py) checks the archive hash and the component masks.
The review also uses the source history and credits.

The XPM decoder reads only the specified row width. Two rows have more characters than the specified width.
The decoder sets the RGB channels of transparent pixels to zero.
For disabled icons, the luminance formula from Polished Map is `(31r + 61g + 8b) / 100`.
The next operation averages this gray value with the background.

## Event markers and priority

The [warp label code](../crates/core/src/warp_label.rs) uses sixteen masks with seven rows each.
They come from the 80 × 7 digit image in [event.cpp](https://github.com/Rangi42/polished-map/blob/8b9bdc2b8aac8c865809516c2123af69c498da0b/src/event.cpp).
Rangi added the image in [8f457b6](https://github.com/Rangi42/polished-map/commit/8f457b682f35388bb143cfd7c36fc6c109b30898).
The [reference tool](../tools/warp_id_oracle.py) checks the source data.
The decoded image has 402 white pixels and 158 black pixels.

| Digit data | SHA-256 |
|---|---|
| PNG | `fc499957baba4177147b982f080dca61d199886b06d85a7fff1748a69678ac6e` |
| RGB | `9d7ffc2e0b04273bb9dcaaf74d99b2f19a3d7aa1d554b127f68450a3278b9484` |

The editor draws the twelve event textures and Game Boy guide with rectangles. It uses the reference color and alpha values.
The [priority code](../crates/core/src/priority.rs) uses a different pattern for each size.
Rangi introduced the patterns in [Polished Map++](https://github.com/Rangi42/polished-map/commit/d090450b5649b5cfcc7645884d44f6414c3f0a96)
and [Polished Map](https://github.com/Rangi42/polished-map/commit/0a627967a3ff6e68ca062aef69184065e16a4efe).
The adaptations keep the upstream LGPL-3.0-only attribution.

| Buffer | Size | Source PNG SHA-256 |
|---|---|---|
| small | 8×8 | `19c7a689eed9e04b090fb16ff9cfc00c9c58b8123b1a11c8cd8c7bbb8a3085e6` |
| large | 16×16 | `eaee27e74a3b6c0edb1695a4023ab9171a99043a4b238e892f01539e6cd25f92` |
| chip | 24×24 | `6bf3dfe075b20ed46a9c714a101d4885f4617b0bce1ed1f0c0679e9c4e3534c3` |

The [priority reference tool](../tools/priority_oracle.py) compares the RGBA channels of all 896 pixels.
The editor draws selection borders above the overlay.
Tile copies on the clipboard do not include the overlay.

## Fonts

The Mac shortcut labels use [Noto Sans Symbols 2](../crates/gui/assets/fonts/NOTICE.md).
Keep the [OFL-1.1 text](../LICENSES/egui-fonts/NotoSansSymbols2-OFL.txt) and the notices for the bundled egui fonts.
The editor uses installed system fonts where available.
Packages do not include copies of those system fonts.
See [Print and fonts](compatibility.md#print-and-fonts) for substitutions.

## Help

The [Help notice](../crates/gui/assets/help/NOTICE.md) identifies the two reference manuals and their license.
The source contains the C++ literals from these manuals and four reference documents.
The [Help tool](../tools/help_assets.py) also converts `ng-help.html` to `ng.json`.
The editor embeds only this last document. It selects the instructions and shortcuts for the current platform.

## Verification

Run these checks from the repository root.

```text
python tools/application_assets.py
python tools/artwork_assets.py
python tools/icon_assets.py
python tools/font_assets.py
python tools/help_assets.py
```

The commands test the files without a network connection.
For the optional component check, use Pillow and the source archive.

```text
python tools/icon_components.py --archive .scratch/fugue-icons-3.5.6.zip
```

## Polished Crystal fixture policy

[upstream.lock.toml](../upstream.lock.toml) specifies the test projects and revisions.
Keep the test copies in the ignored `.reference/` folder.
The review of [Polished Crystal](https://github.com/Rangi42/polishedcrystal/tree/1226ea17bb0bdf5de1bad706a688fe89af573981)
found no general license for game artwork. Its `tools/bsp/LICENSE` applies to a tool.
Exclude the game files and test images from Git, packages and test uploads.

## README screenshot

The [README image](images/editor.png) shows `maps/CherrygroveCity.ablk` from [Polished Crystal](https://github.com/Rangi42/polishedcrystal)
by Rangi42 and contributors, based on Pokémon Crystal.
The editor rendered the dark theme with Day palettes, grid and events on Windows at 2× scale.
The image came from an offscreen render.

The project permits this single image in the source documentation.
The exception gives no permission to distribute the project files.
The LGPL code license does not give rights to the game artwork.
