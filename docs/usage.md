# Editing guide

This guide describes the development editor and shared editing workflows.
Native acceptance is in progress. Use project copies
while acceptance testing is incomplete. See the [roadmap](roadmap.md) for the
remaining work and [compatibility evidence](compatibility.md) for verification.

## Attributed tilesets

NG detects attributed tilesets from the selected project assets. New maps
with these tilesets default to `.ablk`.

Blocks retain per-occurrence palette, bank, X/Y flips and priority. The block
editor exposes eight palettes and up to 512 raw tiles. Options controls 512 Tiles
and upper-bank ordering. See [menu details](menus.md).
Click a scrollbar arrow to move by one tile row in an expanded sheet, or by one
block on the map and block sidebar. With the pointer over the map or sidebar,
press an arrow key to scroll one step unless a control has keyboard focus.
Map steps follow the current zoom. Hold an
arrow to repeat. Click the track beside the thumb to move one page, hold to keep
paging toward the pointer, or Shift-click to jump directly to that position.
Wheel, scrollbar and middle-button dragging scroll expanded tile lists in both
the block and tileset editors. Middle dragging pans without selecting or editing
tiles. Common pixel tools, palette editing, event workflows and save guards are
shared with classic tilesets. See the [roadmap](roadmap.md) for remaining acceptance gates.

## Map scale

Choose **View → Map Scale** for 100%, 200%, 300% or 400%. The toolbar
magnifiers step out or in one level and dim at the corresponding limit.
Press Ctrl+Plus or Ctrl+Minus (Command on macOS). The equals and hyphen
keys work with or without Shift. On Windows and Linux Ctrl+`]` and Ctrl+`[`
also step in and out. **View → Zoom** switches from 100% to 200% or
returns any enlarged view to 100%.
The editor remembers the selected scale when you quit.

The sidebar stops growing at 200%. Larger scales keep the center of the
visible map in view where possible. Finish a brush stroke or event drag
before zooming. Changing scale cancels the unfinished drag. Menus, dialogs
and exported images keep their own sizes.

## Development editor

The `polished-map-ng` launcher uses its own preferences and
automatically follows the selected map and tileset. There is no mode selector.
It accepts legacy map/graphics sources with the appropriate attribute model;
missing or conflicting context requires a project folder or tileset choice.
See [installation and current availability](../INSTALL.md).

Tools → Change Tileset offers the project's combined asset inventory. Selecting
a differently stored tileset adapts the editing controls while retaining map
undo/redo, events and each model's palette session. Unsaved asset changes still
require a discard decision. Crossing attribute models requires Save As before
writing the map; cancelling leaves edits intact. The operation does not rewrite
map headers or convert tileset files. Integrated/native acceptance remains open
in the [roadmap](roadmap.md#3-unified-editor--in-progress).

## Opening projects

Dropping files in the map workspace uses the normal Open options and unsaved
changes guard. Only the first file is opened; drops over other controls or an
active modal are ignored. This is independent of the internal Drag and Drop
editing option. Native adapter implementation and remaining desktop verification
are recorded in [compatibility](compatibility.md#native-adapter-evidence).

The editor opens binary maps using project metadata, explicit dimensions,
or names such as `Map.20x18.johto.blk`. NG recognizes Makefile,
`main.asm` and `layout.link` project markers. Metadata includes supported
map constants/headers and numbered tileset aliases. The GUI prefills these
options for review. Open offers factor-pair sizes from the block count, preferring
10×9 multiples; filename or metadata dimensions take precedence. Choose the right
size for shared block files. ASM counts reflect decoded data, not source text.
When no valid factor pair or metadata size exists, width/height controls start
at 10×9. Headless opens still require explicit dimensions when metadata is absent.
Tileset choices show the project's discovered graphics, including numbered labels
and compound names. Roof choices start at `(none)`; the control is disabled when
no roofs exist. Expand Project options and use Browse… to choose a project
folder and refresh its choices. Project options describes the detected
attribute storage and tile capacity; project names there are examples of the
format, not a promise about every fork. Roof palettes is also selectable here.
Map opens infer its layout from the roof table and group count when
unambiguous. Three-set tables need a recognized ordering comment; otherwise
check the retained setting. An explicit choice overrides inference for that open,
and Cancel leaves the active session unchanged. If typing the folder manually, use Reload project
options before opening. Canceling the chooser keeps the existing folder. An empty tileset inventory disables OK. Enter
accepts valid options unless a numeric field is being edited; there it commits
the number first. Escape closes an open dropdown first, then cancels the dialog.
Command-period does the same on macOS. Quit stays disabled until you finish
or cancel the dialog.
The project
adapter supports master tilesets with PNG/2bpp/LZ/CHR graphics, binary
metatiles, tilepal mappings, all six palette sets, project/special palettes and
map-group roof colors, compound graphics and optional roof tile replacement.

Open/New roof choices come from `gfx/tilesets/roofs`, without the extension.
Choose `(none)` to use the base tileset. Compound names such as
`main.before,after` retain the full main filename and load optional companion
graphics, with upstream's 16-tile row padding. Tileset pixel editing and saving
use the shared backend in both the GUI and CLI.

## Map editing

Middle-click a Resize Map/Blockset value, Overworld Map Size, event coordinate or
binary collision value to restore its value from when that dialog opened.
In the palette editor, middle-click a channel spinner or slider to restore that
channel's value from when you selected the swatch. Reset happens on release;
Cancel still discards the draft.

Tab or Shift+Tab selects a number for replacement and skips its arrow buttons.
Use the buttons or Up/Down to step. Stepping past a limit
wraps to the other end. Hold an arrow button to repeat. Typed numbers commit on
Enter or when you leave the field and are clamped to its limits. Enter while
editing a number keeps the dialog open; use its confirmation button to apply
the draft. Palette sliders instead stop at their limits and use Left/Right.

Tools → Resize Map supports all nine anchors. Resizing fills new cells with
block zero. NG groups resizing and event translation as one undoable edit. Loaded events move by twice the resize anchor's block offset,
clamped to the original coordinate bounds. Dimension constants and filename
dimensions must still be updated separately.

In Blocks mode, click or drag to paint. Right-click a block to select it and
reveal it in the sidebar. Shift-right-click opens Edit Block for that selection.
Hold Shift to fill, Ctrl to replace all matching blocks or Alt to swap them.
On macOS use Command and Option for these gestures throughout the editor.
Control-click on macOS acts as a right-click.

One stroke is one history entry. Ctrl/Cmd+O opens, Ctrl/Cmd+S saves and
Ctrl/Cmd+Z undoes. Redo with Shift-Command-Z on macOS or Ctrl+Y on Windows
and Linux. Ctrl/Cmd+N creates a new map and Ctrl/Cmd+Shift+S opens Save As.
File → Print offers Grid, IDs, Priority, Events and Warp IDs independently of
the editor view settings, with Copy and PNG Export actions. Native clipboard,
font and chooser behavior still require platform acceptance testing.

## Saving

Save (Ctrl/Cmd+S) saves changed tilesets, roofs, blocksets/collisions, event scripts
and maps in that order. Acknowledge each success dialog to continue. A failure or
canceled destination chooser stops the sequence; earlier successful saves remain
saved. Individual File menu save commands affect only their named domain.

An oversized map-buffer warning appears before map success. A collision blockset
with more than 128 blocks shows the source engine-limit warning after success;
acknowledging it suppresses subsequent instances and is remembered at shutdown.
Neither warning changes your project's engine limits. Save As messages name the
committed destination; canceling the chooser preserves the current document.

## Tileset and roof editing

In Edit Tileset, Edit Roof and Edit Block, Tab and Shift+Tab move between
controls. Each grid is one stop. Use the arrow keys to move within it, then
Space or Enter to select a tile or paint the focused cell. Moving the cursor
alone leaves the draft unchanged.

Tools → Edit Tileset (Ctrl/Cmd+T) opens a draft. Click/drag to paint; Shift fills,
Ctrl/Cmd replaces a hue, Alt/Option swaps hues, and right-click picks a hue. Keys 1–4 choose
white/light/dark/black; Alt+1–8 chooses a palette. Ctrl/Cmd+C/V/X copies a tile
snapshot, pastes it, or swaps with its live source. Delete clears a tile. Drag
tiles to swap; Ctrl/Cmd-drag copies. The image buttons and Ctrl/Cmd+Shift+C/V use the
system image clipboard, with grayscale export and bounded RGB import. OK commits
the draft when its pixels or attributes changed. Cancel discards it.
File → Save Tileset saves PNG/palette files;
Save also processes the map and blockset. Desktop editors now use separate native
windows; closing one cancels its draft. Native clipboard transport is implemented;
cross-platform clipboard/window/DPI acceptance remains open. See
[compatibility](compatibility.md#native-adapter-evidence).

With a roof loaded, Tools → Edit Roof (Ctrl/Cmd+F) opens its nine-tile draft.
It shares pixel gestures and clipboard commands, with the original reversed
display rows and no palette/delete controls. File → Save Roof writes only its
24×24 two-bit grayscale PNG. Main Save processes it after the tileset and before
the blockset, events and map.
Roof dirty state is independent of base graphics. Image paste affects only the selected 8×8 tile;
larger images are clipped and smaller images retain uncovered pixels.

Tools → Change Roof (Ctrl/Cmd+Shift+F) switches the loaded overlay or removes it
with `(none)`. Unsaved roof changes require confirmation; canceling either dialog
preserves them. Map, blockset, base tileset and palette edits stay intact. Selecting
the current roof reloads it from disk; a failed load retains the previous roof and
preview. Successful replacement preserves the original sticky roof dirty flag;
removing the roof clears that domain. Switching alone writes no files.

Tools → Change Tileset (Ctrl/Cmd+Shift+T) reloads graphics, block definitions, collisions
and the current roof. Numbered graphics retain their actual filenames while the
selector displays names such as `01: JOHTO`. Unsaved blockset/tileset/roof edits
require confirmation. Map bytes/history, session palette colors and their edited
state are preserved; palette files are not automatically reloaded by this action.
Choosing the same tileset reloads it. A smaller blockset leaves map IDs intact,
resets an out-of-range selected block to zero, and clears an out-of-range copied
block. Failed replacements preserve the previous assets and preview. Changing
tilesets does not rewrite map header constants or write any files.

Both Change dialogs show a read-only grayscale preview of the selected graphics.
In long dropdowns, use the arrows to scroll one choice at a time, click the
track to move a page or drag the thumb. Scrolling keeps the list open and
preserves the selection. Larger tileset previews scroll independently. The
roof preview keeps a compact client. Selecting a name only updates
the preview: OK applies the change, while Cancel preserves the loaded assets.

## Block editing

Right-click and release on the same sidebar block to edit its 4×4 tile
definition. Left-click paints and right-click picks a tile. Shift, Ctrl/Cmd and Alt/Option select
the original eight placement patterns. Hold a modifier to see the pattern
in the dialog title while the selected tile ID stays visible. For example,
Alt shows **Edit Block - Place 2+2**. Release the keys to restore **Edit Block**.
Hover over a cell in the 4×4 block to see its tile ID beside the block number.
Hover over a shortened tileset or roof name to read it in full.
OK applies the draft and Cancel discards it.
Block edits have separate dirty state.
File → Save Blockset writes definitions and loaded collisions; Save also writes
the map. Named collision fields or binary hex spinners follow the project format.
For assembly collisions, click a field to browse the project's constants or type
part of a name. For example, both `WAT` and `COLL_WAT` find `WATER`. Matches
starting with the search text come first. Use the arrows and Enter to select,
or click a result. Escape dismisses the list. Tab and Shift+Tab move through
the four quadrants and select the next value for replacement.
You can still type a custom expression without choosing a result.
Drag a sidebar block onto another to swap them; Ctrl/Cmd-drag copies instead.
Edit → Copy Block stores a snapshot; Paste Block pastes that snapshot, while
Swap Block swaps with the copied source's current contents. Ctrl/Cmd+C/V/X
invoke these internal block operations; they do not replace the system clipboard.
Tools → Resize Blockset (Ctrl/Cmd+B) accepts 1–256 blocks. New definitions and
binary collision values start at zero. New assembly rows use `FLOOR` when
the project's first collision constant explicitly defines it as zero. Otherwise
they start blank. Shrinking does not rewrite map IDs. The [roadmap](roadmap.md) tracks remaining native acceptance.

## Undo, save and exit

NG remembers up to 100 actions in order. One drag, fill, swap, block command,
map resize with translated events, event move or field edit, palette import,
or accepted block, tileset, roof or palette draft is one step. Canceling a
draft and changing the displayed palette set do not add steps. An event drag
previews the marker until release. Returning to the starting cell leaves Redo intact. Another edit
after Undo clears Redo. Closing or opening a map starts a new history.

Saving the map keeps map history. Saving or replacing assets retires their
checkpoints. Tiles and roofs share this boundary. Palette export retires
palette checkpoints. Saving or replacing events retires event edits and
history across a resize so that events and map dimensions stay together.

On exit, resolve unexported palettes first. **Save and Exit** then saves
modified tiles, roof, blocks, events and map in order. Choose a destination
for a new map. A canceled chooser or failed write leaves NG open. Earlier
successful writes remain on disk. **Discard and Exit** abandons all remaining
changes. **Cancel** returns to editing.

## Workspace and exports

The status bar shows the selected block before the hovered ID. The right
side shows the tileset and optional roof as space permits. Hover over a
shortened name to read it in full.

File → Export Tilemap writes a headerless `.tilemap` for Tilemap Studio.
Enter four times the map width and height in tiles. Classic projects write
one tile ID per cell. Attributed projects use GBC tile and attribute pairs
in that order. Missing block definitions stop the export.

Help → Check for Updates contacts GitHub only on request. Packaged development
builds look for NG prereleases. Choose **Download** and a new filename to
save a verified package for your platform. Install it manually. The release
page is available if system curl or a matching download is unavailable.


Use Options → Blocks on Right to move the sidebar. Its position is
saved on normal exit. View → Mark Unused Blocks adds orange corners to blocks
absent from the current map. View → Mark Unused Tiles marks tiles absent from
the entire blockset. Tile
checks include both banks. Scripts and other maps can still refer to those
IDs. Check these references before reusing a slot.

In Edit Tileset, expanded 512-tile sheets show 24 rows (384 tiles) on taller
displays. Smaller screens keep 16 rows. Use the scrollbar for the rest.
Holding an arrow repeats one step at a time. In the pixel editor the outline
follows the pointer during a stroke. Hover an off-map event with Rulers on
to see its signed coordinates where visible.

File → Print Blockset copies every block to the clipboard as an image or
exports a PNG. The sheet uses the current graphics, palettes, roof and tile
attributes. Empty cells are black. Choose one of three layouts for block IDs
in ascending order.

- **4 per row** follows the sidebar in a single tall sheet.
- **16 per row** keeps the original export layout and is the default.
- **4 per row, wrapping after 16 rows** puts blocks 64–127 to the right of
  blocks 0–63, and so on.

Grid and IDs start off. IDs follow View → Hexadecimal. Print Blockset remembers
both checkboxes and the layout, even after Cancel or a restart. File → Print
keeps its own settings.

## Palette colors

Tools → Edit Current Palettes (Ctrl/Cmd+Shift+L) opens the color or monochrome
draft. Select a swatch, use the RGB controls (0–31, or 00–1F in hexadecimal
display mode), or enter a six-digit RGB color and press Enter.
The Game Boy field accepts a four-digit hexadecimal value from `$0000` to
`$7FFF`. The low five bits hold red, the next five green and the top five
blue. Committing a packed value uses five bits per channel. Reading it leaves
the exact RGB8 color intact.
Ctrl/Cmd+C/V/X copy, paste, and swap swatches when a text field is not focused.
OK accepts and Cancel discards. View → Palettes selects any of the six sets.
A map with an explicit time opens with that time even indoors. Otherwise
indoor maps and gates use Indoor, and automatic outdoor maps remember your
manual choice. A single-set special palette selects Custom for that map.
Data → Load Palettes (Ctrl/Cmd+L) prompts before replacing edited colors;
Data → Export Palettes writes them independently. As upstream, palette edits alone
do not mark the map dirty. Closing a map retains its palette session. On Exit
you can export edited palettes, discard the remaining edits, or cancel.
Windows' preview swatch opens the native color chooser. Linux and macOS have
the same RGB/hex editing controls; a shared egui graphical picker is planned
for the improvement phase after parity.

Opening or creating a map carries the current palette session forward, including
colors edited before any map was loaded. Default and special palette files only
replace the sets they contain. Each automatic import prompts while colors are
edited: **Cancel** (or Escape) keeps those colors and continues opening the map;
**OK** accepts that import. Cancel affects this palette import, not the map open.
Metadata selects a set after these imports; an active Custom set stays selected.
Roof colors have their own prompt and retain the palette edited flag. As in
upstream, accepting a missing default palette file clears that flag without
resetting colors. Missing/malformed optional roof colors warn and keep the map
open. A malformed accepted default/special import preserves the previous map.

## Events and display

The GUI automatically loads a map's discovered event script, falling back to an
adjacent `.asm` file. New maps do not auto-load events. Data → Load/Save/Reload/
Unload Event Script controls the independent script document; failed reloads
retain the previous edits. Mode → Events (Ctrl/Cmd+Shift+E) enables dragging
and right-click Event Options; Ctrl/Cmd+Shift+B returns to Blocks Mode and Tab
switches modes when no dialog or text control has focus. Shift-click
a warp to open its destination, with the normal unsaved-change prompt. Event
Options retains macro-specific prefix/suffix fields, source lines, warp IDs and
decimal/hex coordinate controls. Short text fields accept with Enter; fields
that open as wrapped multiline inputs insert a newline instead. Their size and
mode stay fixed until you reopen the dialog. Cancel or Escape discards the draft.

View → Show Events and Show Warp IDs control overlays; Events Mode always shows
events. Options → Auto-Load Events controls subsequent opens and is persisted.
Ctrl/Cmd+Shift+A saves events, Ctrl/Cmd+R reloads, and Ctrl/Cmd+Shift+W unloads.
Ctrl+Shift+3 (⌘3 on macOS) toggles warp IDs. Data → View Event Script (Ctrl/Cmd+U) opens the
saved script with the system application associated with .asm files. Double-clicking
an event opens the same file. The system association controls cursor placement.
Opening a script never saves pending event edits; save
first if the external editor should see them. Reload explicitly after editing
externally. Launcher failures are reported without discarding the current draft.
In Events Mode, hovering a block shows its 16px event cell and coordinates.
View → Game Boy Screen (Ctrl/Cmd+Shift+M) toggles a translucent 160×144 guide around
that cell at 100%. It scales with the map. It works without a loaded event script and stays
clipped to the map viewport. Hovering markers uses the original underlying-block
rules; the guide disappears over margins without an underlying block and while
dialogs are active. This option is persisted with the other view preferences.
View → Rulers (Ctrl/Cmd+Shift+R) adds horizontal and vertical event-coordinate
rulers. Their cells track canvas scrolling and zoom, highlighting both halves
of a block in Blocks Mode and the hovered half in Events Mode. Labels include
the map margin and stop at the source coordinate limit; ticks span the viewport.
View → Hexadecimal (Ctrl+Shift+4, ⌘4 on macOS, or the Hex toolbar button) switches ruler
and hover coordinates between decimal and hexadecimal. View → Block IDs
(Ctrl/Cmd+I, or IDs) shows IDs on the map and sidebar in the selected base.
These are display settings: event labels/options keep the number format read
from their script, and toggling the display does not edit or save any data.
View preferences are persisted; Print has independent ID and overlay options.
Exact font/theme matching is deferred; native workflow acceptance remains open.
Grid (Ctrl/Cmd+G) draws the original bottom/right edges in the map and sidebar.
Selections use black/white inset borders, including map hover and sidebar drag
source/target feedback. The light/dark grid colors follow upstream Greybird/Dark;
full native theme matching remains pending.

## Saving and recovery

The [Save sequence](#saving) is not one atomic transaction. Event-only changes
do not rewrite a clean map.

Saving uses upstream's PNG destinations, including separate compound outputs,
and writes two-bit grayscale PNGs. Imported 2bpp/CHR/LZ files remain intact;
subsequent loads prefer the new PNG. Roof overlays remain separate. Palette-map
ASM retains unrelated content and comments; ambiguous structural rewrites fail
before any file is changed. Monochrome mode saves pixels only, so palette changes
in that mode do not persist. Unsafe upstream compound export layouts are rejected.

Block/collision and tileset saves stage before/after bytes and a manifest in a temporary
`.polished-map-recovery-*` directory beside the first output. Normal completion or
successful rollback removes it. Interrupted saves or failed rollback can leave
it for inspection and manual recovery; preserve it until recovery is resolved.
Automatic journal discovery/replay is still pending. Unrelated collision ASM
lines and comments are preserved.

For settings and defaults, see [preferences](preferences.md); for command
placement, see the [menu inventory](menus.md). Headless workflows are documented
in the [CLI guide](cli.md).
