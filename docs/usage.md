# Editing guide

**Caution** — Use a copy of your project for tests. A save can replace several files.
The [compatibility guide](compatibility.md) gives the limits of the compatibility tests.

## Open a project

1. Select **File → Open**.
2. Select a map in the project. You can also drop a map on the map area.
3. Examine the width and height in blocks.
4. Select the tileset. If necessary, select a roof.
5. If the editor cannot find your project, expand **Project options**.
6. Use **Browse…** to select the project folder. If you enter the path manually, select **Reload project options**.
7. Examine the list of tilesets and the roof palettes.
8. Select **OK**.

The editor uses only the first file in a drop. It ignores drops on other controls and during a modal dialog.
**Options → Drag and Drop** controls transfers in the editor.

The editor searches the map folder and its parent folders.
It uses the nearest folder with `Makefile`, `makefile`, `main.asm`, `layout.link` or `polished-map.cfg`.
For custom asset paths, palette order or tile attributes, see [Project configuration](project-configuration.md).

Keep the project files together. The automatic search for graphics, events and palettes rejects links to files beyond the project root.
On Windows, you can open a map in a WSL project through `\\wsl$\Ubuntu\home\…` or `\\wsl.localhost\Ubuntu\home\…`.

### Map dimensions

The editor can get the dimensions and tileset from a name such as `Town.20x18.johto.blk`.
It also reads map constants and headers. The filename has priority over the same information in the project.
For a shared block file, use the dimensions for the map that you want to edit.

The size list gives width and height pairs for the block count.
The editor gives preference to multiples of 10 × 9 blocks.
For assembly files, the count comes from the decoded data.
If the editor finds no size, the initial fields show 10 × 9.
The [command line](cli.md) requires dimensions if the name and project do not supply them.

### Tilesets and roofs

Polished Map NG uses one editor for these two formats.

| Format | Color and tile data | Binary map files |
|---|---|---|
| Classic | The palette map gives a palette for each tile. Without a palette map, the editor uses monochrome graphics. | `.blk` |
| Attributed | Each tile in a block has a palette, bank, horizontal flip, vertical flip and priority. | `.ablk` or `.blk` |

A `.blk` extension alone cannot identify the format.
**Project options** shows the format and tile capacity for the selected assets.
If the list has no tilesets, the editor disables **OK**.
New attributed maps use `.ablk` by default. For an assembly map, select a binary destination.

Numbered tilesets can have labels such as `01: JOHTO`.
A compound tileset can have a name such as `main.before,after`.
The editor loads the additional graphics and uses rows of 16 tiles.
For a roof, the editor lists the files in `gfx/tilesets/roofs` without their extensions.
Select **(none)** to see the base tileset.

The roof table and map group count can identify the roof palette layout.
For a table with three sets, the editor reads the color sequence from a comment.
If the sequence is unclear, examine **Roof Palettes**.
An explicit selection in the dialog has priority for that map.

## Map editing

In **Blocks** mode, select a block in the sidebar.
Click the map to place the block. Drag to paint a line of blocks.
Right-click a block on the map to select it in the sidebar.

| Action | Windows and Linux | macOS |
|---|---|---|
| Fill an area of identical blocks | Shift+click | Shift+click |
| Replace all occurrences of a block | Ctrl+click | Command+click |
| Exchange two block IDs on the map | Alt+click | Option+click |
| Open Edit Block from the map | Shift+right-click | Shift+right-click |

On macOS, Control+click acts as a right-click.
In the mouse instructions below, use Command for Ctrl and Option for Alt on macOS.

**Tools → Resize Map** has nine anchors.
The editor fills new cells with block 0.
It moves editable events by two event cells for each block of movement.
Event coordinates stay within their permitted limits.
Also update the dimension constants and any dimensions in the filename.

### Theme

Select **View → Theme Style**.
**Standard** uses neutral grays. **Cool** uses blue-gray surfaces.
**High Contrast** uses stronger outlines and opaque event markers.
To change between light and dark colors, press F9.
The style does not change the map palettes or the exported image.

### Interface scale

Select **View → Interface Scale**.
Select **Normal (100%)**, **Large (125%)** or **Extra Large (150%)**.
The setting changes text, controls and the block picker.
The map keeps its magnification.
The editor keeps the interface setting for the next session.
If a dialog is larger than the available area, use its scrollbars to reach the other controls.

### Map scale

Select **View → Map Scale** for 100%, 200%, 300% or 400%.
The toolbar magnifiers change the scale by one step.
To zoom at the pointer, hold Ctrl and turn the mouse wheel over the map.
On macOS, you can also hold Command.
Scroll up to zoom in or down to zoom out.
**View → Zoom** changes 100% to 200%. At a larger scale, it returns to 100%.
The sidebar has a maximum scale of 200%.

Complete a stroke or an event drag before a scale change.
A scale change cancels an incomplete drag.
The wheel keeps the same map position under the pointer until you reach a scroll limit.
Other scale controls keep the center of the map area in view where possible.
The scale has no effect on the size of dialogs or exported images.

### Scroll controls

| Control | Result |
|---|---|
| Wheel or middle drag | Scroll the map, sidebar or tile sheet under the pointer. |
| Ctrl+wheel over the map | Change the map scale in Blocks mode or Events mode. |
| Scrollbar arrow | Move one block, tile row or list item. Hold the arrow to repeat. |
| Track beside the thumb | Move one page. Hold the button to continue toward the pointer. |
| Shift+click on the track | Move directly to that position. |
| Arrow key over the map or sidebar | Move one step if another control does not have the keyboard focus. |

A long list and its preview scroll independently.
When you scroll the list, the selection does not change.
On a tall display, a sheet of 512 tiles can show 24 rows (384 tiles).
On a short display, it shows 16 rows.

### Number fields and dialogs

- Use Tab or Shift+Tab to select the next or previous number. The arrow buttons do not add tab stops.
- Use Up or Down to change a number. The value goes to the opposite limit after the last step.
- Enter a number. Press Enter to apply it to the field. The dialog stays open.
- To reset a number, middle-click the field. This applies to resize values, map capacity, event coordinates and binary collisions.
- In the palette editor, middle-click a slider or number to restore the channel value for the selected swatch.
  The slider stops at each limit. Use Left or Right for one step.

The editor limits a typed value to the permitted range when you press Enter or leave the field.
**OK** applies the changes. **Cancel** discards them.
Escape closes an open list first. A second Escape cancels the dialog.
On macOS, Command+period also cancels a dialog.

## Edit Block

Right-click a block in the sidebar. Release the button on the same block.
Select a tile in the sheet. Click a cell of the 4 × 4 block to place the tile.
Right-click a cell to select its tile. The title shows the active pattern.

| Keys during a click | Pattern | Source tiles |
|---|---|---|
| None | One tile | The selected tile |
| Shift | Place 2/2 | Two consecutive tiles in a checkerboard |
| Ctrl | Place 2x2 | Two rows from the sheet, 16 IDs apart |
| Ctrl+Shift | Place 4x4 | Four rows from the sheet, 16 IDs apart |
| Alt | Place 2+2 | Two consecutive rows of two tiles |
| Alt+Shift | Place 4+4+4+4 | Four consecutive rows of four tiles |
| Ctrl+Alt | Place 2-2 | The second row starts two IDs before the first. |
| Ctrl+Alt+Shift | Place 4-4-4-4 | Each row starts four IDs before the previous row. |

Patterns start at the selected cell. The block edge limits the pattern.
In **Edit Block**, **Edit Tileset** and **Edit Roof**, each grid has one tab stop.
Use the arrow keys to move in the grid. Press Space or Enter to select a tile or paint a cell.

### Collisions

Binary collisions use hexadecimal numbers. Assembly collisions use names or expressions.
To find an assembly constant, enter part of its name.
For example, a search for `WAT` or `COLL_WAT` gives `WATER`.
Names that start with the search text come first.

Select a result with the arrow keys. Press Enter to use it.
You can also enter an expression directly.
Escape closes the list. Tab and Shift+Tab select the value in the next or previous quadrant.

### Copy, exchange and resize blocks

- Drag a sidebar block onto another block to exchange their contents. Ctrl+drag copies the source block.
- **Edit → Copy Block** keeps a copy for **Paste Block**.
  **Swap Block** exchanges the current contents of the source and destination.
  These commands do not use the system clipboard.
- **Tools → Resize Blockset** accepts 1 to 256 blocks. New definitions and binary collisions start at zero.
  New assembly rows use `FLOOR` if the first constant explicitly sets `FLOOR` to zero.
  Otherwise, the new fields are empty.

**Caution** — Examine the map IDs before you decrease the block count.
The editor does not change IDs that refer to removed blocks.

## Tileset and roof editing

Select **Tools → Edit Tileset**. Select a tile in the sheet.
Click or drag to paint pixels. Right-click to select a hue.

Shift+click fills an area. Ctrl+click replaces a hue. Alt+click exchanges two hues.

| Control | Action |
|---|---|
| 1 to 4 | Select white, light gray, dark gray or black. |
| Alt+1 to Alt+8 | Select a palette. |
| Ctrl+C, Ctrl+V, Ctrl+X | Copy, paste or exchange a tile in the editor. |
| Delete | Clear the tile. |
| Drag, Ctrl+drag | Exchange tiles or copy a tile. |
| Ctrl+Shift+C, Ctrl+Shift+V | Copy or paste an image with the system clipboard. |

The image copy uses grayscale. An image paste changes only the selected 8 × 8 tile.
A small image leaves the other pixels unchanged. The editor clips the image to the tile.

**Tools → Edit Roof** shows nine tiles with the last row at the top.
The pixel and clipboard controls also work here.
The roof editor has no palette or Delete controls.
**File → Save Roof** writes the roof to its own 24 × 24 grayscale PNG file.

### Change the tileset or roof

1. Select **Tools → Change Tileset** or **Tools → Change Roof**.
2. If a prompt appears, confirm which changes to discard.
3. Select an item to see a grayscale preview.
4. Select **OK** to load it. To keep the current data, select **Cancel**.

If you select the current name, the editor reads the files again.
A load error leaves the previous assets in memory.

**Change Roof** replaces the roof only. If the previous roof had changes, the new roof can show a change indicator.
Select **(none)** to remove the roof.

**Change Tileset** loads the graphics, block definitions, collisions and current roof.
The map IDs, map history and events stay in memory.
Each format keeps its own palette colors.
If the new blockset has fewer blocks, the selection can return to zero.
If the new blockset has no block with the copied ID, the editor clears the block clipboard.

A change between classic and attributed tilesets requires **Save As** for the map.
The editor does not convert tileset files or change the map header.
Examine the map dimensions and tileset in the proposed filename before you save.

## Palette colors

**View → Palettes** selects Morn, Day, Night, Dark, Indoor or Custom.
A time in the map data has priority on indoor and outdoor maps.
Otherwise, indoor maps and gates use Indoor. Outdoor maps with automatic selection use your last manual selection.
A special palette file with one set selects Custom for that map.

1. Select **Tools → Edit Current Palettes**.
2. Select a swatch.
3. Use one of the controls in the table.
4. If you enter a hexadecimal value, press Enter.
5. Select **OK**.
6. To save the colors in a file, select **Data → Export Palettes**.

| Control | Input |
|---|---|
| R, G, B | 0 to 31, or `00` to `1F` in hexadecimal mode |
| Hex | Six hexadecimal digits for red, green and blue |
| Game Boy | Four hexadecimal digits from `0000` to `7FFF` |
| Color sample beside Hex | The RGB and HSV color selector |

Select the color sample to open **Choose Color**.
Drag on the vertical strip to change the hue.
Drag in the square to change saturation and value.
You can also use the arrow keys or type the values.
The RGB inputs have a range of 0 to 255.
The hue uses degrees. Saturation and value use percentages.

Select the first sample to restore the original color.
Select **OK** to put the new color in the palette draft.
To keep the previous color, press Escape.
To apply the complete draft, select **OK** in Edit Current Palettes.

The Game Boy value uses bits 0 to 4 for red, 5 to 9 for green and 10 to 14 for blue.
The display of this value does not change the eight-bit channels.
If you enter a Game Boy value, each channel has five bits of precision.
When no text field has focus, the copy, paste and swap shortcuts operate on swatches.

A swatch copy and a palette export use the five high bits of each channel.
A swap keeps all eight bits. See the [color conversion example](compatibility.md#color-conversion).

### Palette imports

**Data → Load Palettes** reads the selected file. It replaces only the corresponding sets in memory.
An open or new map keeps the current colors until the editor loads other colors.
A palette edit does not change the map file.
The colors stay in memory when you close a map.

If you have unsaved colors, each automatic import can show a prompt.
**Cancel** keeps the colors and continues the map operation.
**OK** accepts that import. A default or special palette file with invalid data stops the map change.
If a default file is absent, acceptance can clear the change indicator without a change to the colors.

Roof colors have their own prompt. An import keeps the previous change indicator.
If the file is absent or incorrect, the editor shows a message and keeps the map open.
See [preferences](preferences.md) for the automatic import options.

## Events and display

**Options → Auto-Load Events** lets the editor look for a script when you open a map.
If necessary, it tries an adjacent `.asm` file. New maps start without an event script.
**Data → Load Event Script** opens a script manually.

1. Select **Mode → Events**. Tab changes modes when the map has focus.
2. Drag an event to a new cell. Release the mouse button to complete the move.
3. Right-click a marker to open **Event Options**.
4. Change the coordinates or the fields for the macro.
5. Select **OK**.
6. Select **Data → Save Event Script** to save only the script.

Enter accepts a short field. In a field with multiple lines, Enter adds a line.
The field keeps its initial mode until you open the dialog again.
Shift+click a warp to open the destination map if the editor can find it.

Double-click an event to open the saved script in the system application for `.asm` files.
**Data → View Event Script** does the same.
To see your changes in the external editor, save the script first.
After an external change, select **Data → Reload Event Script**.
A failed reload keeps your changes. **Unload Event Script** closes only the script.

| View command | Effect |
|---|---|
| Show Events | Shows markers in Blocks mode. Events mode always shows them. |
| Show Warp IDs | Shows the numbers of warps. |
| Game Boy Screen | Shows a 160 × 144 pixel guide at 100% in Events mode. The guide follows the event cell under the pointer. |
| Object Sprites | Shows supported project graphics in place of object markers. |
| Connections | Shows a dim strip of each connected map in the margin. |
| Palette Swaps | Shows the colors from the palette swap rectangles in the map script. |
| Palette Swap Bounds | Shows the numbered rectangles on the active map. |
| Overcast | Uses the overcast tables for a map with palette swaps. |
| Rulers | Shows event coordinates. Blocks mode highlights a block. Events mode highlights one event cell. |
| Hexadecimal | Changes the number base for coordinates and IDs. The script keeps its number formats. |
| Block IDs | Shows IDs on the map and in the sidebar. |
| Grid | Shows the bottom and right edges of the blocks. |

### Identify an object

Select **View → Show Events** or use Events mode.
Select **View → Object Sprites**.
The editor shows one frame for each supported object.
For example, Pallet Town in pokered and pokeyellow shows Oak, the girl and the fisher.
Polished Crystal uses red for items, green for key items and yellow for TMs and HMs.
It shows the usual marker for an unknown movement or a missing image.
An object with a source coordinate below −6 has no marker.
A resize keeps its original position.

To edit an object, select **Mode → Events**.
To move a large sprite, drag any of its cells.
At an overlap, the last event has priority.
To edit the event, right-click the sprite.
To see only the markers, clear **Object Sprites**.
Print uses the event markers.

### Examine a connection

Select **View → Connections**.
The editor shows up to three blocks of each connected map.
You can compare a path on the active map with the path across the boundary.
Connected events and object sprites appear in gray.
If events share a position, the active event covers the connected event.
Drag the active event away to see the connected event.

The editor cannot change a connected map in this view.
To open that map, Shift+click its strip.
If two strips overlap, the last visible declaration has priority.
To keep the current map and its changes, select **Cancel** at the confirmation.
On the active map, Shift+click still fills blocks or follows a warp.

### Preview palette swaps

An attributed map can have a static palette swap list.
For these maps, the editor enables the preview by default.
Use **View → Palette Swaps** to show or hide the effects.

Under **View → Palettes**, select **Morn**, **Day**, **Night** or **Custom** (evening).
**Dark** and **Indoor** have no outdoor swaps.
If the project has overcast tables, select **View → Overcast** to use them.

The overview shows each 16 × 16 pixel cell with the colors for that position.
To simulate one player position, select Events mode and **View → Game Boy Screen**.
Move the pointer over the map.
The last cell sets the colors for the whole map.
For example, open Goldenrod City in [Polished Crystal](https://github.com/Rangi42/polishedcrystal/tree/cc0884a9ead5f7fc5a8ebb0f822b78097698342a).
Move from cell (21, 7) to cell (22, 7).
Compare the museum roof colors at these two positions.

Print and Copy use the same colors as the preview.
The preview does not change the palette editor, the block sheet or the map script.

The editor reads one unconditional `usepaletteswap` list in a `MAPCALLBACK_CMDQUEUE` callback.
The list can have up to eight `paletteswap` entries and ends with `db -1`.
Each entry specifies X limits, Y limits, a background slot, an outside palette and an inside palette.
Use decimal or `$` hexadecimal coordinates.
The lower limits are inclusive. The upper limits are exclusive.

The editor reads the entries in file order.
`NULL` keeps the previous result.
`PAL_BG_*` selects a background palette.
`GROUP_*` replaces the two middle roof colors for the specified group.
A palette label selects a file in `data/tileset_palettes.asm` with four normal sets and four overcast sets.
If the script uses an unsupported expression, the editor reports the problem and omits the preview.

### Edit palette swap bounds

To see the rectangles, select **View → Palette Swap Bounds**.
This option is independent of **Palette Swaps**.
The numbers give the order of the entries in the script.
Print and Copy exclude the outlines.

1. Load the event script for the active map.
2. Select **Mode → Events**.
3. To move a rectangle, drag its interior.
4. To change its size, drag a border or a corner.
5. To enter exact values, right-click the rectangle.

An event has priority over the rectangle below it.
For overlapping rectangles, use **Tools → Edit Palette Swap Bounds…**.
This command also gives access to rectangles outside the map.
Move the pointer over a row label to see the source line and the two palette names.

Enter the limits in event cells from 0 through 255.
The left and top limits are inside the rectangle.
The right and bottom limits are outside it.
For example, left 1 and right 4 include columns 1, 2 and 3.
The editor shows only the part inside the map.
A limit of 255 can extend past the map.

Select **OK** to apply the changes in one step.
To discard the changes in the dialog, select **Cancel**.
Use **Edit → Undo** to reverse an edit before you save.
To save event and rectangle edits together, select **Data → Save Event Script**.
The editor changes only the coordinates that you edit in each `paletteswap` entry.

## Workspace and exports

The status bar shows the selected block and the block under the pointer.
The right side shows the tileset and roof if space permits.
To see a full name, move the pointer over the short name.
**Options → Blocks on Right** moves the sidebar.

**View → Mark Unused Blocks** marks blocks with no reference in the current map.
**View → Mark Unused Tiles** checks the full blockset. For attributed tiles, it checks the two banks.
An orange corner shows each result.
Examine scripts and other maps before you use an ID again.

**View → Mark Duplicate Blocks** shows a cyan number in the lower left corner of each subsequent copy in the sidebar.
This number is the first matching block ID.
The tile IDs, tile attributes and available collision values must agree.

**View → Mark Duplicate Tiles** adds a cyan triangle to each subsequent copy in **Edit Block** and **Edit Tileset**.
Move the pointer over the tile to see the first matching ID.
Classic tiles must have the same pixels, palette and priority.
For attributed tiles, the editor compares pixels across both banks.
The editor skips empty slots and roof replacements.

The orange and cyan marks can appear together.
The marks do not change data.
Before you replace a block or tile, check other maps and scripts for references to its ID.

### Print a map or blockset

**File → Print** has options for Grid, IDs, Priority, Events and Warp IDs.
**Copy** puts the image on the clipboard. **Export** writes a PNG file.

**File → Print Blockset** uses the current graphics, palettes, roof and tile attributes.
The image shows all blocks in ID sequence. Empty cells are black.

| Layout | Result |
|---|---|
| 4 per row | One column of groups as in the sidebar |
| 16 per row | The default layout |
| 4 per row, wrapping after 16 rows | Blocks 64 to 127 appear to the right of blocks 0 to 63. Each additional group follows the same sequence. |

Each print dialog has its own settings for Grid and IDs.
IDs use the number base in **View → Hexadecimal**.
**Cancel** closes the dialog and keeps the print options.

### Export a tilemap

**File → Export Tilemap** writes a `.tilemap` file without a header.
For Tilemap Studio, multiply each map dimension in blocks by four to get the dimension in tiles.
A classic map gives one ID byte per tile. An attributed map gives a tile byte and then an attribute byte.
A missing block definition stops the export.

## Undo, save and exit

The editor keeps a maximum of 100 steps.
A stroke, fill, exchange, event move or accepted change to a draft uses one step.
A change to one or more palette swap rectangles also uses one step.
A map resize and its event changes use one step.
An event drag that ends in the initial cell does not change the history.

A new edit clears Redo. A map open or close starts a new history.
A map save keeps the map history.

An asset save or replacement removes the related steps. Tiles and roofs share this limit.
A palette export removes palette steps.
A script save or replacement removes event and palette swap steps and the history through the last applicable resize.

## Saving

**File → Save** processes changed data in this sequence.

1. Tileset
2. Roof
3. Blockset and collisions
4. Event script
5. Map

Acknowledge each message to continue.
To save only one type of data, use the applicable command in **File** or **Data**.
**Save As** selects a destination for the map.
Use **Data → Export Palettes** to save the palette colors.

**Caution** — After an error or a canceled file selection, examine the files.
The save sequence stops. Files from earlier steps keep their changes.

The editor writes two-bit grayscale PNG files for graphics.
A compound tileset can have more than one output file.
The editor rejects layouts that it cannot export safely.
It keeps the 2bpp, CHR and LZ source files. The next time you open the map, the PNG files have priority.

Monochrome tilesets save pixels only.
The editor keeps unrelated lines and comments in assembly files for collisions and palette maps.

A map can exceed the [map capacity](preferences.md#map-capacity).
A classic blockset with collisions can exceed 128 blocks.
The editor can show a message after a save. The message does not change the game limits.

### Recovery files

For blockset and tileset saves, the editor can make a `.polished-map-recovery-*` folder beside the first output.
It contains a manifest and copies of the data before and after the change.
A successful save or rollback removes this folder.

When you open or create a map, the editor checks the standard and configured output folders.
It shows each interrupted save before Map Options.
Check the project path, the file names and the state of each file.
Close other programs that can change these files.

- **Finish Save** writes the remaining files from this save.
- **Roll Back** restores the original files. It removes new files only if their contents match this save.
- **Skip** keeps the current files and the recovery folder. The files can be from different saves.
- **Cancel** stops the open operation. It does not reverse previous recovery decisions.

Each decision applies to one group of files.
The editor checks the files again before a write.
If a file changed or the editor cannot verify the group, it does not offer a write.
Keep the recovery folder.
Make a copy of the project before manual recovery.
Compare the manifest and files with your last backup.

The [CLI](cli.md#file-recovery) can also find recovery folders in other project directories.
If the project configuration does not identify the files as a related group, inspect them manually.

### Exit

If you have palette changes, export them or discard them.
**Save and Exit** saves the other changes in the sequence above.
An error or a canceled destination leaves the editor open.
**Discard and Exit** discards the remaining changes.
**Cancel** returns to the editor.

See also [menus and shortcuts](menus.md), [preferences](preferences.md) and [installation and updates](../INSTALL.md).
