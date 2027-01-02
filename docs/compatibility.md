# Compatibility

This guide identifies the file rules, intentional differences and tests for Polished Map NG.
Use [the editing guide](usage.md) for instructions.
Use the [issue index](roadmap.md) for the release decisions and the [desktop tests](testing.md) for native acceptance.

[upstream.lock.toml](../upstream.lock.toml) gives the source revisions for Polished Map, Polished Map++, FLTK and the test projects.
[NOTICE.md](../NOTICE.md) identifies the source of each adaptation.
The [CI workflow](../.github/workflows/ci.yml) gives the commands and prerequisites for each test.
The standard workspace tests do not include the reference, project and native tests.

## Five-project compatibility matrix

The values apply to the specified revisions only.
A resolved map has sufficient information for automatic asset selection.
For a map in the manual selection column, the user must select a tileset.
The example maps have automated editor tests.

| Project | Resolved maps | Manual selection | Scripts / events | Example |
|---|---:|---:|---:|---|
| [pokered](https://github.com/pret/pokered/tree/0dbf95cd12f5b1511c62ce69efe283000f780a8f) | 202 | 23 | 223 / 1,931 | PalletTown |
| [pokeyellow](https://github.com/pret/pokeyellow/tree/b452f2ab07185075140061c5084ab866d5e4a794) | 203 | 23 | 224 / 1,964 | PalletTown |
| [pokegold](https://github.com/pret/pokegold/tree/f2cde36f49b994c143bfd18582182302fdc76492) | 205 | 34 | 368 / 3,447 | NewBarkTown |
| [pokecrystal](https://github.com/pret/pokecrystal/tree/bd983395006298e976ae1871ef092e87f3385506) | 236 | 18 | 388 / 3,684 | NewBarkTown |
| [Polished Crystal](https://github.com/Rangi42/polishedcrystal/tree/1226ea17bb0bdf5de1bad706a688fe89af573981) | 420 | 32 | 607 / 6,518 | NewBarkTown |

The [format tests](../crates/project/tests/format_detection.rs) check each count of maps.
They exercise the 846 resolved classic maps and check the companions of 420 attributed maps.
The [block label tests](../crates/project/tests/map_links.rs) check the direct associations for `JohtoPokeCenter2F.ablk` and `KantoNorthSouthGate1F.ablk`.
The [catalog tests](../crates/project/tests/event_catalog.rs) count events and compare the bytes of 1,810 scripts with the source files.
The [editor tests](../crates/gui/src/editor/project_tests.rs) alternate between projects and use temporary copies.

In pokered and pokeyellow, `UndergroundPathNorthSouth.blk` has 92 bytes.
The constants specify 4 × 24 blocks. The project documents the shorter file.
The tests check that the editor rejects the mismatch.
With an explicit size of 4 × 23, the editor opens the file without padding.

For a shared block file, you can select the tileset manually. See [#153](https://github.com/vulcandth/polished-map-ng/issues/153).

The [asset tests](../crates/gui/src/editor/project_tests/real_assets.rs) edit, save and reopen copied files.
The Pallet Town examples use monochrome graphics.
The New Bark Town examples include collisions, colors and the `new_bark` roof.
The attributed example also changes palette and flip bits.
A roof selection does not change the project header.
The test selects the roof again after the next open.

## Discovery and codecs

The [discovery tests](../crates/project/tests/reference/discovery.rs) compare the editor with the functions in Polished Map and Polished Map++.
The [metadata tests](../crates/project/tests/map_metadata.rs) check headers, constants and filename hints.
The nearest supported root has priority unless the caller supplies a root.
A filename hint replaces only the corresponding field.
The editor can also read the map group or palette from the project.

The editor determines map encoding independently of [attribute storage](../crates/project/src/format.rs).
A `.blk` file can use classic or attributed storage.
The selected tileset and project metadata supply the context.
If automatic selection fails, specify the tileset on the command line.
A malformed or inaccessible preferred asset stops the search.

### File selection

The [path tests](../crates/project/tests/reference/asset_paths.rs) and [tile source tests](../crates/project/tests/tile_sources.rs) cover the two formats.
For blocks, attributes, palette maps and collisions, the full compound name has priority over the base name.
The base ends at the first period.

| Asset | Search sequence |
|---|---|
| Classic graphics | `MAPDATA`, then `gfx/tilesets` |
| Attributed graphics | `gfx/tilesets`, then `MAPDATA` |
| Graphics in the selected folder | `.png`, `.2bpp`, `.CHR`, `.2bpp.lz` |
| Classic blocks | `data/tilesets/*_metatiles.bin`, `gfx/blocksets/*.bst`, `MAPDATA/*.CEL`, `tilesets/*_metatiles.bin` |
| Attributed blocks and attributes | `data/tilesets`, then `tilesets`, with `_metatiles.bin` and `_attributes.bin` |
| Classic palette map | `gfx/tilesets/*_palette_map.asm`, `gfx/tilesets/*_palette_map.inc`, `color/tilesets/*.asm`, `tilesets/*_palette_map.asm` |
| Collisions | `data/tilesets/*_collision` with `.asm`, `.inc` or `.bin`, then `tilesets/*_collision` with `.asm` or `.bin` |

The graphics file in the selected folder must have the specified name.
The folder also determines the locations of the component images, special palettes and PNG output.
For equivalent names in the numeric sort, the full UTF-8 filename determines the sequence.

### Input checks

- [Map input](../crates/project/tests/map_open.rs) uses the number of decoded blocks.
  The editor can read an initial part of a longer file with a warning.
  A shorter file causes an error. In strict mode, the length must equal the expected length.
  The conflict check includes all bytes after the last block.
- [Assembly input](../crates/project/tests/assembly_import.rs) accepts a final comma.
  An invalid number or an empty initial or intermediate operand causes an error.
  For assembly maps, use Save As to write a binary file. A classic `.CEL` import also uses a binary blockset.
- [Graphics codecs](../crates/project/tests/codecs.rs) check lengths, LZ references and output limits.
  The compressed input can include zero bytes at the end.
  The editor counts only the decoded data. A roof must have nine full tiles.
- [PNG input](../crates/project/tests/png_import.rs) uses the transparency rules for the current platform.
  An explicit `png_platform` can reproduce the other policy.
  After a change to this option, make a new preview.

## Block and tile data

In each format, a map block ID has one byte.
A classic tileset can have up to 256 tiles. An attributed tileset can have up to 512.
The [block tests](../crates/core/tests/blockset.rs) and [attribute tests](../crates/core/tests/plusplus.rs) check the different models.

### Classic slots

With **256 Tiles** off, the first 96 tile positions keep their numbers.
The next 128 positions start at slot `$80`. The last 32 positions use slots `$60` to `$7f`.
The [export tests](../crates/core/tests/tileset.rs) check the gap, grayscale values and white padding.
The writer rejects an empty palette map or a region with an invalid output row.
See [#185](https://github.com/vulcandth/polished-map-ng/issues/185) for the unresolved component layout.

An undefined palette cannot have a priority bit.
A missing palette map selects monochrome for that document only.
A canceled reload does not change the interpretation of the loaded slots.
The preference can apply to the next load.

### Attributed slots

Each block has 16 offset bytes and one row of 16 bytes in the attribute file.
An attribute file can end early at a row boundary. The missing values are zero.
A partial row or a row beyond the block count causes an error.
A save of edited blocks writes all rows. By default, the editor clears bit 4.
A [project setting](project-configuration.md#tile-attributes) can keep this bit.

| Attribute bits | Meaning |
|---|---|
| 0 to 2 | Palette |
| 3 | Bank |
| 4 | Optional project flag |
| 5 and 6 | Horizontal and vertical flip |
| 7 | Priority |

| Tile position | A-C-D-B | A-C-B-D | A-B-C-D |
|---|---|---|---|
| `$000–07f` | `$0:00–7f` | `$0:00–7f` | `$0:00–7f` |
| `$080–0ff` | `$1:00–7f` | `$1:00–7f` | `$0:80–ff` |
| `$100–17f` | `$1:80–ff` | `$0:80–ff` | `$1:00–7f` |
| `$180–1ff` | `$0:80–ff` | `$1:80–ff` | `$1:80–ff` |

A change to the bank order changes the interpretation only.
An attribute reference above `$100` enables **512 Tiles** automatically.
A reference to `$100` does not.
For graphics, the limit is a count of more than 256 tiles.
A canceled reload can also change the visibility option.

The [reference tests](../crates/project/tests/plusplus_reference.rs) compare bank order, brush placement and image rows.
A flip applies to the complete brush.
At a sheet edge, the conversion to bank and offset uses signed intermediate positions.
A remainder after division by 512 can give a different result.

The [graphics tests](../crates/project/tests/plusplus_graphics.rs) test each output region.
A scan for the last tile stops at the end of the available slice.
The writer rejects duplicate output paths and a total above 512 tiles after a reload.
These checks prevent an out-of-range read that can occur during compound export in Polished Map++.

## Destination palettes

[Map palette selection](../crates/project/src/map_palette_plan.rs) checks an explicit time before the environment.
A theme change does not change the manual preference.
A destination can select a different palette for the current map.
The [import tests](../crates/project/tests/palettes.rs) distinguish a fourth group with the `eve` label from an unlabeled group.
The label selects Custom and keeps the base Indoor colors.
The [palette guide](usage.md#palette-imports) gives the other rules.

The two formats accept the outdoor environments `TOWN`, `ROUTE`, `1` and `2`.
A missing optional roof table can cause a warning without a change to the colors.
Only the classic format has a ninth monochrome palette.
Color components in project files must be in the range 0 to 31.
The [export comparison](../crates/project/tests/plusplus_palettes.rs) uses corrected names for all six sets.
The writers in Polished Map and Polished Map++ have only five labels.

### Color conversion

The [palette code](../crates/core/src/palettes/edit.rs) keeps eight bits per channel for a six-digit hexadecimal color.
A palette export or a copy of a swatch uses integer division by 8.
The result has five bits per channel. For the clipboard, the editor expands each five-bit value with integer arithmetic (`value × 33 / 4`).
A swap uses the current colors of the two swatches without conversion.

For example, copy the swatch `037FF9`. The five-bit values are 0, 15 and 31.
After a paste, the destination shows `007BFF`.
See the [copy and swap test](../crates/gui/src/editor/palette_editor_tests.rs) and the [compatibility decision](https://github.com/vulcandth/polished-map-ng/issues/48).

## Collision suggestions

The [catalog](../crates/project/src/collisions/catalog.rs) checks `constants/collision_constants.asm` before `.inc`.
It does not follow includes or evaluate expressions.
The fields also accept text when the catalog has no suggestions.
If the first declaration gives `COLL_FLOOR` the value zero, new rows use `FLOOR`.
The editor leaves existing rows unchanged.

The [collision tests](../crates/project/tests/collisions.rs) cover binary and assembly input.
A field has a limit of 4096 bytes. A file has a limit of 4 MiB.
The writer checks row lengths and field delimiters.
It keeps unrelated source, comments, line endings and binary data after the rows.
The [field tests](../crates/gui/src/editor/project_tests/collisions.rs) include long lists and manual expressions.

## Map destinations

The editor uses map attributes and block labels to find the file for a warp or connection.
It reads `map_attributes` and the earlier `map_header_2` declarations.
It can follow `_BlockData` and `_Blocks` labels to a literal `INCBIN` path.
It also checks split `maps/blockdata_*.asm` tables.
A shared file keeps the script and dimensions of the requested map.
For a direct file open, only a unique association can supply an alternate map name.

Connections use the declared direction and offset.
An optional distance on `fake_connection` can leave a gap or put part of the neighbor below the active map.
The editor accepts signed whole and half blocks.
It checks the first 16 connections and omits unsupported or ambiguous destinations.
It does not load a second set of neighbors from the previews.
The map image for Print excludes the margin.

## Object preview

The editor checks `constants/sprite_constants.asm`, `data/sprites/sprites.asm` and `gfx/sprites.asm`.
The table indices must agree.
The preview accepts literal paths in `gfx/sprites`.
It uses a 16-pixel wide PNG sheet or an uncompressed `.2bpp` file.
A compressed reference can use the source PNG.
The preview never runs a script.

In pokered and pokeyellow, the sprite table gives a label and a tile count of 4 or 12.
In `object_event`, the direction field follows `STAY` or `WALK`.
An object with no specified direction uses the front frame.

A standing object faces its declared direction.
The right frame is a mirror image of the left frame.
Moving objects that the editor recognizes face down.
`BIGDOLLSYM` and `SNORLAX` use a 32 × 32 pixel image with a vertical axis of symmetry.
Polished Crystal fruit trees show the fruit before collection.
A cut tree uses the standing up frame.
The `itemball_event`, `keyitemball_event` and `tmhmball_event` macros use the front frame of `SPRITE_BALL_CUT_TREE`.
Their environment palettes are red, green and yellow, respectively.
If an environment palette is absent, the editor checks for the ordinary palette of the same color.

The editor reads named palettes from `gfx/overworld/npc_sprites.pal`.
It uses gray tones for a missing color name.
The first color is transparent.
The preview limits each table to 256 KiB and each image to 64 KiB.
The active map and its neighbors share a maximum of 256 sprite requests.
Other events keep their markers.

## Events

The two storage formats share the [event catalog](../crates/core/src/event_catalog.rs).
It has 30 macros. A map `warp` has four arguments.
A script `warp` with three arguments is a different command.
Project directories have priority over a script next to the map.

Scripts must use UTF-8. A script has a limit of 4 MiB.
Each prefix or suffix has a limit of 64 KiB.
The [event tests](../crates/project/tests/events.rs) check coordinates, edits and unrelated bytes.
The parser rejects unsupported coordinate expressions.
It reads a negative value such as `$fffffffa` as −6 on all platforms.

Event changes keep the coordinate sequence and number formats in the file.
A resize moves events in the editable range with the map.
The editor does not change project constants.
The CLI has one command to resize the map and another to move events.

The `object_event` macro can use a signed byte to put an NPC outside the six-cell margin.
For example, [Olivine City](https://github.com/Rangi42/polishedcrystal/blob/cc0884a9ead5f7fc5a8ebb0f822b78097698342a/maps/OlivineCity.asm#L56) puts one NPC at (−7, 30).
The editor keeps that line in source order and omits its marker.
A resize does not change the line.

During a drag, the editor rounds each coordinate down to the cell index.
For example, with a 16-point cell, −16 gives index −1 and −17 gives index −2.
See the [event tests for the two scales](../crates/gui/src/editor/event_workflow_tests.rs).

A failed manual reload keeps the current script.
An automatic load can give a warning and open the map without events.
The external editor opens the saved file.
On Windows, the system file association selects the application.

## Safe edits and file output

A save checks the source content before replacement.
An error or cancellation stops the remaining save steps.
The earlier files can already have new content.
The [persistence tests](../crates/project/tests/persistence.rs) and [save tests](../crates/gui/src/editor/save_feedback/tests.rs) check these cases.
See the [save sequence](usage.md#saving) and [limits on replacement](architecture.md#file-operations).

If preparation for a [tileset change](../crates/project/tests/storage_switch.rs) fails, the active document must stay the same.
After a change between storage formats, use Save As.
Canceling Save As keeps that requirement.
A suggested filename includes a tileset hint only if the current project can resolve the name to one tileset.

The [PNG tests](../crates/project/tests/png_export.rs) check dimensions and byte counts before a write.
A new export must keep any file that another program creates at the destination.
The GUI can replace a file after confirmation. It checks up to 256 MiB for an existing PNG.
The direct library writer checks the image but can replace a file directly.
Use the guarded export operations for conflict detection.

The [transaction tests](../crates/project/src/transaction.rs) check a failed second write and recovery files.
If the manifest cannot represent a path, the operation stops before it changes a destination.
An external edit can prevent a safe rollback.
The [recovery tests](../crates/project/src/recovery/tests.rs) interrupt a save at each file.
They check the two recovery decisions, repeated requests, locks, conflicts and damaged copies.
The [CLI tests](../crates/cli/tests/recovery.rs) check the preview hash and write decision.
See [recovery files](usage.md#recovery-files) and [#179](https://github.com/vulcandth/polished-map-ng/issues/179).

### Project boundary checks

The [project tests](../crates/project/tests/project_boundary.rs) use different temporary directories for a project and external files.
They cover Windows junctions and Unix symbolic links.
For file link tests on Windows, use the symbolic link privilege or Developer Mode.

Links to assets inside a project can share data.
An automatic asset or output directory must resolve within the project.
The rule applies to each companion.
A map without a project uses its own folder for automatic event scripts.
An explicit file selection can use an external file.

A link cannot change the map encoding between binary and assembly.
A later link change must not redirect a save. This applies also to files with identical bytes.
The [directory tests](../crates/project/src/file_io/directory.rs) check replacement of a parent folder.
The [editor tests](../crates/gui/src/editor/block_workflow_tests.rs) check that a rejected write keeps unsaved changes.

### WSL paths on Windows

The [path code](../crates/project/src/asset_paths/wsl.rs) recognizes `\\wsl$\Ubuntu\home\…` and `\\wsl.localhost\Ubuntu\home\…`.
The two forms can identify the same path within one distribution.
They do not give access to a sibling directory or another distribution.

1. Put copies of the [test projects](../tools/README.md) in a temporary Ubuntu home folder.
2. Set the five project variables, `TEMP` and `TMP` for the test process to paths on the same share.
3. From Windows, run these commands with each form of the share name.

```text
cargo test -p polished-map-gui --lib --locked pinned_projects -- --ignored --test-threads=1
cargo test -p polished-map-gui --lib --locked real_plusplus_ -- --ignored --test-threads=1
```

4. Put a custom `.pal` and a fallback `.asm` next to a map without a higher priority event script.
5. Open the map through one address. Select the project through the other address.
6. Examine the colors and events. Exchange the two addresses. Repeat the test.

The [Windows comparison](https://github.com/vulcandth/polished-map-ng/blob/bd2729c97183baa810cecb925ee85643d5633f55/docs/compatibility.md#project-boundary-checks) used ordinary directories.
The two addresses passed the save, byte, reopen and cleanup checks.
Windows could not open Linux directory links on that host.

## Editor history and distribution review

The [history tests](../crates/gui/src/editor/file_workflows.rs) exercise map edits, events, resize, blocks, tiles, roofs and palettes.
Undo after Save compares the result with the saved dimensions and bytes.
A dialog without a change must keep the previous state.
The [tilemap tests](../crates/core/src/tilemap.rs) test the two axes, missing blocks, maximum dimensions and byte order.

The [interface styles](../crates/gui/src/editor/interface/appearance.rs) have light and dark colors.
In High Contrast, an outline identifies each field on a panel of the same color.
The [image comparisons](../crates/gui/src/editor/snapshot.rs) include Light and Dark.
The panel colors do not change project RGB data.

| Theme Style | Light panel | Light field | Dark panel | Dark field |
|---|---|---|---|---|
| Standard | `#F0F0F0` | `#FAFAFA` | `#232323` | `#16161D` |
| Cool | `#EAF1F8` | `#FCFDFF` | `#1D2531` | `#121921` |
| High Contrast | `#FFFFFF` | `#FFFFFF` | `#000000` | `#000000` |

The [update tests](../crates/gui/src/editor/updates.rs) check the channel, processor type, response format, checksum and destination.
The [package tests](../tools/test_package_release.py) check the archive contents and path lengths.
See the [release criteria](releases.md#release-criteria) for the desktop and distribution checks.

### Controls and geometry

The editor uses logical points and applies display scale once.
The initial client width allows space for the toolbar and palette selector.
[Architecture](architecture.md#windows-and-input) gives the dimensions.

| Area | Automated checks |
|---|---|
| [Map Options](../crates/gui/src/editor/map_options/tests.rs) | Label widths, right margin and project settings |
| [Map scale](../crates/gui/src/editor/zoom_tests.rs) | 100% and 200% use the integer calculation from Polished Map. Other changes use the visible center and scroll limits. |
| [Number fields](../crates/gui/src/editor/widgets/numeric_input/tests.rs) | Arrow repeat, limits, signed hexadecimal values and keyboard focus |
| [Palette sliders](../crates/gui/src/editor/widgets/nice_slider/tests.rs) | Rounded controls, initial color, reset and interrupted input |
| [Gestures](../crates/gui/src/editor/project_tests/gestures.rs) | Modifier state, input sequence and a full gesture in one frame |
| [Menus](../crates/gui/src/editor/menu_popup/tests.rs) | Keyboard access, hit areas, parent highlights and minimum window size |
| [Dialog host](../crates/gui/src/editor/dialog_host/tests.rs) | Child placement, blocked parent input, button sequence and dismissal |
| [Help](../crates/gui/src/editor/help/tests.rs) | Platform text, lists, rules, search, links and stable line width |
| [Display colors](../crates/gui/src/editor/preferences/native_startup/color_tests.rs) | Pixel values of panel fills, swatches and map images with dithering off |

### Scrollbar arrows

The [shared scrollbar](../crates/gui/src/editor/widgets/scrollbar.rs) has a thickness of 16 points.
It shows arrows if the track has space for the thumb.

The [scrollbar tests](../crates/gui/src/editor/widgets/scrollbar/tests.rs) cover the two axes, partial rows, arrow keys, wheel input and thumb movement.
The [dropdown tests](../crates/gui/src/editor/widgets/dropdown.rs) include the edge between a row and an arrow.
The [Change dialogs](../crates/gui/src/editor/choice_preview.rs) have tests with 200 choices.
Scrolling must keep the list open and the selection unchanged.

The earlier tests missed the first frame that showed the full sheet.
**Change Tileset** reserves space for the current tileset before the image loads.
The editor measures the new image before it draws the preview.
The [preview tests](../crates/gui/src/editor/choice_preview.rs) check consecutive frames at 1×, 1.5× and 2×.
The [window tests](../crates/gui/src/editor/dialog_host/tests.rs) check the initial size at two monitor heights.
The window must have the correct size before it becomes visible.

On a short display, the width increases from 280 to 292 points.
The 256-point sheet and a vertical scrollbar fit between the margins.
The [map tests](../crates/gui/src/editor/workspace_pan/tests.rs) also check an exact fit after a resize.
The editor checks both dimensions before it reserves space for either scrollbar.
The scroll position after a scale change can still make a scrollbar necessary.
See the [desktop tests](testing.md#desktop-tests) for native verification.

### Document navigation

The [file commands](../crates/gui/src/editor/file_workflows.rs) keep one pending action during a prompt.
An Open request can stop a subsequent Save or Undo in the same frame.
A block binding has priority over a recent file shortcut.
The [input tests](../crates/gui/src/editor/block_hotkeys/tests.rs) check the selection at the time of each key event.

### Print and fonts

The [reference tests](../crates/project/tests/reference/printing.rs) check image size, clipping and each overlay setting with fixed text masks.
[Real project tests](../crates/project/tests/real_print.rs) use project data.
The [GUI tests](../crates/gui/src/editor/printing/tests.rs) check draft images, confirmation, cancellation and Copy.
The [CLI tests](../crates/cli/tests/printing.rs) check output without a window.

The font adapter keeps collection indices and variable font axes.
Windows can use Arial Bold where Polished Map simulated a bold face.
macOS uses system or fallback fonts.
Native text and alpha values can differ from CPU output.
See [#183](https://github.com/vulcandth/polished-map-ng/issues/183) for the font comparison.

## Native adapter evidence

Use the [desktop guide](testing.md) with a specific package and system.
The [native probes](../tools/README.md) and the [adapter tests](../vendor/NOTICE.md) check only the operations that they exercise.

| Area | Automated evidence | Desktop check |
|---|---|---|
| File drops | Windows OLE, X11 selections and Wayland transfers | File manager, cancellation and different display scales |
| Dialogs | Ownership, parent input and window lifetime | Focus, placement and native file selection and the RGB and HSV controls |
| Opacity | Windows calls, X11 property and Wayland surface resources | Visible result, title bar and restart |
| Clipboard | X11 PNG and BMP, Wayland transfers and time limits | Paste in another application after a draft closes |
| Preferences | [Different processes](../crates/gui/examples/native_preferences.rs) and [restart tests](../crates/gui/src/editor/preferences/restart_tests.rs) | Actual settings path, full screen and movement between displays |
| Mac menu | [AppKit probe](../crates/platform/examples/native_menu.rs) and shared commands | System keys, menu state and focus in the package |
| Icons | [Source and resource checks](assets.md) | Installed icon, window, Dock or taskbar and application switcher |

### Transfer limits

A native file drop has a limit of 4 MiB and 4096 paths.
Each viewport can keep 16 complete transfers in its queue.
The Windows adapter uses the OLE drop position by value.
X11 keeps the position until the matching transfer ends.
On Unix, the decoder separates URIs before it decodes escaped path bytes.

Wayland permits 16 simultaneous file receives per seat.
A receive can read up to 64 KiB per dispatch.
A later pointer movement does not cancel an accepted transfer.
Closure of the window or removal of the seat cancels incomplete work.

The Wayland image limits are 64 MiB of encoded data, 8192 pixels per axis and 16,777,216 decoded pixels.
The adapter limits concurrent transfers and sources to 16 and image workers to four.
The pipe timeout is ten seconds.
See [the clipboard probe](../tools/wayland_clipboard_probe.py).

### Reference results

The [earlier comparison records](https://github.com/vulcandth/polished-map-ng/blob/bd2729c97183baa810cecb925ee85643d5633f55/docs/compatibility.md#historical-native-acceptance-evidence)
give the source revisions and limits for Windows, X11 and Wayland tests.
The [source inventory](https://github.com/vulcandth/polished-map-ng/blob/bd2729c97183baa810cecb925ee85643d5633f55/docs/compatibility.md#master-source-inventory)
and [record of differences](https://github.com/vulcandth/polished-map-ng/blob/bd2729c97183baa810cecb925ee85643d5633f55/docs/deviations.md)
preserve the earlier implementation evidence.
These results do not certify another revision or system.
