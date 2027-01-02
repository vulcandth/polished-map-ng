# Architecture and source map

Polished Map NG has one editor for two storage formats.
**Classic** files give each tile a palette.
**Attributed** files give each tile position in a block its own palette, bank, flips and priority.
The map encoding (binary or assembly) does not determine the storage format.

## Crate and module layout review

| Crate | Responsibility |
|---|---|
| [core](../crates/core/src/lib.rs) | Models, commands, history, pixel operations and CPU rendering |
| [project](../crates/project/src/lib.rs) | Project discovery, file formats, input limits, fonts and file operations |
| [gui](../crates/gui/src/lib.rs) | Editor session, windows, input, drafts and confirmation |
| [cli](../crates/cli/src/main.rs) | [Arguments](../crates/cli/src/args.rs), [commands](../crates/cli/src/commands.rs) and [JSON output](../crates/cli/src/output.rs) |
| [platform](../crates/platform/src/lib.rs) | Operations with native handles or operating system calls |

The GUI and CLI use the same libraries.
Core has no dependency on files, egui or a GPU.
Only the platform crate permits `unsafe` code in the workspace.
Each [native adapter](dependencies.md) has its own source and patch records.

### Project files

| Feature | Source |
|---|---|
| Project root, format and metadata | [Discovery](../crates/project/src/discovery.rs), [format](../crates/project/src/format.rs), [map options](../crates/gui/src/editor/map_options/context.rs) |
| Project conventions | [Configuration](../crates/project/src/config.rs), [palette imports](../crates/project/src/map_palette_plan.rs) |
| Event sprites | [Project sheets](../crates/project/src/sprites.rs), [frames](../crates/core/src/sprites.rs), [display](../crates/gui/src/editor/map_layers/sprites.rs) |
| Control appearance | [Colors](../crates/gui/src/editor/interface/appearance.rs), [text](../crates/gui/src/editor/fonts.rs), [shared controls](../crates/gui/src/editor/widgets.rs) |
| Interface size | [Scale settings](../crates/gui/src/editor/interface.rs), [dialog limits](../crates/gui/src/editor/dialog_host/fit.rs) |
| Map destinations | [File associations](../crates/project/src/map_links.rs), [connections](../crates/project/src/map_links/connections.rs), [neighbor display](../crates/gui/src/editor/map_layers/connections.rs) |
| Palette swap bounds | [Script coordinates](../crates/project/src/palette_swaps/area.rs), [dialog](../crates/gui/src/editor/event_workflows/swap_bounds.rs), [pointer input](../crates/gui/src/editor/event_workflows/swap_bounds/canvas.rs) |
| Map previews | [Scripts](../crates/project/src/palette_swaps.rs), [cell colors](../crates/core/src/palette_swaps.rs), [editor layers](../crates/gui/src/editor/map_layers.rs) |
| Automatic assets | [Paths](../crates/project/src/asset_paths.rs), [WSL shares](../crates/project/src/asset_paths/wsl.rs), [graphics sources](../crates/project/src/tile_sources.rs) |
| Map commands and file state | [Map](../crates/core/src/map.rs), [map input](../crates/project/src/format/input.rs), [map document](../crates/project/src/map_document.rs) |
| Tile and block attributes | [Model](../crates/core/src/attributed.rs), [paired files](../crates/project/src/attributed/blockset.rs), [asset adapters](../crates/project/src/attributed) |
| Collision values | [Project catalog](../crates/project/src/collisions/catalog.rs) |
| Event macros and file edits | [Catalog](../crates/core/src/event_catalog.rs), [event source](../crates/project/src/events.rs) |
| Reads, save plans and errors | [File operations](../crates/project/src/file_io.rs), [directory handles](../crates/project/src/file_io/directory.rs), [transactions](../crates/project/src/transaction.rs), [errors](../crates/project/src/error.rs) |

### Editor operations

| Feature | Source |
|---|---|
| Session and startup | [Editor](../crates/gui/src/editor.rs), [startup](../crates/gui/src/editor/startup.rs), [preferences](../crates/gui/src/editor/preferences.rs), [native startup](../crates/gui/src/editor/preferences/native_startup.rs) |
| Open, New, Close and Exit | [File commands](../crates/gui/src/editor/file_workflows.rs), [Open](../crates/gui/src/editor/map_open.rs), [preparation](../crates/gui/src/editor/map_loading.rs), [documents](../crates/gui/src/editor/documents.rs) |
| Save and undo | [Save sequence](../crates/gui/src/editor/map_save.rs), [feedback](../crates/gui/src/editor/save_feedback.rs), [history](../crates/gui/src/editor/history.rs) |
| Map and block list | [Canvas](../crates/gui/src/editor/canvas.rs), [sidebar](../crates/gui/src/editor/sidebar.rs), [block images](../crates/gui/src/editor/map_buttons.rs), [panning](../crates/gui/src/editor/workspace_pan.rs), [wheel zoom](../crates/gui/src/editor/workspace_pan/wheel.rs) |
| Tile and block marks | [Exact matches](../crates/core/src/duplicates.rs), [usage and marks](../crates/gui/src/editor/usage.rs) |
| Events | [Commands](../crates/gui/src/editor/event_workflows.rs), [markers](../crates/gui/src/editor/event_workflows/canvas.rs), [form](../crates/gui/src/editor/event_workflows/dialog.rs) |
| Edit Block | [Block operations](../crates/gui/src/editor/block_workflows.rs), [editor](../crates/gui/src/editor/block_editor.rs), [tile sheet](../crates/gui/src/editor/block_editor/atlas.rs) |
| Change Tileset and Change Roof | [Shared dialog](../crates/gui/src/editor/choice_preview/dialog.rs), [tilesets](../crates/gui/src/editor/tileset_workflows.rs), [roofs](../crates/gui/src/editor/roof_workflows.rs), [storage changes](../crates/gui/src/editor/tileset_workflows/switch_storage.rs) |
| Tile and roof pixels | [Drafts](../crates/gui/src/editor/tileset_editor.rs), [form](../crates/gui/src/editor/tileset_editor/dialog.rs), [clipboard](../crates/gui/src/editor/tileset_editor/clipboard.rs) |
| Palettes and roof colors | [Palette sessions](../crates/gui/src/editor/palette_session.rs), [controls](../crates/gui/src/editor/palette_editor.rs), [roof colors](../crates/gui/src/editor/roof_colors.rs) |
| Print | [Editor commands](../crates/gui/src/editor/printing.rs), [CPU output](../crates/core/src/printing.rs), [fonts](../crates/project/src/print_fonts.rs), [PNG files](../crates/project/src/png_export.rs) |
| External files and internal transfers | [File drops](../crates/gui/src/editor/external_drop.rs), [asset transfers](../crates/gui/src/editor/asset_drag.rs) |

### User interface

| Feature | Source |
|---|---|
| Input sequence and shortcuts | [Frame](../crates/gui/src/editor/frame.rs), [command definitions](../crates/gui/src/editor/commands.rs), [shortcuts](../crates/gui/src/editor/shortcuts.rs) |
| Menu and toolbar | [Menu items](../crates/gui/src/editor/menu_popup/specs.rs), [presentation](../crates/gui/src/editor/menu_popup/presenter.rs), [Mac menu](../crates/platform/src/app_menu.rs), [toolbar](../crates/gui/src/editor/toolbar.rs) |
| Layout, scale and text | [Geometry](../crates/gui/src/geometry.rs), [zoom](../crates/gui/src/geometry/zoom.rs), [font roles](../crates/gui/src/editor/fonts.rs), [theme](../crates/gui/src/editor/startup_theme.rs) |
| Child windows and actions | [Window host](../crates/gui/src/editor/dialog_host.rs), [action buttons](../crates/gui/src/editor/widgets/actions.rs), [messages](../crates/gui/src/editor/message_dialog.rs) |
| Controls | [Fields and labels](../crates/gui/src/editor/widgets.rs), [keyboard input](../crates/gui/src/editor/widgets/field_input.rs), [grids](../crates/gui/src/editor/widgets/grid.rs), [palette controls](../crates/gui/src/editor/widgets/palette.rs) |
| Lists and scrolling | [Dropdowns](../crates/gui/src/editor/widgets/dropdown.rs), [scrollbars](../crates/gui/src/editor/widgets/scrollbar.rs) |
| Other windows | [Help](../crates/gui/src/editor/help.rs), [About](../crates/gui/src/editor/about.rs), [updates](../crates/gui/src/editor/updates.rs) |

## Documents and edit history

The project crate uses an explicit root or the nearest supported project.
A root marker alone cannot identify the storage format.
The selected tileset and metadata supply the evidence.
Missing or conflicting evidence can stop an open.
A malformed preferred file causes an error.

When you confirm Open, the editor reads the project data again.
The editor and the connection preview use the same procedure to find the format and the map data.
This procedure checks the file and the project root before it reads the map.

Each document keeps the resolved paths and the state of the source files.
A project asset must stay within the project.
For an adjacent palette or event script, the Windows path code recognizes the two WSL share names.
It verifies the relative path under the selected root.
An explicit Open or Save As uses the path that the user selects.

The editor prepares the document, assets and textures before it replaces the current map.
Errors in optional inputs can produce warnings.
Failure of a required step leaves the current map in place.
The editor checks for unsaved changes before it continues a pending file command.

Each format has its own palette session.
A preview can replace one draft component without a change to the active document.
A change of storage keeps map history, events and edited palettes.
You must use Save As after a format change. This also applies if you return to the initial format.
The editor does not convert companion files or change assembly headers automatically.

The core map has undo and redo stacks.
The editor orders committed map and asset changes in one history.
A resize exchanges the dimensions and map history together.
Save and replacement operations remove entries that could restore obsolete file identities.
See [Undo, save and exit](usage.md#undo-save-and-exit).

## File operations

The project crate checks complete commands and file limits before a change.
It keeps the initial source ranges, line endings and other text for assembly edits.
An event edit also checks the recognized lines and macro names.

Each save plan identifies the destination, length and digest.
The file code checks the observed content again before replacement.
It holds the destination directory during preparation, replacement and recovery.
Unix uses file names relative to a directory descriptor.
Windows uses directory handles and checks reparse points.

A change to several related files uses a manifest and copies of the old and new bytes.
The code checks the files before replacement and attempts to restore them after a failure.
It keeps recovery data if a safe rollback fails.
The [recovery module](../crates/project/src/recovery.rs) verifies journal contents, project paths and the current files.
The [editor](../crates/gui/src/editor/recovery.rs) and the CLI use the same report and write checks.
The code replaces one file at a time.
A concurrent write can occur between the last check and replacement.

The main Save command processes the tileset, roof, blockset, events and map in that sequence.
Cancellation or failure stops the sequence. Earlier successful writes stay on disk.
To save palette colors, export the palette.
See [the file rules](compatibility.md) and [recovery files](usage.md#recovery-files).

## Windows and input

The desktop editor uses eframe and egui.
The initial client area is 896 × 600 points. The minimum is 335 × 262 points.
The saved window dimensions have priority over the initial size.

The menu uses 21 points in the editor. A native menu makes this space available to the editor.
The toolbar and status bar each use 26 points.

At 100% interface scale, the map uses 32, 64, 96 or 128 points per block.
The editor divides this size by the interface scale factor before display.
Thus, a change to Interface Scale keeps the same map magnification on the same monitor.

The sidebar has four columns with a maximum of 64 points per block.
The sidebar and controls use the selected interface scale.
The same layout supplies the image and input bounds on either side.
Each scroll area supplies its step size to the shared scrollbar.
Each dropdown has one scroll area.

Native windows and embedded test windows use the same form code.
The host positions each window when it opens.
A normal repaint must keep a position that the user selected.
On Wayland, the compositor controls placement.
The native adapters keep references to live windows during platform calls.

An active modal window blocks commands in its parent.
A nested error leaves the draft in place.
The active control and its popup get the first opportunity to use Enter and Escape.
Help and Check for Updates can stay open during map edits.
The [Help viewer](assets.md#help) uses a document that the build includes with the editor.

The native Mac menu and the in-window menu use the same command definitions.
AppKit puts actions in a queue for the next editor frame.
The editor checks availability again before it runs a command.
For Full Screen, the native menu uses the `toggleFullScreen:` selector.

## Rendering and export

Core makes the pixels. The editor uses nearest-neighbor textures for the map and block images.
It updates the visible regions and replaces changed textures.
An [attributed preview](../crates/gui/src/editor/attributed_assets.rs) can use unchanged assets from the active document.
The CLI can make an image without a display server.

The Print code calculates text layout independently of glyph coverage.
Fontique finds fonts. Skrifa and Vello CPU supply the outlines and pixels.
Explicit font bytes bypass system font selection.
The limits are 32 MiB per font, 4096 outline elements and 128 × 64 pixels per text mask.
The compositor can use each mask more than once in an image.

A worker makes and encodes the image from a copy of the editor data.
The user interface sends the result to the clipboard.
A successful send does not show that another application can paste the data.
The GUI asks before replacement of an existing PNG.
The CLI requires a new output path.

## Native tests

The [performance example](../crates/gui/examples/native_performance.rs) runs the [editor measurement sequence](../crates/gui/src/editor/performance.rs).
Use the [Windows test procedure](testing.md#measure-memory-and-response-time-on-windows) for process memory, GPU memory and frame times.
The test requires the `native-tests` feature.

## Native operations

- **External files** — A complete drop includes the window, final position and paths.
  The editor opens only the first path over the workspace.
  It converts native scale and editor zoom to points once.
  It rejects incomplete transfers and remote file URLs on Unix.
- **Transparency** — The saved preference can differ from the current window state.
  The adapters use Windows layered windows, the X11 opacity property, NSWindow alpha or the Wayland alpha modifier.
  An unsupported window frame can prevent transparency.
- **Clipboard** — The Wayland adapter uses the GUI connection and different offers for file drops and the clipboard.
  The image reader prefers PNG to BMP.
  It reports an invalid PNG without a second attempt as BMP.
  A reply for a closed draft cannot change a new draft.
- **External scripts** — The platform code checks the file and passes the path as data.
  It uses a Windows worker, `xdg-open` on Linux or `open` on macOS.

See [native adapter evidence](compatibility.md#native-adapter-evidence), [local patches](../vendor/README.md) and the [review guide](review.md).
