# Test Polished Map NG

## Test conditions

Use a [package](../INSTALL.md) and a test copy of each project.
The [reference file](../upstream.lock.toml) gives the project revisions for repeatable tests.
Record any other revision that you use.

For each test, record the package name, commit from `BUILD-INFO.json`, OS version, CPU and display scale.
On Linux, include the desktop and display protocol.
Use one report for each system (Windows, X11, Wayland, Intel Mac or Apple Silicon Mac).
Record the first frame if the problem occurs when a window opens.

## Installation

1. [Compare the package checksum](../INSTALL.md#download-checksum).
2. Start the installed application from the desktop.
3. Open a map from a project copy.
4. Run `polished-map --help` from the installed tools.
5. Repeat the test with the portable archive.
6. Compare the icons in the launcher, window and application switcher.
7. Test an update. See the [settings file](preferences.md#settings-file) for the first start after an application ID change.
8. Remove the installed application.
9. Examine your project files for changes.

Use [#173](https://github.com/vulcandth/polished-map-ng/issues/173) for clean installations, [#17](https://github.com/vulcandth/polished-map-ng/issues/17) for Flatpak and [#26](https://github.com/vulcandth/polished-map-ng/issues/26) for application icons.
The [rebuild guide](../REBUILD.md) explains the source archive.

## Project tests

Use the [editing guide](usage.md) for the controls.
Start with the following maps.

| Project | Map |
|---|---|
| pokered and pokeyellow | PalletTown |
| pokegold and pokecrystal | NewBarkTown |
| Polished Crystal | NewBarkTown |

1. Open one map in each project in the same session.
2. Examine dimensions, graphics, roof, time of day, event markers and the available options.
3. Change a map block. Use Undo and Redo. Examine the change indicator after each step.
4. Edit a block definition, a collision and a tile where available.
5. If the map has a roof, change a roof tile.
6. Edit an event. Change a palette color. Export the palette.
7. Save the changes. Close the map. Open it again.
8. Compare the changed files with the initial copies. Examine unrelated files and assembly comments for changes.
9. Open the outputs in Polished Map or Polished Map++ as applicable. Compare data and exported images in each direction.

In a project with the two formats, change from classic to attributed tilesets and back.
Examine the map history, events and colors at each change.
Save the map with **Save As**. Examine the dimensions and tileset after a fresh open.
See [#168](https://github.com/vulcandth/polished-map-ng/issues/168) for the project checks and [#169](https://github.com/vulcandth/polished-map-ng/issues/169) for Polished Map and Polished Map++.

## Test cases for errors

| Test | Expected result |
|---|---|
| Edit a map. Cancel a second open at the discard prompt. | The first map keeps the edit. |
| Try an invalid asset or a failed reload. | The previous document and draft stay available. |
| Change a file externally before a save. | The editor reports the conflict for a file with a known source hash. |
| Select a destination that has an incompatible format. | The editor rejects the write. |
| Cancel a destination during **Save and Exit**. | The editor stays open. Earlier saves stay on disk. |
| Send a second document command during a confirmation prompt. | The second command cannot replace the first command. |

## Desktop tests

| Area | Checks |
|---|---|
| Dialogs | Test Cancel, Escape, Enter, Tab and Shift+Tab. Examine the focus and draft after a return from a file dialog. |
| Map and sidebar | At each scale, Shift+right-click a map block that you cannot see in the sidebar. Examine the selected ID and the open dialog. |
| Edit Block | Search for a collision. Enter a custom value. Test selection in each field after Tab and Shift+Tab. |
| Lists and menus | Use a short window. Reach the last item with the mouse and keyboard. Compare a short list with a long list. |
| Previews | Open Change Tileset for the first time. Watch both edges as the image loads. Open a long list. Only the list should scroll if the sheet fits. |
| Scrollbars | On a short display, scroll to the last row of the sheet. Enlarge the window until the sheet fits. Check that the scrollbars disappear. Repeat with a map. |
| Themes and focus | Try Light and Dark. Compare text, keyboard focus, button edges and long labels on two dialogs. |
| Events | Follow a warp. Open a recent map. Examine the destination palette and event script. |
| Print | Compare Copy and Export with the same grid, ID, priority and event options. Test each Print Blockset layout. |
| Updates | Move the main window. Open Check for Updates. Move the dialog during the check. Make sure that the result stays at the new position. |
| Help | Search for a repeated word. Test the two search directions and the last match. Compare the page width before and after a resize. |

Use [#184](https://github.com/vulcandth/polished-map-ng/issues/184) for the native dialog checks.
Test the [shortcuts](menus.md) for the active platform.
Use the native file manager for drops ([#170](https://github.com/vulcandth/polished-map-ng/issues/170)) and another application for clipboard exchange ([#171](https://github.com/vulcandth/polished-map-ng/issues/171)).
Test a normal restart and a canceled exit ([#172](https://github.com/vulcandth/polished-map-ng/issues/172)).
Test placement, text, previews, pointer targets and drag release on displays with different scales ([#27](https://github.com/vulcandth/polished-map-ng/issues/27)).
Record the actual memory metric and display backend for a memory comparison.

### macOS

- Test startup and Print on each CPU family ([#28](https://github.com/vulcandth/polished-map-ng/issues/28)).
- Test the application menu, Hide, Quit, Help search and Full Screen ([#38](https://github.com/vulcandth/polished-map-ng/issues/38)).
  Test menu alignment ([#145](https://github.com/vulcandth/polished-map-ng/issues/145)) and text services with and without an active field ([#146](https://github.com/vulcandth/polished-map-ng/issues/146)).
- Compare shortcut symbols ([#92](https://github.com/vulcandth/polished-map-ng/issues/92)) and body text ([#94](https://github.com/vulcandth/polished-map-ng/issues/94)) with a native window at the same scale.
- Test Command+click in the map, block, tile and roof editors. Repeat the test with Control+click.
- Test Command+period with a list open, with an edited field and at an exit prompt ([#163](https://github.com/vulcandth/polished-map-ng/issues/163)).
- Test trackpad movement at the end of a scrollbar ([#158](https://github.com/vulcandth/polished-map-ng/issues/158)).
  Test each step of the toolbar zoom controls ([#159](https://github.com/vulcandth/polished-map-ng/issues/159)).

## Report a problem

Search [GitHub Issues](https://github.com/vulcandth/polished-map-ng/issues) first.
Add evidence to the applicable issue. For a new defect, give the test conditions, project revision and steps to repeat the problem.
Give the expected result. Then give the actual result.
Include the applicable error messages.

Remove private information from examples.
Attach only files that you can redistribute.

The [compatibility guide](compatibility.md) gives the limits of the automated tests.
