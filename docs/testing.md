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

### Map previews and colors

1. Open Goldenrod City in pokecrystal and Polished Crystal.
2. Select **View → Connections**. Compare the three blocks at each connected edge with the adjacent map.
3. Change a block. Shift-click a visible neighbor. Cancel the change of map. Examine the edit and the history.
4. In Events mode, switch **Object Sprites** off and on. Select an object at each setting.
5. In a project with palette swaps, compare the preview with **File → Print**. Check each edge of a rectangle.
6. Use **Choose Color** with the keyboard and with the pointer. Compare the RGB, HSV and hexadecimal values.
7. Cancel a color change. Repeat the change and accept it. Examine the palette and the original script.

For object sprites, open `maps/PalletTown.blk` in pokered and pokeyellow.
Check Oak, the girl and the fisher with **View → Object Sprites** on and off.
In Polished Crystal, check the item balls in Route 29, Goldenrod Underground and Ice Path 1F.

For palette swap bounds, use a copy of the Polished Crystal project.

1. Open Goldenrod City.
2. Select **View → Palette Swap Bounds**.
3. In Events mode, drag a border of the first rectangle.
4. Right-click a rectangle.
5. Change a limit in another row.
6. Select **Cancel**.
7. Check that only the first rectangle changed.
8. Undo and redo the drag.
9. Move an object.
10. Select **Data → Save Event Script**.
11. Check the two changes in the script.
12. Open the map again and check the limits.

For a warp to a file with a different name, use [Polished Crystal](https://github.com/Rangi42/polishedcrystal/tree/cc0884a9ead5f7fc5a8ebb0f822b78097698342a).

1. Open `maps/Route12North.ablk`.
2. Select **Mode → Events**.
3. Shift+click the warp at (10, 15).
4. Check for a 5 × 5 map with the events from `Route12Gate.asm`.
5. Check that the editor uses `KantoNorthSouthGate1F.ablk` for the block data.

See [project configuration](project-configuration.md) for custom file names, palette tables and tile attributes.
Use a copy of each project for changes to files.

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
| Interface scale | At each setting, compare the map pixels with the toolbar and sidebar. Try a short display and a second monitor. |
| Theme Style | Compare each style in Light and Dark. Check pointer and keyboard feedback in the toolbar, menus and two dialogs. |
| Dialogs | Test Cancel, Escape, Enter, Tab and Shift+Tab. Examine the focus and draft after a return from a file dialog. |
| Map and sidebar | At each scale, Shift+right-click a map block that you cannot see in the sidebar. Examine the selected ID and the open dialog. |
| Edit Block | Search for a collision. Enter a custom value. Test selection in each field after Tab and Shift+Tab. |
| Short lists | Open a two-item Roof list in New Map at 125%, 150% and 175% display scale. Check for an unnecessary scrollbar. Repeat with a short list of collision suggestions. |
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

## Measure memory and response time on Windows

Use one computer for both builds.
Use the same maps, graphics driver, window dimensions, display scale and graphics backend.
Close other development tools.
Check that each map opens without extra input.

1. Use PowerShell in the repository root.
2. Build the release executable and the test executable.
3. Replace the two sample paths with paths to local projects.
4. Run the test once before you collect the results.
5. Run the test three times for each revision. Alternate the revisions.
6. Give each output file a different name. Compare the median values.

```powershell
New-Item -ItemType Directory -Force .scratch | Out-Null
cargo build --release --locked -p polished-map-gui
cargo build --release --locked -p polished-map-gui --features native-tests --example native_performance
./tools/measure_windows.ps1 -Probe target/release/examples/native_performance.exe `
    -Editor target/release/polished-map-ng.exe `
    -Maps 'C:\projects\pokecrystal\maps\GoldenrodCity.blk','C:\projects\polishedcrystal\maps\GoldenrodCity.ablk' `
    | Set-Content -Encoding utf8 .scratch/run1.json
```

The [test program](../crates/gui/examples/native_performance.rs) uses a temporary settings file.
It opens each map four times. It returns to the first map after the last cycle.
It changes the map scale after each open. It restores the scale before a two-second idle interval.
The test program does not save a map.

The [Windows script](../tools/measure_windows.ps1) measures the file size of the regular editor.
It samples the test process approximately every 125 ms.
Compare the same part of each idle interval.
For example, use the samples from 900 ms to 150 ms before each **idle** event.
Use the **device** record to compare graphics adapters and drivers.

| JSON field | Measurement |
|---|---|
| `executable_bytes` | Size of the editor executable on disk |
| `private_bytes` | Private committed memory of the process |
| `working_set_bytes` | Resident process memory, including shared pages |
| `dedicated_bytes`, `shared_bytes` | Windows GPU Process Memory counters for this process |
| `allocated_bytes`, `reserved_bytes` | Allocated and reserved memory from the wgpu device report, if available |
| `texture_bytes` | Size of the active egui texture data |
| `cpu_ms` | Total process CPU time in milliseconds |
| `duration_ms` | Time to the first UI frame, map open or next UI frame after zoom, in milliseconds |

The UI frame times exclude final display on the monitor.
The memory counters can include the same data. Do not add them together.
If `gpu_counter_error` contains a message, check the Windows counters before you compare GPU memory.

## Report a problem

Search [GitHub Issues](https://github.com/vulcandth/polished-map-ng/issues) first.
Add evidence to the applicable issue. For a new defect, give the test conditions, project revision and steps to repeat the problem.
Give the expected result. Then give the actual result.
Include the applicable error messages.

Remove private information from examples.
Attach only files that you can redistribute.

The [compatibility guide](compatibility.md) gives the limits of the automated tests.
