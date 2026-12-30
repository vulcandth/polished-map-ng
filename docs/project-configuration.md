# Project configuration

Most projects need no configuration file.
The editor and the command line use the same project rules.

To change a rule, put `polished-map.cfg` in the project root.
Use UTF-8 JSON.
Specify version 1.
Omit each field that uses the usual search sequence.
Reopen the map after a change to this file.

```json
{
  "version": 1,
  "paths": {
    "graphics": "art/tilesets",
    "blocks": "data/{tileset}.blocks.bin",
    "attributes": "data/{tileset}.attributes.bin",
    "collisions": "data/{tileset}.collision.asm",
    "background": "colors/background.pal",
    "roofs": "colors/roofs.pal"
  },
  "background_sets": ["morn", "nite", "day", "custom", "indoor"],
  "roof_sets": ["custom", "morn", "day", "nite"],
  "tile_attribute_bit4": true
}
```

## Paths

An explicit project root has priority over the automatic search.
The nearest directory with a project marker or `polished-map.cfg` is the automatic root.
Each specified path replaces the usual candidates for that asset.
Use only paths inside the project.
Use a slash between directories.
Each pattern must contain `{tileset}` once in the file name.
The editor uses the complete tileset name.

| Field in `paths` | Value |
|---|---|
| `graphics` | Directory for tileset images and their components |
| `blocks` | Pattern for a `.bin`, `.bst` or `.cel` file |
| `attributes` | Pattern for a `.bin` file with one attribute byte per tile position |
| `palette_map` | Pattern for a classic `.asm` or `.inc` palette map |
| `collisions` | Pattern for a `.bin`, `.asm` or `.inc` collision file |
| `background` | File name for the default background `.pal` file |
| `roofs` | File name for the roof color `.pal` file |

Specify the paths for the actual file formats.
The editor still checks for conflicts between classic and attributed data.
A path change does not move or convert files.

The maximum configuration size is 64 KiB.
The maximum path length is 512 ASCII characters.
Use letters, digits, spaces, periods, hyphens and underscores in each name.
Do not use hidden directories, device names, empty components or parent paths.
The editor reports invalid paths, unknown settings and incorrect formats.

## Palette order

List the sets in file order.
The available names are `morn`, `day`, `nite`, `darkness`, `indoor` and `custom`.
Use each name a maximum of once per list.
Each background set has eight palettes.
Each roof group has one pair of colors for each entry in `roof_sets`.
Group zero comes first.

In the example, the fourth background set and first roof pair supply evening colors to Custom.
Dark keeps its previous colors.
The background list applies only to the default table.
Special and manual palette imports keep their usual rules.
The roof list has priority over **Options → Roof Palettes** for project imports.
Without a list, the editor uses the usual rule for that table.
The weather tables for palette swaps must have the same order as the specified tables.

## Tile attributes

Only an attributed project can use the `tile_attribute_bit4` option.
The default is `false`.
To keep a custom flag in each attribute, set this option to `true`.
In Edit Block, use **Custom bit 4** to set or clear the flag with the brush.
A dash keeps each original flag.
To restore the dash, right-click the checkbox.
This flag has no effect on hardware colors, flips, priority or bank selection.

Use **Options → VRAM Bank Order** to select the [tile sequence](compatibility.md#attributed-slots).
The editor stores that selection in its application settings.
