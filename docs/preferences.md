# Preferences

Polished Map NG saves preferences on a normal exit.
It does not save the project automatically.
If you cancel an exit, the session stays open.
The two map formats use the same application settings.

## Initial settings

| Setting | Initial value |
|---|---|
| Theme | System theme if available, otherwise Light |
| Theme Style | Standard |
| [Interface Scale](usage.md#interface-scale) | Normal (100%) |
| Transparent, Full Screen | Off |
| Mode | Blocks |
| Grid | On |
| Rulers, Block IDs, Hexadecimal, Game Boy Screen | Off |
| [Map Scale](usage.md#map-scale) | 100% |
| Show Events, Show Warp IDs, Show Priority | On |
| Object Sprites, Connections | On |
| Palette Swaps | On for supported maps |
| Palette Swap Bounds | Off |
| Overcast | Off |
| Blocks on Right | Off |
| Palette | Day |
| Roof Palettes | Morn + Day, Night |
| Auto-Load Events, Auto-Load Special Palettes, Auto-Load Roof Colors | On |
| Resize anchor | Center |
| Classic Tile Priority, 256 Tiles | Off |
| Attributed 512 Tiles | Off |
| VRAM Bank Order | A-C-D-B (Polished Crystal) |
| Recent maps | Empty, maximum of ten paths |
| Warning for more than 128 blocks | On for classic blocksets with collisions |
| Overworld Map Size | 1300 bytes |
| Drag and Drop | On |
| Print | Grid, IDs, Priority, Events and Warp IDs off |
| Print Blockset | 16 per row, Grid and IDs off |

Use **View → Theme Style** to select Standard, Cool or High Contrast.
**View → Dark Theme** (F9) changes between the light and dark versions of each style.
A manual theme selection stops the initial search for a system theme.
The editor uses the saved theme on the next start.
A change of theme does not change the palette.

The editor keeps the last manual palette selection across formats and restarts.
Map data and special palette files can select a different set for the current map.
The editor keeps the manual preference.
See [palette imports](usage.md#palette-imports).

### Project settings

A missing palette map makes the current classic tileset monochrome.
A classic palette map with priority data can enable **Tile Priority**.
Attributed graphics or attributes can enable **512 Tiles**.
The editor keeps the settings for each format when you change tilesets.

The three **Auto-Load** options apply to subsequent opens.
They do not disable the default palette import or manual imports.
The editor can get the roof layout from the project.
An explicit choice in **Project options** takes effect after a successful open.

### Map capacity

**Options → Overworld Map Size** accepts 1 to 4096 bytes.
The map buffer uses `(width + 6) × (height + 6)` bytes.
The editor shows a message if a map write exceeds this limit.
The limit does not change the map dimensions or the game code.

The editor can also show a message about the 128-block limit. After confirmation, the editor suppresses this message on later saves.

## What the editor keeps

- A successful open or **Save As** adds a recent map.
  **New** and **Save** do not add entries. **Clear Recent** removes only the list entries.
- Each print dialog keeps its own options after **Cancel**.
- The main window stores its normal size and position independently of maximization and full screen mode.
  Window placement depends on the desktop.
- If a desktop cannot restore transparency, the editor keeps the saved preference.

Each session starts without a map unless you supply one at startup.
The editor does not restore unsaved colors, undo history, selections, clipboard data or open dialogs.
The block shortcuts and the two **Mark Unused** options apply to the current session only.

## Settings file

| System | Usual path |
|---|---|
| Windows | `%APPDATA%\io.github.vulcandth.PolishedMapNG\data\app.ron` |
| Linux | `$XDG_DATA_HOME/io.github.vulcandth.polishedmapng/app.ron` |
| macOS | `~/Library/Application Support/io.github.vulcandth.PolishedMapNG/app.ron` |

On Linux, the editor uses `~/.local/share` if `XDG_DATA_HOME` has no absolute path.
A Flatpak has its own data folder.
The first start with the new application ID uses the initial settings.
The editor does not import preferences or recent files from builds with a different application ID.
Builds with the same ID use the same settings file in the same data folder.
Your previous settings files and game projects stay in the same locations.

### Reset the preferences

1. Close Polished Map NG.
2. Make a backup copy of `app.ron`.
3. Rename `app.ron` in the settings folder.
4. Start the editor again.

The eframe file contains the key `editor.preferences`.
Its value is a version 1 JSON record.
Missing fields get their initial values.
An unknown version, unknown field, invalid value or record above 4 MiB can prevent a restore.
In this case, the editor uses the initial settings and does not write to that record during the session.

The settings file does not provide project recovery.
See [Recovery files](usage.md#recovery-files) for interrupted saves.
