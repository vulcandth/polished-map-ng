# Experimental command line

The `polished-map` command-line interface (CLI) works without a window, display server or GPU.
Map and graphics commands use classic storage. Event commands use the full event catalog.
The CLI cannot edit attributed block files. See [compatibility](compatibility.md) for the file formats.
For custom asset paths, see [Project configuration](project-configuration.md).

Use [INSTALL.md](../INSTALL.md) to install or build the CLI.
The examples assume that `polished-map` is on your search path.
In a Git checkout, you can replace `polished-map` with `cargo run -p polished-map-cli --locked --`.

```text
polished-map --help
polished-map edit --help
```

## Input and output

Replace the sample paths and asset names with those of a project copy.
Save each example array as a UTF-8 JSON file with the specified name.
The limit for a command file is 4 MiB.

A successful command returns a JSON object with `schema_version`, `ok: true` and `result`.
An execution error gives `ok: false`, `error.code` and `error.message`.
The current schema version is 1. The interface is experimental.
Help and argument errors use text. Examine the exit status before you read JSON.

### Preview an edit

1. Inspect the file. Examine the dimensions, IDs or event indices.
2. Run the edit command without `--apply`.
3. Examine the result and any output paths.
4. Replace the hash placeholder in the example with the applicable result value.
5. Run the same command with `--apply` and the hash options.

A preview changes no files. The table gives the input check for each write.

| Command | Value for `--expected-hash` |
|---|---|
| `edit` | Optional. Use `result.map.content_hash` from `inspect`. |
| `edit-blockset` | Optional. Use `result.content_hash` from `inspect-blockset`. |
| `edit-tileset`, `edit-roof`, `edit-palettes` | Required for a write. Use `result.previous_hash` from the preview. |
| `edit-events` | Required for a write. Use `result.previous_hash` from the preview or `result.edit_hash` from inspection. |

For `create`, `save-as` and explicit output files, examine `result.previous_output_hash`.
To replace an existing destination, supply that value with `--expected-output-hash`.
An output hash does not check the input file.
If a conflict occurs, inspect the files again before a new preview.

## Maps

The examples use a 4 × 4 map and a tileset with block ID 1.
The filename gives the dimensions and tileset.
If the editor cannot find the dimensions, supply `--width` and `--height` in blocks.

Save this example as `edits.json`.

```json
[{"op":"paint","points":[{"x":2,"y":3}],"block":1}]
```

```text
polished-map inspect Town.4x4.demo.blk
polished-map edit Town.4x4.demo.blk --commands edits.json
polished-map edit Town.4x4.demo.blk --commands edits.json --apply --expected-hash MAP_HASH
```

Other map operations are `fill`, `replace`, `swap` and `resize`.
For a resize, use a command such as `{"op":"resize","width":5,"height":4,"anchor":"center"}`.
The nine anchors control the position of the old map.
New cells contain block 0.
A CLI map edit changes only the map file.
Also examine event positions, dimension constants and dimensions in the filename.

### Create a map or save a copy

```text
polished-map create --root . --width 4 --height 4 --output New.4x4.blk
polished-map save-as Town.4x4.demo.blk --output Copy.4x4.demo.blk
```

Add `--apply` to write the file.
Use `save-as` with a binary `.blk` destination for an assembly `.map` input.

### Render a PNG image

`render` writes a new PNG file immediately.
It rejects an existing output path. Use a new path for each test.

```text
polished-map render Town.4x4.demo.blk --root . --tileset demo --output map.png
polished-map render Town.4x4.demo.blk --root . --palette nite --roof demo --output night.png
polished-map render Town.4x4.demo.blk --root . --print-grid --print-ids --print-events --events-file Town.asm --print-warp-ids --output print.png
```

| Option | Effect |
|---|---|
| `--allow-256` | Permits the expanded classic tile range. |
| `--palette` | Selects `morn`, `day`, `nite`, `darkness`, `indoor` or `custom`. |
| `--roof` | Selects a roof by name from `gfx/tilesets/roofs`. |
| `--print-grid`, `--print-ids`, `--print-priority` | Adds each selected overlay. |
| `--print-dark`, `--print-hex` | Selects the dark grid or hexadecimal block IDs. |
| `--print-events` | Adds events. Use `--events-file` for an explicit script. |
| `--print-warp-ids` | Adds warp IDs if events are visible. A warp keeps the number base of its coordinates. |

For labels, the CLI looks for installed fonts. Linux uses Fontconfig.
For reproducible results, supply `--print-mono-font` and `--print-sans-font` together.
Each file must contain a suitable TTF or OTF face at index 0.
The print result identifies the fonts and substitutions.

### PNG input

By default, the host determines PNG behavior.
Use `--png-platform windows` or `--png-platform unix` for a specified result.
The option applies to `render` and to tileset and roof commands.
Keep the same value for the preview and the write.

The decoder discards the low byte of each 16-bit sample.
Windows mode sets RGB to zero for fully transparent pixels in expanded RGBA data.
Unix mode keeps those RGB values. The result gives the selected `png_platform`.

## Blocksets and collisions

Save this example as `blocks.json`.
The brush uses a 2 × 2 pattern.

```json
[{"op":"paint","block":0,"at":{"x":0,"y":0},"tile":0,"brush":{"ctrl":true}}]
```

```text
polished-map inspect-blockset data/tilesets/demo_metatiles.bin
polished-map edit-blockset data/tilesets/demo_metatiles.bin --commands blocks.json --output copy.bin
```

The operations are `set`, `paint`, `copy`, `swap`, `resize` and `set_collisions`.
For collision data, supply `--collisions` with the assembly or binary file.
Copy, swap and resize also change the related collision rows.
For a `.CEL` import, specify a binary output file.

For assembly data, use a command such as
`{"op":"set_collisions","block":0,"collision":{"format":"asm","values":["FLOOR","FLOOR","WALL","WALL"]}}`.
For binary data, use `"format":"binary"` with four byte values.

- For an input check, use `--expected-collision-hash` with `result.collision_hash`.
- For a paired copy, supply `--output` and `--output-collisions`.
- To replace a collision file, use `--expected-output-collision-hash` with `result.previous_output_collision_hash`.

## Tilesets

Save this example as `tiles.json` for a color tileset.

```json
[
  {"op":"paint","tile":0,"points":[{"x":0,"y":0}],"hue":2},
  {"op":"palette","tile":0,"palette":3}
]
```

```text
polished-map inspect-tileset demo --root .
polished-map edit-tileset demo --root . --commands tiles.json
polished-map edit-tileset demo --root . --commands tiles.json --apply --expected-hash TILE_HASH
```

The pixel operations are `paint`, `fill`, `replace`, `swap_hues` and `import_rgb`.
The other operations are `palette`, `set`, `copy`, `swap` and `delete`.
Hues 0, 1, 2 and 3 mean white, dark gray, light gray and black, in that sequence.
Palette IDs are 0 to 7. Bit 7 sets priority.

The preview gives the draft and `planned_outputs`.
The hash includes the observed files, block definitions, paths and options.
Keep `--allow-256`, `--monochrome` and the PNG mode the same for the write.

## Roofs

Save this example as `roof.json`.

```json
[{"op":"paint","tile":6,"points":[{"x":0,"y":0}],"hue":2}]
```

```text
polished-map inspect-roof demo --root .
polished-map edit-roof demo --root . --commands roof.json
polished-map edit-roof demo --root . --commands roof.json --apply --expected-hash ROOF_HASH
```

Roof indices 0 to 8 follow the sequence in the file. The GUI shows the last row at the top.
Use the tileset operations except `palette` and `delete`.
The roof PNG contains only pixels.
The check includes the source, output and PNG mode.

## Palette colors

Save this example as `colors.json`.

```json
[{"op":"hex","slot":{"set":"day","palette":6,"hue":2},"value":"037ff9"}]
```

```text
polished-map inspect-palettes colors.pal
polished-map edit-palettes colors.pal --commands colors.json --output edited.pal
polished-map edit-palettes colors.pal --commands colors.json --output edited.pal --apply --expected-hash COLOR_HASH
```

A slot uses a palette set, a palette number and a hue.
Palette numbers 0 to 7 select game colors. Number 8 selects monochrome colors.

`set_rgb` and `hex` keep all eight bits of each channel.
`channel` uses 0 to 31. `copy` reduces colors to five bits per channel. `swap` keeps all eight bits.

The preview includes all six sets and the `export_rgb` text.
For an export, specify `--output`. It writes five-bit channels without a change to the draft.
Use `--monochrome` to export only the monochrome palettes.

## Events

Save this example as `events.json` for a script with at least one event.

```json
[{"op":"move","index":0,"x":4,"y":7}]
```

```text
polished-map inspect-events Town.asm
polished-map edit-events Town.asm --commands events.json
polished-map edit-events Town.asm --commands events.json --apply --expected-hash EVENT_HASH
```

Inspection gives source lines, macro types, warp IDs and destinations.
Event indices start at 0. Warp IDs start at 1.
Edits use 16-pixel cells and a range of −6 to 249.
An `object_event` can have a signed source coordinate from −128 to −7.
Inspection includes these objects.
Translation keeps their original lines.
To put an object on the map, use `move` with both coordinates in the edit range.
The parser accepts decimal, `$` hexadecimal and `%` binary literals for supported coordinates.

`edit` can change existing `prefix` and `suffix` fields.
`translate` uses `block_dx` and `block_dy` in 32-pixel blocks.
It doubles the offsets and limits each result to the coordinate range.
It does not resize a map.

The event edit hash checks the file and event sequence.
`content_hash` checks only the file bytes.
After a version change, examine the indices again.
A save keeps unrelated assembly text, indentation and line endings.

## File recovery

Each command has its own write checks.
A series of commands does not have a common rollback.
Use the following command to inspect a project after an interruption.

```sh
polished-map recover PROJECT
```

The `journals` array contains each recovery directory and its files.
The search skips hidden subdirectories and links.
The limits are 8,192 folders, 48 levels, 200,000 entries and 32 journals.
The `state` field shows `original`, `saved`, `unchanged`, `absent` or `conflict`.
For a new file, `before_sha256` is null.
If `blocked` contains a message, examine the files manually.

Select one verified report.
Use its relative `journal` path and `fingerprint` in place of JOURNAL and HASH.
Use `finish` to complete this save.
Use `rollback` to restore the originals and remove verified new outputs.
Omit `--apply` to check the decision without a write.

```sh
polished-map recover PROJECT --journal JOURNAL --action finish
polished-map recover PROJECT --journal JOURNAL --action finish --expected-hash HASH --apply
```

The command checks the complete group again before it changes a file.
If verification fails, keep the recovery folder.
Use a new report after a conflict or an interruption.
See [Recovery files](usage.md#recovery-files).
