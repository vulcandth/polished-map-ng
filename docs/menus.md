# Menus and shortcuts

Polished Map NG uses **File, Data, Edit, View,
Mode, Tools, Options, Help**. Commands are disabled when their required document
or asset is unavailable. See the [editing guide](usage.md) for workflows and
[preferences](preferences.md) for defaults and persistence.

| Menu | Commands |
|---|---|
| File | New, Open, Open Recent/Clear Recent, Close, Save, Save As, Save Map, Save Blockset, Save Tileset, Save Roof, Print, Print Blockset, Export Tilemap, Exit |
| Data | Load, Save, View, Reload and Unload Event Script; Load/Export Palettes; Load Roof Colors |
| Edit | Undo, Redo, Copy/Paste/Swap Block |
| View | Grid, Rulers, Zoom, Map Scale, Block IDs, Hexadecimal, Show Priority, Game Boy Screen, Show Events, Show Warp IDs, Palettes, Mark Unused Blocks, Mark Unused Tiles, Dark Theme, Transparent, Full Screen |
| Mode | Blocks, Events, Switch Mode |
| Tools | Resize Blockset, Resize Map, Change/Edit Tileset, Change/Edit Roof, Edit Current Palettes |
| Options | Format-specific tile controls, Roof Palettes, Auto-Load Events/Special Palettes/Roof Colors, Blocks on Right, Drag and Drop, Overworld Map Size |
| Help | Help, Check for Updates, About |

If an in-window menu is too tall, scroll with the wheel or scrollbar.
Up and Down keep the focused command in view. Each menu opens at the top.

On macOS the desktop editor uses the system menu bar. About and Quit
(Command+Q) are in the application menu. Command+H hides the application.
The Mac menu bar keeps system checkmarks and Help search. It omits
decorative icons so command titles line up.
Windows and Linux keep File → Exit (Alt+F4) and show matching toolbar icons
where the mark column is free. The color wheel under View opens the palette
sets. The swatch under Tools opens Edit Current Palettes.

Options → Blocks on Right moves the sidebar. View → Mark Unused Blocks
and View → Mark Unused Tiles control the orange corner marks. See [workspace controls](usage.md#workspace-and-exports).

## Keyboard navigation

Use Ctrl on Windows/Linux and Command on macOS for the shortcuts below unless
noted otherwise. Text entry and modal dialogs take precedence over main-window
commands. In the embedded menu bar, Alt+letter opens a menu, arrow keys
navigate and Enter activates. Escape closes the current menu or cancels a
dialog. On macOS, ⌘. also cancels the active dialog. A number field consumes
Enter to commit its value before the dialog can be accepted.

| Action | Shortcut |
|---|---|
| New / Open / Close | Ctrl/Cmd+N / O / W |
| Save / Save As | Ctrl/Cmd+S / Shift+S |
| Undo / Redo | Ctrl+Z / Ctrl+Y on Windows and Linux, ⌘Z / ⇧⌘Z on Mac |
| Copy / Paste / Swap Block | Ctrl/Cmd+C / V / X |
| Print | Ctrl/Cmd+P |
| Resize Blockset / Map | Ctrl/Cmd+B / E |
| Change / Edit Tileset | Ctrl/Cmd+Shift+T / T |
| Change / Edit Roof | Ctrl/Cmd+Shift+F / F |
| Edit Current Palettes | Ctrl/Cmd+Shift+L |
| Load / Save Event Script | Ctrl/Cmd+A / Shift+A |
| View / Reload / Unload Event Script | Ctrl/Cmd+U / R / Shift+W |
| Load Palettes | Ctrl/Cmd+L |
| Grid / Block IDs | Ctrl/Cmd+G / I |
| [Map Scale](usage.md#map-scale) → Zoom In / Zoom Out | Ctrl/Cmd+Plus / Minus |
| Rulers / Show Priority | Ctrl/Cmd+Shift+R / Shift+P |
| Game Boy Screen / Show Events | Ctrl/Cmd+Shift+M / Shift+V |
| Show Warp IDs / Hexadecimal | Ctrl+Shift+3 / Ctrl+Shift+4 on Windows and Linux, ⌘3 / ⌘4 on Mac |
| Blocks / Events / Switch Mode | Ctrl/Cmd+Shift+B / Shift+E / Tab |
| Dark Theme / Transparent | F9 / F10 |
| Full Screen | Control-Command-F (⌃⌘F) on Mac, F11 on Windows and Linux |
| Help / About | F1 / Ctrl/Cmd+/ |

On Windows and Linux, Ctrl+H and Ctrl+Shift+H still open Change Tileset
and Change Roof. On macOS use ⇧⌘T and ⇧⌘F. Command+H remains Hide.

Block digit bindings use **physical Ctrl on every platform**: Ctrl+digit assigns
one digit to the selected block, Ctrl+Shift+digit clears it, and the digit selects
and reveals its bound block. Bindings last only for the session. Assignment and
clearing also trigger overlapping View shortcuts on Windows and Linux.
On macOS, Command+digits leave the block bindings and selection alone.
Bound Alt+digits select a block before Open Recent. Unbound Alt+1 through
Alt+0 open the recent entries.

## Options by document format

The Options menu always shows both tile-control groups. The inactive
group is disabled; both are disabled before opening a map.

- Classic assets: Tile Priority and 256 Tiles. Missing palette maps select monochrome
  automatically and show priority controls unchecked and disabled. On color tilesets,
  Tile Priority enables editing priority attributes. View → Show Priority controls their overlay.
- Attributed assets: 512 Tiles and `$0:80-FF Before $1:80-FF`. Bank ordering is
  disabled when 512 Tiles is off. Priority belongs to each tile occurrence, so
  Tile Priority stays checked and read-only. View → Show Priority toggles the overlay.

Roof Palettes chooses how later roof-color imports interpret their table:
Custom; Morn + Day, Night; Morn, Day, Night; Morn + Day, Night, Custom; or
Morn, Day, Night, Custom. Changing it in Polished Map NG reloads the active
outdoor map group's colors when Auto-Load Roof Colors is enabled. Edited
palettes prompt before loading. Open/New can infer the layout or accept an
explicit override under Project options.

Drag and Drop controls internal block/tile/roof/palette transfers (drag swaps,
Ctrl-drag or Command-drag copies). It does not disable painting, event movement or external file
opening. External drops open the first file dropped over the map workspace,
using the normal Open options and unsaved-change guard.

Overworld Map Size sets the post-save warning threshold, not the map dimensions
or the game's actual capacity. See [saving](usage.md#saving).

## Window and help commands

Dark Theme switches the supported light/dark styles without changing map colors.
Transparent requests 75% opacity; unsupported desktop capabilities produce an
error and preserve the last accepted setting. Full Screen reflects the native
window state. Escape does not exit fullscreen or close the main window.

Help opens a resizable nonmodal window. Press Ctrl/Cmd+F in that
window to search. Enter and Shift+Enter cycle through highlighted matches in either
direction. Escape closes the search bar first. About is modal and retains project and
asset attribution. Both work before opening a map. Their OK buttons, Enter and
Escape dismiss them without editing the project.

## Geometry and interaction gates

Source-derived sizing, popup behavior, native adapters and their verification
limits belong in [compatibility evidence](compatibility.md). Current definitions
are in [menu specifications](../crates/gui/src/editor/menu_popup/specs.rs) and
[command dispatch](../crates/gui/src/editor/menus.rs). Native acceptance and deferred
appearance matching are tracked in the [roadmap](roadmap.md).
