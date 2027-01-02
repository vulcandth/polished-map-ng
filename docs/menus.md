# Menus and shortcuts

If the necessary data is unavailable, the editor disables the applicable commands.
When a text field or dialog has focus, it can use a shortcut before the main window.

On Windows and Linux, press Alt and the menu letter together.
Use the arrow keys to move through the menu.
Press Enter to select a command. Press Escape to close the menu.
To see more items in a long menu, use the wheel or scrollbar.

On macOS, use the system menu bar.
The application menu contains **About** and **Quit**.
Command+H hides the application.

## Keyboard shortcuts

| Menu | Command | Windows and Linux | macOS |
|---|---|---|---|
| File | New… | Ctrl+N | Command+N |
|  | Open… | Ctrl+O | Command+O |
|  | Close | Ctrl+W | Command+W |
|  | Save | Ctrl+S | Command+S |
|  | Save As… | Ctrl+Shift+S | Command+Shift+S |
|  | Print… | Ctrl+P | Command+P |
|  | Exit or Quit | Alt+F4 or Ctrl+Q | Command+Q |
| Data | Load Event Script… | Ctrl+A | Command+A |
|  | Save Event Script | Ctrl+Shift+A | Command+Shift+A |
|  | View Event Script | Ctrl+U | Command+U |
|  | Reload Event Script | Ctrl+R | Command+R |
|  | Unload Event Script | Ctrl+Shift+W | Command+Shift+W |
|  | Load Palettes… | Ctrl+L | Command+L |
| Edit | Undo | Ctrl+Z | Command+Z |
|  | Redo | Ctrl+Y | Command+Shift+Z |
|  | Copy Block | Ctrl+C | Command+C |
|  | Paste Block | Ctrl+V | Command+V |
|  | Swap Block | Ctrl+X | Command+X |
| View | Grid | Ctrl+G | Command+G |
|  | Rulers | Ctrl+Shift+R | Command+Shift+R |
|  | Map Scale → Zoom In | Ctrl+Plus | Command+Plus |
|  | Map Scale → Zoom Out | Ctrl+Minus | Command+Minus |
|  | Interface Scale |  |  |
|  | Block IDs | Ctrl+I | Command+I |
|  | Hexadecimal | Ctrl+Shift+4 | Command+4 |
|  | Show Priority | Ctrl+Shift+P | Command+Shift+P |
|  | Game Boy Screen | Ctrl+Shift+M | Command+Shift+M |
|  | Show Events | Ctrl+Shift+V | Command+Shift+V |
|  | Show Warp IDs | Ctrl+Shift+3 | Command+3 |
|  | Object Sprites |  |  |
|  | Connections |  |  |
|  | Palette Swaps |  |  |
|  | Palette Swap Bounds |  |  |
|  | Overcast |  |  |
|  | Theme Style |  |  |
|  | Dark Theme | F9 | F9 |
|  | Transparent | F10 | F10 |
|  | Full Screen | F11 | Control+Command+F |
| Mode | Blocks | Ctrl+Shift+B | Command+Shift+B |
|  | Events | Ctrl+Shift+E | Command+Shift+E |
|  | Switch Mode | Tab | Tab |
| Tools | Resize Blockset… | Ctrl+B | Command+B |
|  | Resize Map… | Ctrl+E | Command+E |
|  | Change Tileset… | Ctrl+Shift+T | Command+Shift+T |
|  | Edit Tileset… | Ctrl+T | Command+T |
|  | Change Roof… | Ctrl+Shift+F | Command+Shift+F |
|  | Edit Roof… | Ctrl+F | Command+F |
|  | Edit Current Palettes… | Ctrl+Shift+L | Command+Shift+L |
|  | Edit Palette Swap Bounds… |  |  |
| Help | Help | F1 | F1 |
|  | About | Ctrl+/ | Command+/ |

For **Zoom In**, the equals key also works.
The editor accepts the plus and minus keys with or without Shift.
On Windows and Linux, Ctrl+`]` and Ctrl+`[` also change the scale.
Ctrl+H and Ctrl+Shift+H open **Change Tileset** and **Change Roof** on these systems.

**View → Zoom** changes between the normal and enlarged map views.
**View → Map Scale** gives four [scale settings](usage.md#map-scale).
Tab changes the mode when no text field or dialog uses it.
Escape cancels a modal dialog unless a list or another control uses it first.
On macOS, Command+period also cancels a dialog.

### Block shortcuts

Use the physical Ctrl key on all platforms for these block assignments.

| Keys | Result |
|---|---|
| Ctrl+digit | Assign the digit to the selected block. |
| Digit | Select the assigned block and show it in the sidebar. |
| Ctrl+Shift+digit | Remove the assignment. |
| Alt+digit | Select the assigned block. Without an assignment, open the applicable recent map. |

Assignments apply to the current session.
On Windows and Linux, Ctrl+Shift+3 and Ctrl+Shift+4 also operate the applicable **View** commands.
On macOS, Command+digit does not change the block assignments.

## Other commands

| Menu | Commands without a fixed shortcut |
|---|---|
| File | Open Recent, Clear Recent, Save Map, Save Blockset, Save Tileset, Save Roof, Print Blockset…, Export Tilemap… |
| Data | Export Palettes…, Load Roof Colors |
| View | Zoom, Map Scale, Interface Scale, Palettes, Mark Unused Blocks, Mark Unused Tiles, Mark Duplicate Blocks, Mark Duplicate Tiles |
| Options | Tile Priority, 256 Tiles, 512 Tiles, VRAM Bank Order, Roof Palettes, Auto-Load Events, Auto-Load Special Palettes, Auto-Load Roof Colors, Blocks on Right, Drag and Drop, Overworld Map Size… |
| Help | Check for Updates… |

See the [editing guide](usage.md) for clipboard commands, mouse controls, exports and the save sequence.
See [preferences](preferences.md) for initial values.

### Options by document format

Before you open a map, the editor disables the two groups of tile controls.
The selected tileset determines the available group.

- **Classic** — **256 Tiles** changes the tile range. **Tile Priority** permits priority changes on color tilesets.
  Monochrome tilesets have no priority controls available.
- **Attributed** — **512 Tiles** permits the full range.
  **VRAM Bank Order** selects the [sequence of tile groups](project-configuration.md#tile-attributes).
  Each tile in a block has a priority bit. **Tile Priority** stays on.

**View → Show Priority** changes the overlay where priority data exists.
**Roof Palettes** sets the color sequence for an import.
The menu gives these choices.

- Custom
- Morn + Day, Night
- Morn, Day, Night
- Morn + Day, Night, Custom
- Morn, Day, Night, Custom

If **Auto-Load Roof Colors** is on, a layout change can reload the colors for the current outdoor map group.
The editor requests confirmation for unsaved colors.

### Help and window controls

In **Help**, press Ctrl+F on Windows and Linux or Command+F on macOS.
Enter moves to the next result. Shift+Enter moves to the previous result.
Escape closes the search field first.
The Help window can stay open while you edit. **About** is a modal dialog.

**Transparent** requests 75% opacity for the window.
If the desktop cannot apply the change, the editor shows an error.
Escape does not close the main window or exit full screen.
See [Updates](../INSTALL.md#updates) for the manual update check.
