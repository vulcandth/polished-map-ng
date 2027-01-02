# Polished Map NG

[![CI](https://github.com/vulcandth/polished-map-ng/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/vulcandth/polished-map-ng/actions/workflows/ci.yml)
[![Join the Polished Map NG Discord](https://img.shields.io/badge/Discord-Join-5865F2?logo=discord&logoColor=white)](https://discord.gg/nPUXg3PdcX)

Polished Map NG is a map and tileset editor for
[pokecrystal](https://github.com/pret/pokecrystal),
[pokegold](https://github.com/pret/pokegold),
[pokeyellow](https://github.com/pret/pokeyellow),
[pokered](https://github.com/pret/pokered) and
[Polished Crystal](https://github.com/Rangi42/polishedcrystal).
A classic tileset has a palette for each tile.
An attributed tileset has a palette and other attributes for each tile position in a block.

Polished Map NG is a Rust port of [Polished Map](https://github.com/Rangi42/polished-map)
by Rangi42. It uses [egui](https://github.com/emilk/egui) and eframe.

[**Download Polished Map NG**](https://github.com/vulcandth/polished-map-ng/releases)
for Windows, Linux or macOS. See [INSTALL.md](INSTALL.md) for installation instructions and source builds.
Keep a backup of your project before you edit it.
The downloads contain no game data.

Open a `.blk` or `.ablk` map from your project. Use the menus, toolbar and **Help** window to learn about the editor.

| Mouse control | Blocks mode | Events mode | Edit Block | Edit Tileset |
|---|---|---|---|---|
| Click or drag | Place blocks | Drag an event or a palette swap boundary | Place tiles | Paint pixels |
| Middle drag | Scroll the map | Scroll the map | Scroll the tile sheet | Scroll the tile sheet |
| Ctrl+scroll | Zoom the map | Zoom the map | | |
| Right-click | Select a block | Edit an event or palette swap bounds | Select a tile | Select a hue |
| Shift+right-click | Select and edit a block | | | |
| Double-click | | Open the event script | | |
| Ctrl+click | Replace blocks | | Place 2x2 | Replace a hue |
| Shift+click | Flood fill | Follow a warp | Place 2/2 | Flood fill |
| Ctrl+Shift+click | | | Place 4x4 | |
| Alt+click | Swap blocks | | Place 2+2 | Swap hues |
| Alt+Shift+click | | | Place 4+4+4+4 | |
| Ctrl+Alt+click | | | Place 2-2 | |
| Ctrl+Alt+Shift+click | | | Place 4-4-4-4 | |

On macOS, use Command for Ctrl and Option for Alt in this table.
To edit a block from the sidebar, right-click it.
The [editing guide](docs/usage.md#edit-block) explains the tile patterns.
See also the [keyboard shortcuts](docs/menus.md) and the [experimental command line](docs/cli.md).

## License and credits

The [code license](LICENSE.md) is LGPL-3.0-only. Other terms apply to the [artwork](docs/assets.md).
The editor uses [artwork from Polished Map](crates/gui/assets/artwork/NOTICE.md)
and adaptations of [Fugue Icons](crates/gui/assets/icons/NOTICE.md)
by [Yusuke Kamiyamane](https://p.yusukekamiyamane.com/)
under [CC BY 3.0](https://creativecommons.org/licenses/by/3.0/).
See [NOTICE.md](NOTICE.md) for credits and the [contributor guide](CONTRIBUTING.md) for development information.

![Cherrygrove City in Polished Map NG with the block sidebar, grid and event markers](docs/images/editor.png)

Cherrygrove City from [Polished Crystal](https://github.com/Rangi42/polishedcrystal).
