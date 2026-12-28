# Testing development builds

Polished Map NG selects editing controls from the opened map and its tileset.
One application supports both storage models. Start with the
[development packages](releases.md#development-packages). The older
[master](testing.md) and [plusplus](testing-plusplus.md) builds are available
for historical comparisons. Native acceptance remains open.

## Installation

Use the [installation guide](../INSTALL.md#install-or-run-a-portable-build).
Record the download name and OS version. Try opening a project from the
installed application and from a portable copy. On Windows, check the Start
menu and optional desktop shortcut. On macOS, launch from Applications after
ejecting the disk image. On Linux, test the installed launcher under X11 and
Wayland. Check that reinstalling and removing the editor preserve your projects.

## Controls and map changes

Use disposable project copies. Record the display scale, input device and
whether the issue appears in the first frame or after interacting.

- At 100%, 200%, 300% and 400% map scale, Shift-right-click a map
  block whose entry is outside the visible part of the sidebar. Verify
  Edit Block opens for that ID and the sidebar reveals it. Search a named
  collision with a partial value, dismiss the list and try a custom expression.
  Tab between collision fields in both directions. Typing should replace the
  whole value, including when no suggestions are available. Each number field
  takes one Tab stop. Verify a canceled edit leaves the file unchanged.
- Open a long dropdown near each window edge. Confirm that its shadow falls
  away from the field. Scroll past both ends with a trackpad and watch the
  thumb during the bounce. Its outline should stay on the fill throughout.
- Try both themes and a small window. Reach the bottom of each long menu,
  then Tab through Edit Block and Edit Tileset. Check keyboard focus, field
  alignment and the spacing inside the exit buttons. Open Check for Updates
  from a moved editor. Compare the two frame centers including title bars.
  Move the child while checking and shrink it to its minimum. Verify the
  result keeps that position, Close remains reachable beside Retry or
  Download, and Help still opens at its own offset.
- Open a map with an explicit time, switch maps by warp and Recent, and check
  the palette on arrival. In projects with evening landmark colors, switch
  between Custom and Indoor and compare the map and block previews.
- Paint a block, start opening another map and cancel the discard question.
  Verify that the edit is still unsaved, the original map is active and
  no files have changed.

## Mac checks

- Compare [system menus](https://github.com/vulcandth/polished-map-ng/issues/38),
  [Quit](https://github.com/vulcandth/polished-map-ng/issues/90),
  [Hide and Change](https://github.com/vulcandth/polished-map-ng/issues/91)
  and [Resize Map](https://github.com/vulcandth/polished-map-ng/issues/89).
  Check for [unexpected tabs](https://github.com/vulcandth/polished-map-ng/issues/144),
  [uneven menu titles](https://github.com/vulcandth/polished-map-ng/issues/145)
  and [text services](https://github.com/vulcandth/polished-map-ng/issues/146)
  with and without a focused field.
- Check that View offers Full Screen once. Enter with ⌃⌘F and return through
  the menu. With a roof available, ⌘F still edits it and ⇧⌘F selects a roof.
  From 100%, use ⌘+, ⌘= and Zoom In to reach 400%. Return with Zoom Out,
  ⇧⌘− and ⌘−. Check that the unavailable magnifier is disabled at each end.
  Undo a stroke, redo with ⇧⌘Z and confirm that each command moves one history entry.
- With events visible, check ⌘3 for Show Warp IDs and ⌘4 for Hexadecimal.
  Confirm ⇧⌘3 and ⇧⌘4 stay available to macOS and leave block bindings intact.
- Change a value in Resize Map. Try ⌘Q and verify that the draft stays open.
  Cancel with ⌘. and check for unchanged dimensions. In Map Options, use ⌘.
  to dismiss an open dropdown first, then press it again to cancel the form.
  In an unsaved exit prompt, check that ⌘. keeps the editor and its edits open.
- Check [tooltips](https://github.com/vulcandth/polished-map-ng/issues/92),
  [body text](https://github.com/vulcandth/polished-map-ng/issues/94)
  and [app-switcher margins](https://github.com/vulcandth/polished-map-ng/issues/93).
  Compare at the same scale as a native window.
- Use Command-click for [multi-tile placement](https://github.com/vulcandth/polished-map-ng/issues/149),
  [hue replacement in a tile and roof](https://github.com/vulcandth/polished-map-ng/issues/150)
  and [replacing matching map blocks](https://github.com/vulcandth/polished-map-ng/issues/151).
  Try Control-click as a secondary click. Release Control before the mouse
  and confirm that the next plain click paints normally.

## Platform and project checks

- On the older Intel Mac, launch normally without the previous manual environment
  workaround. With Events enabled in Print, verify Copy and Export and the labels
  in both outputs. Report the macOS version and selected font names on failure.
- Alternate classic and attributed maps. Verify both Options groups stay visible,
  only applicable controls work, and Project options identifies the format.
  Check inferred Roof palettes and an explicit override; Cancel must preserve the
  active map and its settings.
- Check long tileset names, large dropdown lists, full-sheet previews, numeric
  text alignment, F9 and the filename/project-root title at your normal DPI.
- For memory comparisons, record the GPU/backend, project/map, window dimensions,
  memory metric, idle value and value after repeated map changes. Compare matching
  conditions; the allocator change has no promised reduction in resident RAM.

| Platform | Package suffix | Start the editor |
|---|---|---|
| Windows x86-64 | `windows-x64.zip` | `polished-map-ng.exe` |
| Linux x86-64 | `linux-x64.tar.gz` | `./polished-map-ng` |
| macOS Apple Silicon | `macos-arm64.zip` | `Polished Map NG.app` |
| macOS Intel | `macos-x64.zip` | `Polished Map NG.app` |

Check that `BUILD-INFO.json` says `"profile": "ng"` and that its commit
matches the complete source archive. Platform dependencies, checksum verification
and unsigned/ad-hoc signing limitations are described in the
[platform setup guide](testing.md#platform-setup). Packages contain no game projects. The included
CLI remains experimental; use its documented commands in [CLI usage](cli.md).
Rebuilding and relinking are covered in [REBUILD.md](rebuild.md).

Use disposable copies of pokered, pokeyellow, pokegold, pokecrystal and Polished
Crystal. For reproducible results use the commits in
[upstream.lock.toml](../upstream.lock.toml); record any different revision.

1. Open a representative map in each project, alternating between Gen 1, classic
   Gen 2 and Polished Crystal in one session. Check graphics, events, palette
   selection, roof overlays where present, and controls appropriate to its assets.
   Cancel an Open and try a malformed asset; the previous document should survive.
2. Edit map blocks, block contents, supported collisions, tile pixels, roofs,
   palettes and event coordinates. Save, close and reopen. Inspect Git differences
   and compare supported outputs with the corresponding original application.
   Confirm unrelated files and source text remain unchanged.
3. Open a project with mixed classic and attributed tilesets. Change Tileset in
   both directions. Map edits, undo history and events should survive; each storage
   model retains its palette session. A storage change requires an explicit Save
   As destination. The suggested name includes current dimensions and tileset
   hints where representable; save and reopen it to check automatic detection.
   It does not convert existing map headers or asset files.
4. Exercise dirty-document Cancel/Discard decisions and external-write conflicts.
   Missing dimensions or ambiguous tileset evidence should require corrected
   context. Do not accept guessed dimensions for short maps without checking the
   project; the [compatibility evidence](compatibility.md#five-project-compatibility-matrix)
   describes known pinned-project cases.
5. Check native file dialogs, clipboard exchange, desktop drag/drop, focus and
   keyboard shortcuts, settings restart, and moving between monitors at different
   scales. Record Windows, Linux X11/Wayland and both macOS architectures separately.

Report the build commit, OS/backend, display scale, project revision, exact steps,
expected and observed behavior in a
[bug report](https://github.com/vulcandth/polished-map-ng/issues). Attach only
redistributable samples. Aesthetics and original-font matching remain deferred.
Passing automated tests or launching successfully does not close
[native acceptance](roadmap.md#3-unified-editor--in-progress).
