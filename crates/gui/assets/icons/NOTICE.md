# Icon copyright and adaptation notices

The original toolbar and editor icons come from **Polished Map** by Rangi42 (Rangi) and contributors.
See the [resource files](https://github.com/Rangi42/polished-map/tree/8b9bdc2b8aac8c865809516c2123af69c498da0b/res)
at commit `8b9bdc2b8aac8c865809516c2123af69c498da0b`.
The Polished Map adaptations have the LGPL-3.0-only license.
See the original notices at the repository root and the license texts in `LICENSES/`.

## Fugue Icons

Copyright © 2013 Yusuke Kamiyamane.
The following icons use **Fugue Icons** under **Creative Commons Attribution 3.0 Unported**.

| Included stems | Original Fugue PNG stem |
|---|---|
| Help (NG) | question |
| Switch Mode (NG) | arrow-switch |
| Close (NG) | cross |
| Exit (NG) | door-open-out |
| Palettes (NG) | color |
| new | document |
| open | folder-open-document + arrow-000-small |
| load | blue-folder-open-document + modified arrow-000-small |
| load-palettes | folder-open-document + light-bulb-small |
| copy | document-copy |
| paste | clipboard-paste |
| save | disk-black |
| grid, grid-dark | grid |
| palettes (original XPM) | light-bulb |
| Edit Current Palettes (NG) | color-swatch |
| print | image-export |
| reload | arrow-circle |
| Undo (NG) | arrow-return-180-left |
| Redo (NG) | arrow-return-000-left |
| resize | arrow-in-out |
| resize-blockset (NG) | plus, adapted by Sylvie (Rangi42) |
| rulers | ruler |
| tileset | puzzle |
| Zoom In, Zoom Out | magnifier-zoom-in, magnifier-zoom-out |

See [the collection](https://p.yusukekamiyamane.com/) and the [CC BY 3.0 terms](https://creativecommons.org/licenses/by/3.0/).
The full text is in `LICENSES/CC-BY-3.0.txt`.
The author does not endorse this project by this attribution.
The LGPL does not replace the terms for Fugue.
The editor uses none of the logo or project icons with separate credits.

### Full-color variants

| Folder | Image size | Source |
|---|---|---|
| `fugue-1x/` | 16 × 16 | `icons-shadowless/` in [Fugue 3.5.6 by Yusuke Kamiyamane](https://p.yusukekamiyamane.com/icon/downloads/fugue-icons-3.5.6.zip) |
| `fugue-2x/` | 32 × 32 | [Shadowless Fugue 2× by Chris Billington](https://github.com/chrisjbillington/fugue-2x-icons/tree/17d919241568d93c506dcbadcd36551a95798ec8/icons-shadowless-2x) |

The PNG files match these sources with one exception in each folder.
The two sets keep the original copyright and CC BY 3.0 terms.
The project includes the [2× notice](../../../../LICENSES/fugue-2x-LICENSE-ICONS.md).
It contains no code from the 2× conversion tool.

Sylvie (Rangi42) supplied two sizes of `resize-blockset.png` on December 12, 2026.
She made the plus symbol blue and added the minus bar.
Polished Map NG uses the two PNG files without changes.
The original Polished Map `add-sub` XPM remains in the source inventory.

Polished Map NG combines folder images with an arrow, a double arrowhead or a light bulb.
These images identify Open, Load Events and Load Palettes.
The editor uses the two original Grid palettes and calculates the colors for disabled controls.

Above 100% scale, the editor uses the Scale2x rule for adjacent pixels on these original illustrations.

- Game Boy
- Blocks
- Events
- Change Tileset
- Change Roof
- Roof

The images keep the source palettes and the terms below.

### Original 16 × 16 adaptations

Polished Map changed the palettes, outlines and details of Fugue icons.
It removed shadows and used two levels of opacity.
The Open and Load icons combine a folder and document with an arrow.
Load changes the folder color and replaces the arrow shaft with a second chevron.
Load Palettes adds a small bulb and removes the fold from the document corner.
See `docs/assets.md` for the comparison of the components and masks.

The dark Grid colors first appeared in `530c963158fceb9d4836363d6d5e39d51019b616`.
Commit `5adf7d2bf85375c9b6a0207572804455e331427e` records the use of the zoom icon from Rangi's Tilemap Studio.

## Original Polished Map graphics

These drawings and bitmap letters keep their original credits under LGPL-3.0-only.
The source history identifies no separate asset or font for the letters, quadrants or plus-minus drawing.

- `ids`, `ids-dark`, `hex` and `hex-dark` contain fixed bitmap letters.
  The files contain no font.
- Rangi drew the four collision quadrants in `2086e18550ecfe88c764591eab2b56a015e7e87c`,
  "Use grid icons instead of arrows for collision quadrants".
  Their names are `coll-top-left`, `coll-top-right`, `coll-bottom-left` and `coll-bottom-right`.
  The four `-dark` variants first appeared in `530c963158fceb9d4836363d6d5e39d51019b616`.
- Rangi added the `priority` zigzag in `0a627967a3ff6e68ca062aef69184065e16a4efe`.
  Its 252 opaque RGB pixels match the 16 × 16 overlay from Polished Map++ commit `d090450b5649b5cfcc7645884d44f6414c3f0a96`.
  Only the four corners are transparent.
  This image uses no Fugue artwork.
- The `add-sub` drawing first appeared with the blockset resize controls in `e894ac84fa4dd3fe021ea63d0fd9483fbac37c02`.
  The file has the same bytes.
  See the component review in `docs/assets.md`.

## Remaining original toolbar artwork

These files match the original XPMs.

- `undo`, `redo`, `show`, `warp` and `gameboy`
- `change`, `blocks`, `blocks-dark`, `events`, `roof` and `change-roof`

The editor shows the full-color Fugue arrows for Undo and Redo.
The source includes the original two XPM files for reference.
The inventory records the Polished Map credits for all these files.

The project has no independent confirmation of the underlying third-party sources or rights.
It makes no claim that these files are original Polished Map NG artwork or Fugue images.
The repository LGPL grant does not replace other rights.
The identified Fugue components keep their separate CC BY 3.0 notices.

## Conversion and distribution

Polished Map NG keeps the original XPM files without changes.
It converts their 16 × 16 pixels to RGBA8 one row at a time.
It mixes gray and background colors for disabled icons at run time.

`docs/icon-inventory.json` gives source and pixel hashes, licenses and credits for each file.
`tools/icon_assets.py` checks or makes the RGBA files.
The same terms and credits apply to copies of the icons in screenshots.
Include this notice and the license texts with binary and source distributions.
