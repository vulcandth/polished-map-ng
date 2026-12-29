# Compatibility evidence

This is the current coverage/evidence map, not a chronological work log. The
[roadmap](roadmap.md) owns completion and remaining gates. All source comparisons
use [upstream.lock.toml](../upstream.lock.toml); game fixtures stay ignored and
outside distributions. Exact native observations apply to the revisions and
environments stated below, not automatically to every later binary.

Earlier detailed measurements and run narratives remain in
[the pre-cleanup record](https://github.com/vulcandth/polished-map-ng/blob/f79a7dffbbc7a5156bc190e0e4c47590fcbd83cb/docs/compatibility.md).
Current behavior is documented in [usage](usage.md), [menus](menus.md) and
[preferences](preferences.md); intentional differences are in [deviations](deviations.md).

## Display color accuracy

The [offscreen WGPU comparison](../crates/gui/src/editor/preferences/native_startup/color_tests.rs)
uses the editor's two panel fills, Day swatches, nearest-neighbor map textures
and an opaque black-to-white ramp. Ordinary snapshots use a renderer preset
that already disables dithering. This test checks the native option directly
and compares both settings in an RGBA8Unorm target.

On Windows with a GeForce RTX 3060 and Vulkan, the following numbers of
interior pixels differed from the RGB8 inputs with dithering enabled (#141).

| Scale | Panels | Swatches | Map |
| --- | ---: | ---: | ---: |
| 100% | 163 | 14 | 54 |
| 150% | 364 | 27 | 128 |
| 200% | 649 | 43 | 221 |

Disabling dithering gave zero differences at all three scales. Each sampled
ramp row was monotonic with 256 distinct levels. The Microsoft Basic Render
Driver on DX12 showed no opaque color changes with either setting. Regenerating
the CPU map PNG gave identical bytes. These offscreen checks exclude desktop
composition, monitor profiles and mixed-display movement.

## Editing gestures

[Map tests](../crates/gui/src/editor/project_tests/gestures.rs) open both
storage formats. Shift-right-clicking an offscreen block reveals it and
opens the shared editor. Tests cover both sidebar positions, cancel, accept,
undo, Events mode and entering the map from outside. Replacement, fill and
swap remain one action if the modifier is released before moving the mouse.
A later pick in the same frame reads the edited map.

[Block](../crates/gui/src/editor/block_editor.rs),
[pixel](../crates/gui/src/editor/tileset_editor_tests.rs) and
[transfer tests](../crates/gui/src/editor/drag_tests.rs) exercise Command
with physical Control up. Tests send whole and split gestures through egui.
The brush title and placements use the same modifiers. Block and pixel
placement use the press, while asset copies use the drop. The physical
Ctrl+digit bindings still work separately.

On a Mac, verify Command-click placement, map and pixel replacement, and
Command-drag copying of blocks, tiles and colors. Try both a secondary button
and Control-click for picks. Release Control first and check the next plain
stroke. Confirm the actual native title, menus and Help on that host.

## Destination palettes

[Selection](../crates/project/src/map_palette_plan.rs) applies a destination's
explicit time before checking the environment. A previous test expected Indoor
for a building marked Day. Checking only the return journey hid the wrong
arrival. [The editor tests](../crates/gui/src/editor/project_tests.rs) now
inspect arrival via Open, warp and Recent. They exercise the menu, toolbar,
map and block previews while disabling and re-enabling special palettes.
[Import tests](../crates/project/tests/palettes.rs) distinguish four and
five groups with and without an evening marker. Full tables alone missed
the four-group overwrite.

The fixture job runs `review_real_palette_warp_destinations` on a temporary
copy of pinned Polished Crystal. It checks DragonsDenB1F, DragonShrine,
CeladonCity and CeladonUniversity1F round trips. It also compares the base
Indoor and landmark evening colors for a Safari Zone rest house. At this
revision five maps share one block file. The test copies those bytes under
the destination's name to isolate the color check. Automatic resolution of
such [shared paths](https://github.com/vulcandth/polished-map-ng/issues/153)
remains separate.

## Shared editor review

- [Exit action tests](../crates/gui/src/editor/message_dialog/tests.rs)
  compare painted glyph bounds with the inside of each button in both orders,
  including the palette warning, at 1×, 1.5× and 2×. The minimum is eight
  points on each side. [Action tests](../crates/gui/src/editor/widgets/actions.rs)
  cover moving focus between fixed and measured buttons. [Updates](../crates/gui/src/editor/updates.rs)
  checks label order, links, long tags, missing downloads, retry and the footer.
  The earlier placement check centered the requested client size within the
  owner's outer frame. A 32-point title bar on macOS 26.7.4 put the window
  center 16 points too low. [Companion tests](../crates/gui/src/editor/dialog_host/tests.rs)
  compare outer centers with and without matching window borders at 1×, 1.5×
  and 2×. On Intel at 1× the corrected 356×184 frame and 896×632 owner shared
  a center. Moving the left edge while checking preserved the 330×152 client
  and its origin when the result arrived. Help retained its 48-point offset.
- [Grid tests](../crates/gui/src/editor/widgets/grid.rs) exercise row ends,
  unavailable banks and bottom-up roofs. [Editor tests](../crates/gui/src/editor/block_editor.rs)
  send Tab, reverse Tab, arrows, Enter and Escape in both storage layouts.
  Counting up to twelve stops missed a jump from the lower attributes back
  to the upper grid. Check the next grid directly on a short sheet and
  verify button order in horizontal and stacked footers.
  Each attributed sheet reserves 256 points for sixteen columns, 16 for
  the scrollbar and one per frame edge, for a total of 274 points.
- [Popup tests](../crates/gui/src/editor/menu_popup/tests.rs) apply the menu
  style before inspecting the marks. [Command tests](../crates/gui/src/editor/commands.rs)
  check both host mappings. The [source check](../tools/ui_conventions.py)
  catches common ways of bypassing shared owners. It cannot judge appearance
  or catch new spellings of the same mistake. Use the [review guide](review.md).

## Editor alignment and native menus

[Field tests](../crates/gui/src/editor/widgets.rs) compare the actual text
line with its input frame in Event Options, Edit Block and number fields.
The event tests also change the text length and check Enter in both modes.
Wrapped fields keep their opening height and accept newlines. The previous
bounds checks could pass with text sitting too high in a correctly sized box.
[Map Options](../crates/gui/src/editor/map_options/tests.rs) and
[Edit Tileset](../crates/gui/src/editor/tileset_editor_tests.rs) check that
Escape dismisses a dropdown before its parent. Enter on Cancel or Print's
Copy must run only that action. At 1×, 1.5× and 2×, check the
[Help search bar](../crates/gui/src/editor/help/find.rs) at 300 points wide
and [update labels and footer](../crates/gui/src/editor/updates.rs) at 330.
Closing Find returns to Help.

The [child viewport checks](../crates/gui/src/editor/dialog_host/tests.rs)
send Quit while Resize has an uncommitted draft. Checking the disabled menu
alone missed egui’s default end-of-frame Close command. Confirm no child or
root Close is sent. On macOS test ⌘. in a form, an open dropdown and the
[three-way exit prompt](../crates/gui/src/editor/message_dialog/tests.rs).
Only the topmost layer may dismiss. Follow cancellation with ordinary Quit
and recheck the map and palette guards in the packaged app.

[Shortcut tests](../crates/gui/src/editor/menu_popup/tests.rs) compare the
ink centers of modifier symbols and their adjacent key within half a device
pixel in menus and hints, in both themes and at both editor text sizes.
[Command tests](../crates/gui/src/editor/menus.rs) check native menu items
recursively for marks, shortcuts and the absence of decorative images.
[Icon tests](../crates/gui/src/editor/artwork.rs) distinguish a bundle with
its resource from a standalone executable. Verifying the ICNS alone missed
the runtime replacement by the single-size window icon.

On Intel macOS 26.7.4 at 1×, AppKit selected optical size 17 for its
13-point regular system font. The same face loaded from disk defaults to 28.
The Mac UI role now requests the body size within the face's optical range
when discovery supplies no explicit optical size. The first About line measured
374.8 points before and 424.3 after, compared with 419.2 in AppKit. Weight,
tracking, Print roles and static fallback fonts are unchanged. AppKit draws
the system menu. Compare on macOS 11 and real Retina hardware during U3.

Both pinned `Block_Window::initialize` layouts reserve space for a hovered
tile. The earlier title test checked only that the selected ID stayed visible.
With the Mac system face at 13 points, the ink for block $DD and tile $0:AA
overlapped by 5.3 points. The [heading tests](../crates/gui/src/editor/block_editor.rs)
measure all three IDs before, during and after hover in both layouts at 12 and
13 points and 1×, 1.5× and 2×. Edit Block, Edit Tileset and Edit Roof share
[name clipping and full-name hints](../crates/gui/src/editor/widgets.rs).

AppKit added Enter Full Screen beside the editor's Full Screen item when
both used different selectors. The shared menu model alone could not detect
that second item. The [native probe](../crates/platform/examples/native_menu.rs)
checks the visible AppKit action, ⌃⌘F modifier mask and single queued command
through enabled and disabled states. On Intel macOS 26.7.4 a local
software-rendered bundle entered 1920×1080 from an 896×600 client and
returned to the same position through the single View command. The native
selector still uses the editor's validation. [Apple's shortcuts](https://support.apple.com/en-us/102650)
also distinguish ⇧⌘Z from Undo. The [digit checks](../crates/gui/src/editor/block_hotkeys/tests.rs)
exercise ⌘3 and ⌘4 with assigned blocks and reserve ⇧⌘3 and ⇧⌘4 for screenshots.
In the same Mac environment the native menu and editor toggled Show Warp IDs
and Hexadecimal once each. With the editor full screen, system-wide ⇧⌘3
created a 1920×1080 PNG and ⇧⌘4 opened the selection overlay. Escape
dismissed it. Both digit bindings, the selected block and Undo were unchanged.
The in-window symbol font lacks U+2303, so it paints a caret for Control.
AppKit and accessibility retain ⌃.

The old 1000-point toolbar fixture hid a first-launch overflow. The Roof
button ended at 824.8 points in an 800-point client with the original Mac
font settings. Check the final button against the startup viewport with
bundled and installed fonts. Deliberately narrow windows still clip the row.

On Intel macOS 26.7.4, Icon Services put the inset square on a second light
tile. Rounding the grass corners keeps the 824-pixel tile on a 1024-pixel
canvas without the inner border. The 16- and 32-point slots use their 2×
representations. Small 1× PNG entries passed Pillow's round trip but showed
color bands in Apple's decoder. To repeat the check, unpack the bundled
`app.icns` with `iconutil -c iconset` and compare each frame to the generator.
All eight frames matched. Inspect the bundle through `NSWorkspace.icon(forFile:)`
at 16, 32, 64, 128, 256 and 512 pixels, then check the running Dock tile and
the selected application in ⌘Tab on each target system.

Native checks remain open under U3. On macOS 11 and current macOS, launch
the packaged app, then verify the [app switcher margin](https://github.com/vulcandth/polished-map-ng/issues/93)
before and after opening Help. Inspect View and the title bar for
[unwanted tab controls](https://github.com/vulcandth/polished-map-ng/issues/144).
Compare Edit titles with View checkmarks, the selected palette and Help
search [without menu artwork](https://github.com/vulcandth/polished-map-ng/issues/145).
Compare [modifier positioning](https://github.com/vulcandth/polished-map-ng/issues/92)
in Rulers, Print and tile hints. Check the resolved system or fallback face
against [About and body text](https://github.com/vulcandth/polished-map-ng/issues/94)
before adjusting weight or tracking. Try [Edit text services](https://github.com/vulcandth/polished-map-ng/issues/146)
in Find and again after closing it. The map must receive no text.
On Intel macOS 26.7.4 the key window's WinitView remained first responder
with Find open and closed. AppKit still showed both services, but text
input was enabled only while editing. After closing Find, typing did not
change its query. The [Find test](../crates/gui/src/editor/help/find.rs)
checks keyboard focus, the IME insertion point and late text and composition
events after both Done and Escape. Dictation itself was not activated.

[Keyboard tests](../crates/gui/src/editor/roof_workflow_tests.rs) exercise
Edit and Change Tileset and Roof with the same T and F pairs on all three
host mappings. The Shift variants open Change. Extra Alt/Option must not
open a dialog. Windows and Linux also accept the earlier H shortcuts.
[Help tests](../crates/gui/src/editor/help/tests.rs) check the bundled text
per platform. Physical Hide and actual Mac menu dispatch remain with U3.

## December editor feedback

### Scrollbar arrows

The [shared scrollbar](../crates/gui/src/editor/widgets/scrollbar.rs) reserves
16 points on each scrolling axis. Overflowing tracks have line buttons when
space remains for the thumb. Menu styling stays inside the content area so it
cannot remove the arrow outlines. The [scrollbar tests](../crates/gui/src/editor/widgets/scrollbar/tests.rs)
exercise both axes, partial last rows, keyboard activation, wheel scrolling and
thumb dragging at 1×, 1.5× and 2×. The [tileset editor test](../crates/gui/src/editor/tileset_editor/attributed_tests.rs)
clicks both arrows on a 512-tile sheet and checks the offset, selection and pixels.

The clamped scroll offset is unchanged throughout a trackpad overscroll,
even as egui shortens the thumb. Compare both axes of the painted fill with
the border at both limits and through spring-back, including the minimum
handle size. Native verification still needs a Mac trackpad. Pan beyond
the lower right, pause, release, then repeat at the upper left.

The earlier drag checks gave each pointer event a separate frame and kept
Shift down through the click. That missed two failures on a zoomed map.
A quick Shift-click paged once and a fast drag could stay put or page.
Release Shift before the next frame and check that a click halfway along
the track centers the thumb. Grab the thumb off center and send the first
motion with the press, with the release or with both. The grab point should
follow the pointer on either axis. Check the held position over a page or
an arrow, cancellation, and disabling and re-enabling the scrollbar.

In a software-rendered Mac development build at 1×, quick drags on a 400%
map moved the thumbs by the same 250 horizontal and 200 vertical points as
the pointer. The block sidebar, Help and Change Tileset also reached both
ends without changing the selection or adding an undo step.

The original row tests checked the inside edges of a dropdown but missed the
separate scrollbar created by the toolkit. The [dropdown tests](../crates/gui/src/editor/widgets/dropdown.rs)
exercise both themes at 1×, 1.5× and 2×, including the first pixel of an arrow
next to a selectable row. Rows and tracks share a pixel-aligned origin.
Check both upward and downward placement. The blurred shadow must leave
the active input readable, including at the right edge of a dialog.
Verify that paging, keyboard activation of an arrow and dragging to the end
leave the popup open and the value unchanged. Escape dismisses it. Short lists
have no scrollbar. The [Change dialogs](../crates/gui/src/editor/choice_preview.rs)
exercise arrows, wheel scrolling and last-row selection with 200 choices.
Native display acceptance remains with human testers.

### December input review

The [scrollbar input tests](../crates/gui/src/editor/widgets/scrollbar/tests.rs) exercise
press, hold, release, page steps, Shift-click jumps and horizontal wheel events.
They inject wheel input at 1× and 2×, so physical tilt-wheel hardware remains a
native check. The [event canvas test](../crates/gui/src/editor/event_workflow_tests.rs)
checks that moving within the marker’s cell preserves a clean script and that
crossing into the next cell marks the move. The [map-switch test](../crates/gui/src/editor/project_tests.rs)
reads both the checked and enabled states of the Priority controls after opening
monochrome, classic color and attributed maps.

### December follow-up

The NG dialog regression accepts unchanged palettes, blocks, tiles and events and
checks map edits, undo and redo against the saved state in both formats.
The [NG editing tests](../crates/gui/src/editor/project_tests.rs) switch from a tileset
without a palette map to a color tileset and check priority controls and shortcuts.
Edit Block identifies the active tileset, and Change Tileset uses the available
preview height for its list. Menu labels share a text column and toolbar shortcuts
use the host platform’s modifier names. Native display acceptance remains open.
The [installed-font check](../crates/gui/src/editor/fonts.rs) measures the ink
in the Windows Consolas `ds:` label and six-digit hex value at 1× and 2×.
Both centers fall within half a logical point of their line center at 13 points.

The [menu interaction test](../crates/gui/src/editor/menu_popup/tests.rs)
checks the painted Palettes row while the pointer is over Day. Map and palette
diagnostics include the selected dimensions and known declaration or the specific
automatic palette option. [Map open](../crates/gui/src/editor/map_open_tests.rs)
and [palette session](../crates/gui/src/editor/palette_session_tests.rs) tests
exercise staged opens. [Exit tests](../crates/gui/src/editor/file_workflows.rs)
cover the active and cached color drafts. The palette channel inputs follow the
existing hexadecimal display setting. See the [discovery](../crates/project/tests/discovery.rs),
[warp](../crates/project/tests/events.rs) and [roof](../crates/project/tests/roof.rs)
tests for project-level corrections.

The palette-exit warning uses the shared message dialog. The mixed-edit test
checks its wording, button order, Cancel and explicit discard. Both ruler axes
and their corner use the scrollbar track color; the [ruler tests](../crates/gui/src/editor/rulers.rs)
cover hover, scrolling, zoom and the empty canvas.

### December 4 release

The [palette import regression](../crates/project/tests/palettes.rs) uses a
five-set background table with a labeled evening section and a separate
three-pair roof table. It checks Day, Night and Custom against distinct
source values, renders a roof tile with the explicit layout, and checks the
legacy unlabeled-slot behavior. The [GUI roof workflow](../crates/gui/src/editor/roof_colors.rs)
also exercises changing the layout with a map already open.

The [block drag test](../crates/gui/src/editor/block_workflow_tests.rs) checks
the painted border at the pointer destination during a held drag.
[Event hover tests](../crates/gui/src/editor/event_workflow_tests.rs) exercise
off-map markers with the guide enabled. Menu, checkbox and ruler comparison
images are in the [snapshot suite](../crates/gui/tests/snapshots).

## Current coverage matrix

| Area | Implemented/verified | Open acceptance |
|---|---|---|
| Master | Feature inventory, source differentials, guarded editing/persistence, headless GUI and focused native checks | Complete original-application and desktop workflows (M3–M7) |
| Plusplus | Separate attribute model, expanded graphics/events, shared GUI and focused original-app exchange | Complete PP3/PP4 desktop and application acceptance |
| Unified | Context detection, combined source support, five-project and cross-storage edit/save/reopen | U3 human acceptance across Windows, X11/Wayland and both Macs |
| Automation | Pure backend and experimental master CLI | Stable contracts, complete both-format workflows, batch recovery (A1–A4) |
| Distribution | Four targets built offline from matching source; archive/license checks | Clean-machine/minimum-OS and final release gates (P1/P2/P4) |

Remaining original-font and general M4 aesthetic matching are deferred by user
direction. Functional focus, usable placement, input, clipboard and safe writes
remain requirements. Human testers own remaining desktop acceptance.

## Palette and packaging review

Polished Map NG's automatic fallback preserves the session palette in both themes
and storage models. Destination metadata takes priority over inherited Custom,
while an explicit choice or a fresh single-set import wins. This is tested in
`plusplus_palettes` and `tile_sources`. The GUI preference regression covers
F9, normal restart and a cached storage switch. Existing settings IDs survive the
main launcher rename. Packaging tests check short archive roots, source/profile
identity and a Windows path budget including Explorer's extra extraction folder;
license contents and inventory paths are retained.
[Required CI and publication checks](releases.md#unified-development-packaging)
passed for `7b3fd7a`; human native acceptance remains open.

## November 14 review corrections

The bounded fixes for review issues #20–26 preserve editing and file formats.
Their automated contracts are:

| Review item | Implementation and regression evidence |
|---|---|
| Checkbox corners (#20, #56) | #20 removed stray corner pixels. The follow-up joins the regular edges at each corner. [Silhouette and scaled rendering checks](../crates/gui/src/editor/menu_popup/marks/tests.rs). |
| Dropdown hit areas (#21) | [Shared full-width rows](../crates/gui/src/editor/widgets/dropdown.rs) retain text padding, selection and disabled behavior; both edges and keyboard activation are checked with a scrollable 40-item list at 1×/1.5×/2×. Existing long-list dialog checks retain bounded height. |
| Menubar padding (#22, #76) | Six points per label side, reduced uniformly only to fit narrow windows; [geometry, navigation and minimum-width checks](../crates/gui/src/editor/menu_popup/tests.rs). |
| Help content/spacing (#23–24) | The [restored upstream manual with targeted NG edits](../crates/gui/assets/help/ng-help.html), converted by [help_assets.py](../tools/help_assets.py); [GUI tests](../crates/gui/src/editor/help/tests.rs) cover attribution, current controls, list/rule separation, wrapping, links, scrolling and dismissal. [Preservation checks](../tools/test_help_assets.py) retain original prose, section order and merged controls. Pinned original sources remain verified evidence. |
| Product name (#25) | Main title, Help, About and macOS bundle display name use Polished Map NG. Executable, app/bundle IDs and preference keys stay unchanged; [preference restart tests](../crates/gui/src/editor/preferences/restart_tests.rs) and [package tests](../tools/test_development_package.py) cover that boundary. |
| Cherry-tree application icon (#26) | Maintainer-supplied 32/48-pixel single-tree PNGs replace the application artwork in Windows ICO, macOS ICNS, Linux PNG, window fallback and About. [Provenance](../crates/gui/assets/application/NOTICE.md), source/derived hashes and embedded Windows frames are checked without claiming native shell acceptance. |

Local Windows verification passed format, Clippy (`-D warnings`), workspace
tests and rustdoc, Python package/help/asset checks, and the unchanged pinned
radio/color/panel drawing oracle. The published `d099e6e` executable retained
the original ICO; the subsequent maintainer correction replaces it with the
supplied single-tree artwork. All seven ICO frames match the embedded Windows
launcher resources; decoded ICO/ICNS frames match the selected source scaling.
Inspected headless snapshots cover the changed menus, restored Help and About;
shared snapshots use explicit platform metrics rather than host defaults.
Container/pixel verification does not complete #26's human shell-icon criterion.
Human DPI and macOS retesting remain in #27–28 and U3/P1; post-release proposals
and general aesthetic matching remain deferred. These fixes do not complete
native acceptance. Fresh packages from `7b3fd7a` passed full CI and the
[publication audit](releases.md#unified-development-packaging).

## Comparing shared snapshots

The [visual comparisons](../crates/gui/src/editor/snapshot.rs) use the
default on unlisted images and outside Linux. Two checks on the same
frame bound both the number and the magnitude of edge differences.
The [reviewed Linux output](https://github.com/vulcandth/polished-map-ng/actions/runs/50381687390)
differed by at most two RGB levels. One pixel crossed the default threshold
in each of two images, at the Map Scale shadow (357, 221) and a collision
field glyph (480, 461). In the [classic collision dropdown](https://github.com/vulcandth/polished-map-ng/actions/runs/52320465642/job/161813620305),
the shadow over the Block label produced one pixel above the default at
(458, 181), gray 179 on Linux and 181 on Windows. The classic image uses
the same one-pixel and 3.0 diff limits as Map Scale. The attributed image
retains its stricter 1.0 limit. Earlier checks found the same rounding at
[menu edges](https://github.com/vulcandth/polished-map-ng/actions/runs/40801569788),
[toolbar lettering](https://github.com/vulcandth/polished-map-ng/actions/runs/40833843444),
[recent file shadows](https://github.com/vulcandth/polished-map-ng/actions/runs/40808925173)
and [an event label](https://github.com/vulcandth/polished-map-ng/actions/runs/40780636085).
Inspect new differences before changing a limit. Host-specific fonts and
button order are fixture inputs, not rasterization differences.

## Reproducing automated evidence

[CI](../.github/workflows/ci.yml) is authoritative for commands, prerequisites,
fixture variables and opt-in tests. Normal workspace tests deliberately skip
external/reference/native cases; their dedicated jobs must run to claim that coverage.

| Job | Evidence and limits |
|---|---|
| Windows/Linux/macOS | fmt, warnings-denied Clippy, workspace tests, rustdoc, native feature graph, CLI read/edit/write, settings/modal/font probes. Not full interactive acceptance. |
| MSRV | Workspace and native-test compilation with the manifest minimum. |
| Reference | Compiled unchanged pinned upstream function bodies compared with Rust, using synthetic inputs. Includes codecs, discovery, brushes, palettes, events, labels, priority and Print. Harness adaptations are recorded in NOTICE and tool sources. |
| Visuals | Offscreen egui interaction/geometry and inspected pixel baselines, plus FLTK menu/slider oracles. Not native fonts/compositor equivalence. |
| Real project | Pinned five-project discovery/events and representative render/edit/save/reopen, preserving original fixtures. Not every project's full application acceptance. |
| Dependencies | deny/about, supplemental notices, native patch/assets checks and Python tool regressions. |

Use [INSTALL](../INSTALL.md#development-checks) for routine checks and
[tools](../tools/README.md) for independent probes. Keep comparisons deterministic;
never accept changed image baselines without inspecting them.

## Initial-release review

The review on `main` preserves the five crate responsibilities and the existing
GUI behavior. [Architecture](architecture.md#crate-and-module-layout-review)
records the boundary decision and extracted editor modules. No snapshot baseline
or aesthetic change accompanies that extraction. The completed
[R1–R4 review](roadmap.md#initial-release-review) was verified at
`1bf228cbb222337a42e347816b4be82944d47447`: Windows formatting, warnings-denied
Clippy, 558 workspace tests (54 environment-dependent tests ignored) and rustdoc
passed, as did all 16 Python tooling tests. All eight
[CI jobs](https://github.com/vulcandth/polished-map-ng/actions/runs/43347427575)
passed, including Windows/Linux/macOS, MSRV, compiled upstream comparisons,
five pinned projects, unchanged visual baselines and dependency/license checks.

Input/persistence inspection reproduced two panics and one incorrect palette write:

- `tile_palettes::tests::commas_inside_comments_do_not_create_palette_rows`
  failed with an out-of-range slice when a comma inside a `tilepal` comment was
  mistaken for another row. Row detection now agrees with the decoder and
  preserves the comment and CRLF bytes while editing the actual palette row.
- `bounded_reads_handle_zero_exact_and_maximum_limits` failed with integer
  overflow for `read_bounded(path, usize::MAX)`. The extra-byte read bound now
  saturates; the test also checks zero, insufficient and exact limits.
- `palette_row_indentation_matches_the_decoder` reproduced a wrong-row write:
  the decoder accepted whitespace that the serializer's row matcher skipped.
  Matching their whitespace rules preserves indentation and updates both real
  rows in order instead of leaving one stale and assigning its color to the next.

The [current archive audit](releases.md#initial-release-archive-audit) covers all four
published unified binary targets and their matching source. Updated packaging
has regressions for selected launcher/version, retained attribution/licenses,
shared notice hashes, target dependency selection, offline documentation links,
source-only links pinned to the exact commit, dirty-checkout rejection and ZIP
executable modes. For the initial R1–R4 review, all five
[packaging jobs](https://github.com/vulcandth/polished-map-ng/actions/runs/43347427189)
passed, building the four targets offline from matching source. Independent
archive inspection verified hashes, architecture, executable modes, source
identity, exact license/notice bytes and local documentation links. The packaged
Windows CLI also inspected a synthetic two-block map successfully; no desktop
GUI testing was performed for this review.

The review inspected these boundaries:

| Boundary | Inspected concerns and disposition |
|---|---|
| Core | `map`, `tileset`, `plusplus`, `raster` and `printing`: private validated edit models, batch clone/commit behavior, bounded map/tile sizes, palette/bank indexing and Print mask bounds. Keep the pure model/render crate. `RgbImage` is an output/transfer record; the public PNG writer validates its dimensions and byte count. |
| Project | `document`, `transaction`, `events`, `codecs`, `tile_palettes`, `png_import`, `graphics` and `print_fonts`: read/decode/allocation limits, unrelated ASM retention, observed hashes, staged replacement, permissions and multi-file recovery. Corrected the reproduced reader and palette serializer defects above. Staged multi-file saves remain recoverable, not a claimed filesystem transaction. |
| GUI | Editor state/frame orchestration, Open/Save workers, document adapters, dialog dispatch and external drops: shared backend commands, pending-work/error handling, modal input guards and viewport-scoped transfer handling. Extracted cohesive modules; preserved command order and layout. |
| CLI | Command dispatch and `printing`: preview/apply and overwrite hash guards, bounded JSON/font inputs, typed errors and lazy font selection for plain export. Keep the explicit command frontend and shared backend; stable autonomous API work remains its own roadmap objective. |
| Platform | Windows color/font/home queries, script opener, macOS home lookup and native opacity: borrowed handles, bounded native buffers, main-thread/COM ownership, argument passing without shell interpolation, explicit unsupported/error results. Retain the narrow unsafe boundary and protocol regressions. |

Source inspection and automated checks do not prove freedom from every possible
bug, interoperability with every project variant or native acceptance.

This review is release preparation, not native parity acceptance. U3 and the
original master/plusplus gates remain assigned to human testers; future features
and general aesthetic matching are unchanged.

## Code organization and rustdoc

Implementation is organized by current storage semantics and feature ownership;
see the [source map](../CONTRIBUTING.md#where-to-make-a-change) and
[layout decision](architecture.md#crate-and-module-layout-review). Existing
launcher IDs, serialized values, Rust compatibility imports, asset bytes and
test baselines are retained. The extended event catalog is independent of
attribute storage. GUI state/startup/frame handling, event canvas/forms, tile
clipboard/dialogs and CLI parsing/execution/JSON records have distinct owners.

Shared file services/errors are separate from the map lifecycle. Attributed
block persistence has its own feature module, and the GUI uses the shared event
document directly after catalog selection. Typed map/palette adapters retain
their actual format constraints. Private storage and tile-draft names no longer
use the old branch terminology; compatibility names and provenance remain.

Rustdoc checks links, markup and crate landing pages in public and private builds.
Every public library item, field and variant now has documentation, enforced by
`deny(missing_docs)` at all four library roots. Examples exercise map history,
bank addressing, RGB edits and source-preserving event edits, and compile guarded
Save As and read-only discovery workflows. A1 still owns API stabilization.
The review preserves valid-input format semantics and native acceptance status;
the direct PNG helper's malformed-buffer correction is recorded in
[deviations](deviations.md#initial-release-input-robustness-corrections).

Verification on Windows: workspace format/Clippy/tests/doctests, GUI Clippy with
all features, strict public/private rustdoc, production native-adapter features,
documentation links, packaging-tool tests and asset/vendor provenance checks
passed, including 565 tests/doctests with 54 opt-in tests skipped. Function-body
and diff review accounted for moves/private renames, the removed event forwarding
enum, formatting, and shared RGB validation; rendering baselines were unchanged.
The PNG regression verifies invalid data cannot truncate an existing destination
or create a new one, while valid large-image output still decodes exactly.
Fixture/native tests remain opt-in, and no desktop acceptance campaign was run.
The reviewed code at `bce0ec2` also passed all eight
[CI jobs](https://github.com/vulcandth/polished-map-ng/actions/runs/43667464128).
Fresh unified tester packages for all four targets passed the
[publication checks](releases.md#unified-development-packaging); U3 remains open.

## Master source inventory

The inventory reconciles user-facing families in all 31 pinned master C++
translation units and their declarations. It links current implementation/tests;
it does not certify every source branch. Every row still participates in M7,
and OS interaction requires M6. Pure appearance is subject to the approved deferral.

| Original source / feature family | Current implementation and evidence |
|---|---|
| `main.cpp`: first path argument, startup theme/position/fullscreen/maximize | [GUI entry point](../crates/gui/src/bin/polished-map-ng.rs), [preferences](preferences.md), [window title](../crates/gui/src/editor/window_title.rs) |
| `main-window.cpp`: New/Open/Recent/Clear/Close, Save/Save As and each domain save, Exit | [File workflows](../crates/gui/src/editor/file_workflows.rs), [map-open tests](../crates/gui/src/editor/map_open_tests.rs), [recent paths](../crates/gui/src/editor/recent_maps.rs), [persistence tests](../crates/project/tests/persistence.rs) |
| `main-window.cpp`: all eight menu groups, 27 toolbar positions, availability, shortcuts and mode changes | [Menus and tests](../crates/gui/src/editor/menus.rs), [toolbar tests](../crates/gui/src/editor/toolbar_tests.rs), [menu inventory](menus.md) |
| `main-window.cpp`, `map.cpp`: map paint, fill, replace, swap, drag history, Undo/Redo, resize and event translation | [Map model](../crates/core/src/map.rs), [editing](../crates/core/tests/editing.rs), [resize](../crates/core/tests/resize.rs), [event workflows](../crates/gui/src/editor/event_workflow_tests.rs) |
| `map-buttons.cpp`, `widgets.cpp`: sidebar selection/right-release editing, map/tile/pixel picking and painting, internal swap/Control-copy drags, enabled Drag and Drop | [Block gestures](../crates/gui/src/editor/block_workflow_tests.rs), [tile gestures](../crates/gui/src/editor/tileset_editor_tests.rs), [drag tests](../crates/gui/src/editor/drag_tests.rs), [palette tests](../crates/gui/src/editor/palette_editor_tests.rs) |
| `main-window.cpp`, `widgets.cpp`: external URI/file drops and workspace eligibility | [Positioned drops](../crates/gui/src/editor/external_drop.rs), [native adapter evidence](#native-adapter-evidence) |
| `main-window.cpp`, `ruler.cpp`, `gameboy-screen.cpp`: rulers, grids, IDs/hex, priority, event/warp overlays, status, zoom, pan, hover guide and numeric hotkeys | [Rulers](../crates/gui/src/editor/rulers.rs), [status](../crates/gui/src/editor/status_bar.rs), [hotkeys](../crates/gui/src/editor/block_hotkeys.rs), [event hover tests](../crates/gui/src/editor/event_workflow_tests.rs), [zoom tests](../crates/gui/src/editor/zoom_tests.rs) |
| `block-window.cpp`, `metatile.cpp`, `metatileset.cpp`: tile selection, all eight modifier brushes, four collision fields, block copy/paste/swap, count and paired saves | [Block editor](../crates/gui/src/editor/block_editor.rs), [block model tests](../crates/core/tests/blockset.rs), [project blockset tests](../crates/project/tests/blockset.rs), [collision tests](../crates/project/tests/collisions.rs) |
| `tileset-window.cpp`, `tile.cpp`, `tileset.cpp`: pixel paint/fill/replace/swap, tile copy/paste/live swap/delete, swatches 1–4, Alt+1–8 palettes, priority and clipboard images | [Tile editor](../crates/gui/src/editor/tileset_editor.rs), [editor tests](../crates/gui/src/editor/tileset_editor_tests.rs), [tile model tests](../crates/core/tests/tileset.rs), [project tileset tests](../crates/project/tests/tileset.rs) |
| `roof-window.cpp`: nine-tile selection, pixel tools, internal/image clipboard, reversed roof display and independent save | [Roof editor tests](../crates/gui/src/editor/roof_editor_tests.rs), [roof workflows](../crates/gui/src/editor/roof_workflow_tests.rs), [project roof tests](../crates/project/tests/roof.rs) |
| `palette-window.cpp`, `colors.cpp`: color/monochrome grids, RGB5 sliders/spinners, RGB8 hex, Windows chooser, color copy/paste/live swap/drag, six palette sets and export | [Palette editor](../crates/gui/src/editor/palette_editor.rs), [palette editor tests](../crates/gui/src/editor/palette_editor_tests.rs), [palette model tests](../crates/core/tests/palette_edit.rs) |
| `option-dialogs.cpp`: Open/New size, tileset, roof and metadata choices | [M1a–M1e evidence](#discovery-and-codecs), [Map Options tests](../crates/gui/src/editor/map_options/tests.rs) |
| `option-dialogs.cpp`: Resize dimensions/nine anchors, Add/Sub block count, Overworld Map Size | [Resize tests](../crates/core/tests/resize.rs), [block workflows](../crates/gui/src/editor/block_workflow_tests.rs), [overworld dialog/tests](../crates/gui/src/editor/overworld.rs) |
| `option-dialogs.cpp`: Change Tileset and Change Roof, selection/defaults, cancel and dirty guards | [Tileset workflows](../crates/gui/src/editor/tileset_workflow_tests.rs), [roof workflows](../crates/gui/src/editor/roof_workflow_tests.rs), [dialog metrics](#controls-and-geometry) |
| `event.cpp`, `map-events.cpp`, Event Options: 22 macros, coordinates/prefix/suffix, hover, drag, options, double-click script dispatch, Shift-click warp, load/save/view/reload/unload | [Parser/model tests](../crates/project/tests/events.rs), [GUI workflows](../crates/gui/src/editor/event_workflow_tests.rs), [source differential](../crates/project/tests/reference.rs) |
| Print Options, `image.cpp`, `main-window.cpp`: five independent flags, Cancel/Copy/Export, image composition and PNG output | [Print dialog/tests](../crates/gui/src/editor/printing.rs), [source comparisons](../crates/project/tests/reference/printing.rs), [real-project Print](../crates/project/tests/real_print.rs), [PNG export](../crates/project/tests/png_export.rs) |
| `tiled-image.cpp`, `parse-asm.cpp`: 2bpp, padded LZ, CHR/ASM, PNG depths/interlacing/platform alpha, bounded errors | [Codec tests](../crates/project/tests/codecs.rs), [reference suites](../crates/project/tests/reference.rs), [PNG imports](../crates/project/tests/png_import.rs) |
| `palette-map.cpp`, `colors.cpp`, `tileset.cpp`: tilepal/priority, defaults, special/roof colors, compound graphics, 192/256 slots, trimmed PNG/ASM exports | [Graphics tests](../crates/project/tests/graphics.rs), [palettes](../crates/project/tests/palettes.rs), [tileset export tests](../crates/project/tests/tileset.rs) |
| `config.cpp`, `utils.cpp`: project root, filename conventions, path precedence, constants/metadata, dimensions, compound suffixes and numeric ordering | [Discovery](#discovery-and-codecs), [asset paths](#discovery-and-codecs), [asset ordering](#discovery-and-codecs), [discovery tests](../crates/project/tests/discovery.rs) |
| `widgets.cpp`, `hex-spinner.cpp`: defaults, numeric input, step/repeat/wrap/clamp, middle reset, labels, buttons, dropdowns, scrollbars and help HTML | Specialized GUI modules above and [popup tests](../crates/gui/src/editor/menu_popup/tests.rs) provide partial coverage |
| `modal-dialog.cpp`: errors, warnings, success, unsaved confirmations and About | [Message dialog tests](../crates/gui/src/editor/message_dialog/tests.rs), [About](../crates/gui/src/editor/about.rs), individual workflow tests |
| `help-window.cpp`: full help text, scrolling, external links, resizable nonmodal window and dismissal | [Help implementation](../crates/gui/src/editor/help.rs), [Help tests](../crates/gui/src/editor/help/tests.rs) |
| `themes.cpp`, icon/resource/version headers: Greybird/Dark, fonts, inactive colors, application identity and imagery | [Fonts](../crates/gui/src/editor/fonts.rs), [menu marks](../crates/gui/src/editor/menu_popup/marks.rs), [asset audit](assets.md), [notices](../NOTICE.md) |
| `preferences.cpp`, startup/exit callbacks: settings, recent files, geometry, legacy stores and `meta128` acknowledgment | [Preferences](preferences.md), [preference tests](../crates/gui/src/editor/preferences.rs), [recent paths](../crates/gui/src/editor/recent_maps.rs) |
| `directory-chooser.cpp`, native file/clipboard/browser/editor calls | [Platform adapters](../crates/platform/src/lib.rs), [native adapter evidence](#native-adapter-evidence), workflow tests |
## Discovery and codecs

[Reference tests](../crates/project/tests/reference.rs) pair with the independent
`tools/*_oracle.py` drivers in CI. They cover every 2bpp bitplane pair, bounded
LZ/back-references, ASM/CHR parsing, PNG depths/Adam7/platform alpha behavior,
metadata and asset-path precedence, numeric filename ordering and every
representable Open factor-pair area. [Codec tests](../crates/project/tests/codecs.rs)
and [PNG tests](../crates/project/tests/png_import.rs) cover malformed inputs.

Open sizes use decoded block counts, prefer 10×9 multiples, and honor explicit,
filename and supported metadata context. Shared files require an actual tileset
choice. The GUI can acknowledge oversized prefixes; short files fail, and strict
headless opens reject mismatches. ASM imports preserve source through binary
Save As. Compound names, graphics row padding, output paths and PNG platform
policy remain explicit contracts, covered by
[asset paths](../crates/project/tests/reference/asset_paths.rs),
[discovery](../crates/project/tests/reference/discovery.rs) and
[map opens](../crates/project/tests/map_open.rs). The asset-path comparison
checks one [deliberate difference](deviations.md#unified-source-capabilities)
separately. Given two exact matches, classic storage prefers `MAPDATA`.
Removing its last matching file leaves the original loader pointing at a
missing file. NG reads the exact match in `gfx/tilesets` and keeps its PNG
output there. A shorter base name never substitutes for a compound sheet.

## Editing and persistence

Core [map](../crates/core/tests/editing.rs), [resize](../crates/core/tests/resize.rs),
[block](../crates/core/tests/blockset.rs), [tile](../crates/core/tests/tileset.rs),
[roof](../crates/core/tests/roof.rs) and [palette](../crates/core/tests/palette_edit.rs)
suites check validated commands and source history boundaries. Project tests
cover guarded saves, unrelated ASM retention, hash conflicts, paired rollback and
preserved recovery data. See [persistence](../crates/project/tests/persistence.rs),
[collisions](../crates/project/tests/collisions.rs), [tilesets](../crates/project/tests/tileset.rs),
[events](../crates/project/tests/events.rs) and [PNG export](../crates/project/tests/png_export.rs).

GUI tests cover draft acceptance/cancellation, separate dirty domains, palette
import continuations and save-feedback ordering. Resizing stages events with the
map; palette export remains separate from map Save. Safety
corrections and unsupported malformed cases belong in [deviations](deviations.md).
These tests do not establish crash-safe filesystem-wide transactions; automatic
journal discovery/replay remains A2.

### Project boundary checks

The [project tests](../crates/project/tests/project_boundary.rs) use separate
temporary directories for a project and its external files. They check
Windows junctions and Unix symbolic links. Windows file links require the
symbolic link privilege or Developer Mode.

The tests check both storage formats, collision files, graphics, roofs and
event scripts. They also check internal links and explicit external file
selection. A changed link must not permit a write, even if both files have
the same contents. A rejected companion must leave the first file unchanged.
Retarget the project alias after opening a map and check that later event
imports use the original directory. Change the roof table's parent while
confirming **Load Roof Colors** and verify that the palette stays edited
and unchanged. The [recovery tests](../crates/project/src/transaction.rs)
also verify that if JSON cannot encode a path, the save leaves all
destinations unchanged and removes its temporary files.

The initial Map Options form uses one [inventory](../crates/project/src/format/tests.rs)
for selector labels, hints and storage. Confirmation reads the project again.
[Source checks](../crates/project/src/file_io.rs) bind a save to the bytes
actually decoded and reject changes during decoding.

The [directory test](../crates/project/src/file_io/directory.rs) attempts a
directory change between the last check and publication. The
[editor test](../crates/gui/src/editor/block_workflow_tests.rs) uses
**Resize Blockset** and Save. It checks the error, unsaved edits and file
contents in both formats. These automated tests do not establish native
acceptance.

On Windows, repeat the [five-project editor tests](../crates/gui/src/editor/project_tests.rs)
with the pinned checkouts in a disposable Ubuntu home directory. Point the
five fixture variables and the test process's `TEMP` and `TMP` at directories
on the same share. Run the ignored `pinned_projects` and `real_plusplus_`
tests with the Windows test executable and `--test-threads=1` to avoid
competing for share I/O during the load timeout. Both `\\wsl$\Ubuntu\home\…` and
`\\wsl.localhost\Ubuntu\home\…` passed map and asset saves, byte checks,
reopening and temporary-directory cleanup. Use ordinary directories. Windows
could not open the Linux directory symlinks on the test host.

To check mixed WSL addresses, put a custom `.pal` and fallback `.asm` beside
a map with no higher-priority event script. Open the map through one address
and select the same project through the other. Verify both files load as
they do with matching addresses. Reverse the addresses and repeat. A sibling
directory or a different distribution must remain outside the project.

## Controls and geometry

Source rectangles and input rules are encoded in GUI modules and tested without
manual pixel placement. The following measurements are logical points; DPI is
applied once. Text-dependent widths use the selected font and are not claims of
native font equivalence.

| Area | Contract / evidence |
|---|---|
| Main client | Source 800×600, NG first launch 896×600. Menu 21, toolbar 26, current reviewed status 26 (source status was 23). Buttons 24×24, eight six-point toolbar separators. [Toolbar tests](../crates/gui/src/editor/toolbar_tests.rs), [status tests](../crates/gui/src/editor/status_bar/tests.rs). |
| Workspace | [Map scale](#map-scale) from 32 to 128 points per block, four-column sidebar plus scrollbar, inset pan bounds, initial strict-margin centering, fractional-scroll rulers. [Open scrolling](../crates/gui/src/editor/open_scroll_tests.rs), [pan](../crates/gui/src/editor/workspace_pan/tests.rs), [zoom](../crates/gui/src/editor/zoom_tests.rs). |
| Numeric/default controls | Arrow wrap/repeat, typed clamp, Enter consumption, signed hex and middle-release reset. Palette baseline changes on swatch selection, not each channel edit. [Numeric](../crates/gui/src/editor/widgets/numeric_input/tests.rs), [defaults](../crates/gui/src/editor/widgets/default_value/tests.rs), [slider](../crates/gui/src/editor/widgets/nice_slider/tests.rs). |
| Map Options | Measured labels/control rows, ten-point right inset, staged folder/roof overrides and bounded dropdowns. [Map Options tests](../crates/gui/src/editor/map_options/tests.rs). |
| Asset previews | Stale background results cannot replace current selection; dropdown and preview scroll independently; tileset client fits available screen space. [Preview geometry](../crates/gui/src/editor/choice_preview.rs). |
| Event fields | Opening single/multiline mode and bounds stay fixed. Actual wrapped text plus padding sets opening height; growth scrolls inside a fixed outer frame. [Event workflows](../crates/gui/src/editor/event_workflow_tests.rs). |
| Menus | Pinned FLTK row/column measurement, indicators and contrast oracles; reviewed egui surface/gap changes are explicit deviations. Modal, mnemonic and per-event shortcut guards tested. [Popup tests](../crates/gui/src/editor/menu_popup/tests.rs). |
| Artwork/overlays | Source/decoded hashes, disabled arithmetic, priority patterns and warp masks have independent checks. [Asset provenance](assets.md) owns origins, rights and reproduction. |

Ordered native-event regressions cover press/move/release batches delivered in
one frame, including release outside a child: [pixel gestures](../crates/gui/src/editor/tileset_editor/pixels.rs),
[asset transfers](../crates/gui/src/editor/drag_tests.rs), event dragging and
[native viewport hit layers](../crates/gui/src/editor/dialog_host/tests.rs). They exercise
both storage models and scales 1/2; single-scale tests are not mixed-monitor evidence.

## Print and fonts

The [source Print differential](../crates/project/tests/reference/printing.rs)
checks native-sized composition, clipping and independent Grid/IDs/Priority/
Events/Warp IDs flags with controlled text masks. [Real-project Print](../crates/project/tests/real_print.rs)
adds actual project data. GUI [worker/input tests](../crates/gui/src/editor/printing/tests.rs)
cover captured live drafts, asynchronous output, overwrite/cancel guards and
native Copy events; [CLI tests](../crates/cli/tests/printing.rs) cover headless use.

Font selection preserves collection indices/variable axes and reports substitutions.
Windows may use Arial Bold instead of synthesized Microsoft Sans Serif Bold;
macOS uses system/fallback UI faces and Menlo/SF Mono/Monaco/Courier roles. CPU
coverage differs from native FLTK hinting. Exact fonts and backend alpha rounding
remain under the aesthetic deferral, not completed Print pixel parity.

## Native adapter evidence

| Boundary | Automated verification | What it does not establish |
|---|---|---|
| File drops | Real OLE callback/media, isolated X11 selections/INCR, independent Wayland socket peer; viewport bounds/order/scale/guards | Real file-manager cancellation/capture and mixed-DPI delivery on every desktop |
| Modals | Hidden Windows/macOS ownership/lifetime tests, Xvfb transient ownership, Wayland parent/xdg-dialog protocol; renderer sizing/lease tests | Integrated focus, native chooser, placement and DPI workflows |
| Opacity | Hidden Win32 calls, Xvfb property roundtrip, Wayland surface/frame/resource probe | GPU/compositor pixel output, unsupported compositor title bars, actual F10/restart behavior everywhere |
| Clipboard | Independent X11 PNG/BMP owner and Wayland fragmented transfer/lifetime/timeout/codec probes; targeted macOS binding lints for Intel and Apple Silicon | Arbitrary app/compositor interoperability or all native acceptance |
| Browser/script/color adapters | Injected routing/errors, platform compile and bounded native helpers | Actual associations, cursor placement in associated editors or user dialog interaction |

[Vendor maintenance](../vendor/README.md), [architecture](architecture.md#native-external-file-drop-integration-gate)
and [CI](../.github/workflows/ci.yml) own patch rationale, limits and exact commands.

The maintained macOS clipboard adapter uses the objc2 0.3.2 associated constructors
and current byte-order constant. The underlying Core Graphics calls, RGBA flags,
data-provider release callback and pasteboard operation order are unchanged.
Only unsafe blocks around calls declared safe by those bindings were removed;
raw-pointer/native ownership operations retain their safety boundaries. The
[vendor record](../vendor/NOTICE.md#arboard-370) documents this compatibility cleanup.

## Native profile preference lifecycle

The opt-in [native example](../crates/gui/examples/native_preferences.rs) runs
NG in separate processes with temporary eframe stores. It checks shutdown
save, 896×600 → 720×520 normal resize/restart and future-record preservation.
CI runs it on Windows/macOS and isolated Linux Xvfb.

It does not check unified legacy import (there is none), default OS directory
discovery, moved/maximized/fullscreen windows, mixed DPI, Wayland placement,
power loss or interactive canceled exits with documents. Unified setting isolation
has [dedicated tests](../crates/gui/src/editor/preferences/restart_tests.rs). M5/PP3/U3
remain open for integrated lifecycle acceptance.

## Plusplus source audit

Pinned plusplus differs from master in 43 source/header files, adds `deep-tile`
and removes `palette-map`. Its implemented model keeps occurrence attributes
separate from up to 512 raw tiles; map/block IDs remain bytes. Fixed plusplus
accepts binary maps and its own metadata/assets, with no master ASM map/CEL/CHR
workflow. Eight game palettes share six sets; there is no editable monochrome
ninth palette. Its 26-macro catalog omits master's four pokered macros and adds
Pokémon/Red++ forms. Unified capabilities are broader as recorded below.

### Addressing and serialization contracts

Attributes use bits 0–2 for palette, bit 3 for bank, bits 5/6 for X/Y flip and
bit 7 for priority. Bit 4 is discarded by the original reader/writer. Offsets and
attributes are separate 16-byte rows. Attribute files may end after fewer whole
rows than offsets; remaining rows are zero. Excess/partial rows fail. Resaving
an edited blockset emits all rows with bit 4 cleared.

| Graphics ordinal | Default bank:offset | Bank 0 first option |
|---|---|---|
| $000–07f | $0:00–7f | $0:00–7f |
| $080–0ff | $1:00–7f | $1:00–7f |
| $100–17f | $1:80–ff | $0:80–ff |
| $180–1ff | $0:80–ff | $1:80–ff |

Changing bank order changes interpretation, not stored bytes. The original
attribute loader enables the 512 option only for a resolved ordinal **greater
than $100**, while graphics count enables it above 256 tiles. Preserve this
threshold in compatibility code; it is not the ordinary >=256 test.

Brush footprints share master's eight modifier patterns, but flip the destination
coordinates across the entire footprint and apply occurrence attributes. At
sheet edges, signed intermediate indices pass through `Tile::bank_offset`;
modulo-512 arithmetic would produce different results. The port bounds public
selected indices while reproducing these internal conversions.

`config.cpp` searches full compound names before the base before the first dot.
Offsets/attributes search `data/tilesets` then `tilesets`. Collisions search
`data/tilesets/*_collision.asm`, `.inc`, then `tilesets/*_collision.asm`, `.bin`;
master's `data/tilesets/*_collision.bin` candidate is absent. Graphics use
`gfx/tilesets` with PNG → 2bpp → 2bpp.lz, roofs use `gfx/tilesets/roofs`.
No palette-map file belongs to a plusplus blockset.

## Plusplus backend and GUI evidence

| Domain | Evidence |
|---|---|
| Attributes, bank mapping, brushes and raster | [Core tests](../crates/core/tests/plusplus.rs), [graphics](../crates/core/tests/plusplus_graphics.rs), [compiled original](../crates/project/tests/plusplus_reference.rs) |
| Project graphics, compound output and roofs | [Graphics/persistence tests](../crates/project/tests/plusplus_graphics.rs), [project tests](../crates/project/tests/plusplus.rs) |
| Metadata, maps and palette sessions | [Map tests](../crates/project/tests/plusplus_maps.rs), [palette oracle](../crates/project/tests/plusplus_palettes.rs) |
| Catalog, scripts, warp rules and punctuation | [Events](../crates/project/tests/plusplus_events.rs), [all-macro GUI adapters](../crates/gui/src/editor/documents/tests.rs) |
| Asset drafts, transfer/resize, switching and bank controls | [Session lifecycle](../crates/gui/src/editor/attributed_assets/tests.rs), [switching](../crates/gui/src/editor/attributed_assets/switching_tests.rs), [block](../crates/gui/src/editor/block_editor/attributed/tests.rs), [tile/roof](../crates/gui/src/editor/tileset_editor/attributed_tests.rs) |
| Shared identity, settings and Help | [Application](../crates/gui/src/editor/application.rs), [settings tests](../crates/gui/src/editor/preferences/restart_tests.rs), [Help tests](../crates/gui/src/editor/help/tests.rs) |

Baseline plusplus block client is 477×432: tile viewport (10,36,273,258),
block grid (337,36,130,130), attribute rows y=176/202/228 and collision fields
(313,279,154,22) spaced by 26. Raw tileset is 441×304, roof 226×228; palette
width is `295 + max(text_width("YELLOW:",2), text_width("BROWN:",2))`, height 191.
Tests check formulas/hit bounds and expanded sheet panning; these baseline
measurements do not close native placement/font acceptance.

## Unified format detection and upstream drift

U1 reconciliation is complete on `main`. Root markers locate projects; map hints,
metadata and the selected asset determine storage. Encoding remains independent.
The following dispositions cover the 43 changed/branch-only source/header files
at the pinned revisions. Historical launcher differences describe the sources.

| Source family | Difference and disposition | Implementation and verification |
|---|---|---|
| `config.cpp`, `option-dialogs.cpp` | Different root markers, asset directories, map suffixes, metadata macros and legacy pokered layouts. Detection uses union root markers and selected-asset evidence. | The [shared discovery tests](../crates/project/tests/map_metadata.rs) check both layouts, filename precedence, signed headers and conflicting aliases. The [attributed comparisons](../crates/project/tests/plusplus_maps.rs) verify original behavior and the additional syntax NG supports. |
| `map.cpp`, `parse-asm.*`, `tiled-image.cpp` | Master added ASM `.map`, `.CHR` and `.CEL` imports absent in plusplus. Shared bounded ASM codecs already exist. Detection treats map encoding separately from attributes. | ASM map import retains explicit binary Save As; CHR tiles/roofs now work with either attribute model. CEL stays the classic blockset source adapter, without invented occurrence-attribute conversion. See the unified source tests below. |
| `metatileset.*`, `metatile.*`, `deep-tile.*`, `tile.*`, `palette-map.*` | Master stores tile palettes; plusplus stores per-occurrence bank/palette/flips/priority and expands to 512 tiles. Both models and guarded persistence remain distinct. | Shared GUI block/pixel workflows dispatch to validated storage-specific commands. `plusplus_reference.rs` checks original rendering strides; block/tileset suites cover banks, attributes, trimming, compound assets and guarded multi-file saves. The unified asset test below checks real saved output. |
| `tileset.cpp`, `image.*` | Different slot/bank order and undefined-tile/export handling. Plusplus's nonzero-offset export overread is already corrected and documented. | Classic `tileset_export.rs` preserves slot gaps and palette-map lines; plusplus `graphics.rs` preserves linear sheets, interior blank trimming and row padding. Shared image codecs bound allocations. Both exports retain their existing reference/golden tests. |
| `map-events.cpp` | Master includes pokered `warp/sign/object/warp_to`; plusplus adds Pokémon/PC/base macros. Master distinguishes a four-argument map `warp` from a three-argument script command. | One parser recognizes all 30 macros for GUI, CLI and backend. The original subsets are fixtures only in the source comparisons. [CLI tests](../crates/cli/tests/commands.rs) reject obsolete file-only edit preconditions and verify source-preserving changes in mixed scripts. |
| `main-window.*`, `map.h` palette loading/saving | Master monochrome fallback, priority palette-map output and suppressed monochrome roof-color import are intentional storage capabilities. Master also recognizes numeric outdoor environments `1`/`2`; plusplus accepts only `TOWN`/`ROUTE`. | NG accepts both numeric and named outdoor environments with either storage model. Palette sessions and monochrome fallback are document-sensitive as verified below. |
| `config.cpp` collisions | Master also checks `data/tilesets/*_collision.bin`; plusplus omits that candidate. Both already support binary collision codecs. | Both storage models use one ordered list of collision candidates. |
| `main-window.cpp` save warning | Master's one-time 128-block engine warning is absent in plusplus. | Shared save feedback checks active storage. Classic warning and attributed saves are covered by save-feedback tests; bank-display options do not determine engine limits. |
| `block-window.*`, `palette-window.*`, `roof-window.*`, `tileset-window.*`, `map-buttons.*` | Attribute ownership, flips, bank order, keyboard actions, raw grayscale previews and dialog dimensions differ. | Shared pixel gestures, clipboard/drag transfers and palette controls retain storage-specific drafts. Block occurrence shortcuts/stamps and raw tile/roof tests cover the attributed paths; classic palette/priority and skip-slot operations retain their tests. Sheet scroll resets on open and right-click selection reveals the chosen tile. Geometry remains source-derived; approved aesthetic exceptions stay deferred. |
| `colors.*` | All 192 game palette RGB triples match. Master additionally supports monochrome sets; plusplus raw editing uses fixed grayscale and separate undefined colors. | Shared RGB editing/import/export keeps the eight-game-palette boundary on attributed data, master's monochrome layouts on classic data, and roof overlay semantics. Palette oracle tests compare supported layouts; unified session tests preserve edited colors across storage changes. |
| `ruler.cpp`, `widgets.cpp`, `version.h`, `main.cpp` | Ruler include-only change; plusplus fixes framed workspace pan bounds; executable/version names and Windows light-theme choice differ. | `workspace_pan` uses inset content bounds with input/geometry tests. NG keeps stable identity/settings independent of storage. Existing light/dark and M4/font/theme exceptions govern visual differences. |

## Unified Open/New and session transitions

[Detection](../crates/project/tests/format_detection.rs),
[metadata](../crates/project/tests/map_metadata.rs),
[legacy source adapters](../crates/project/tests/tile_sources.rs),
[ASM imports](../crates/project/tests/assembly_import.rs),
[context changes](../crates/project/tests/storage_switch.rs) and
[GUI workflows](../crates/gui/src/editor/project_tests.rs) cover ambiguous/mixed assets,
canceled/failed adoption, both palette sessions and explicit context-changing
Save As. Filename hints are emitted only when current inventory resolves them
uniquely, including compound/numeric aliases. No headers or companion formats
are silently converted. Combined [event tests](../crates/project/tests/event_catalog.rs)
retain script `warp` disambiguation and untouched source.

## Document navigation

[Navigation tests](../crates/gui/src/editor/file_workflows.rs) submit multiple
shortcuts before a single frame. Start with saved blocks [0, 1] and unsaved
[1, 1]. Send Open Recent, Close, New, Save and Undo. The question must still
refer to opening another map and both byte arrays must be unchanged. Cancel
and reverse the Close and Open Recent order. Only Close may proceed.
Separate [digit binding tests](../crates/gui/src/editor/block_hotkeys/tests.rs)
verify the selected block takes precedence over a conflicting recent shortcut.

The earlier tests assigned digits after the selection had settled. On Mac,
a sidebar release and Control+3 arrived in one frame and the previous block
got the binding. The [gesture tests](../crates/gui/src/editor/project_tests/gestures.rs)
place a digit before and after a sidebar release and after a secondary press
on the map. Each should use the selection at that point in the sequence,
even if the pointer has already crossed to the other panel. Check the next
digit and Alt+digit after assignment and clearing, with no edit or undo step.
An unassigned Alt+digit after a paint click must prompt about the unsaved
edit before opening a recent map. After a secondary sidebar click it must
leave Edit Block open.
Checking drag-copy separately missed a drop being applied before an earlier
click. In one frame select a source block, bind 3, Command-drag it onto a
second block and bind 4. Verify the destination is selected, 3 still picks
the source and 4 picks the destination. One Undo restores the original
block bytes and keeps both bindings.

## Short menus and workspace keys

At 335 × 262, the first View row used to cover the menu title. The
[menu tests](../crates/gui/src/editor/menu_popup/tests.rs) navigate File
and View from first to last with Down, check the visible bounds, operate
a scrollbar arrow and the wheel, activate a command and reopen the menu.
The menu scrolls only when reduced leading would still leave a row clipped.

The [workspace tests](../crates/gui/src/editor/workspace_pan/tests.rs)
reproduce unmodified arrow input over the canvas and four-column picker.
Use the same logical step as each surface's scrollbar arrows. Check both
sidebar positions, repeat events in one frame, a clamped boundary, a captured
drag, a focused widget, a menu and a modal. Dialog sheets retain grid navigation.

## Map scale

[Map scale tests](../crates/gui/src/editor/zoom_tests.rs) exercise the toolbar,
keyboard, embedded and system menu model, modal guard, anchor and scroll limits.
Check both magnifiers at their limits and step using plus, equals and minus
with and without Shift. The former bracket shortcuts remain on Windows and Linux.
The 1× ↔ 2× toggle retains the pinned integer scroll calculation. Transitions
involving 3× or 4× scale the visible center and clamp it against the new viewport,
including both scrollbars. The picker keeps its scroll offset while its cell size
is unchanged. [Settings](../crates/gui/src/editor/preferences.rs) still encode
100% and 200% as booleans. Higher settings use integer percentages. Earlier builds
preserve an unreadable record and use defaults until reopened in a newer build.

[Gesture tests](../crates/gui/src/editor/project_tests/gestures.rs) compare
pointer hits with painted cells on both sides and in both formats.
[Priority](../crates/gui/src/editor/priority.rs) and
[event checks](../crates/gui/src/editor/event_workflow_tests.rs) measure the
last quarter-tile slot, half-block markers and 10×9-cell screen overlay at
all four scales. Test keyboard layouts and native menu delivery on hardware.

## Collision suggestions

The [catalog](../crates/project/src/collisions/catalog.rs) reads the first
`constants/collision_constants.asm` or `.inc`. It recognizes declarations
without evaluating assembler expressions or following includes. Project
loading treats absent or unreadable suggestions as free text. The
[pinned fixture check](../crates/project/tests/collisions.rs) expects 115
suffixes for Gold, 109 for Crystal and 73 for Polished Crystal.

[Tileset changes](../crates/gui/src/editor/project_tests/collisions.rs)
reload suggestions for both storage models only after successful validation.
The [map lifecycle tests](../crates/gui/src/editor/project_tests.rs) compare
open and close with an outstanding event action and a scrolled view.
[Interaction tests](../crates/gui/src/editor/project_tests/collisions.rs)
open both block layouts with 304 choices. They check all four fields at 1×,
1.5× and 2×, the last result, narrow hosts, keyboard dismissal and exact saved
assembly with custom expressions and comments. Merely reaching a field missed
the appended text. Type a replacement after Tab and reverse Tab with and
without a catalog. Also send text, Tab and more text in a single frame.
Each field must receive its own characters. Repeat with Shift+Tab and paste,
and check that a pointer click still places the caret.
[Numeric checks](../crates/gui/src/editor/widgets/numeric_input/tests.rs)
verify one stop per spinner while retaining arrow operation, limits and reset
behavior. Compare the popup with the bottom field inside a native Edit Block
window during U3.

## Five-project compatibility matrix

Counts below are asserted for immutable [fixture revisions](../upstream.lock.toml),
not support claims for every fork or current upstream head. Representative GUI
workflows here are headless interaction/persistence tests.

| Pinned project | Maps with resolved asset context | Maps requiring a tileset choice | Scripts / parsed events | Representative GUI workflow | Native acceptance |
|---|---:|---:|---:|---|---|
| [pokered](https://github.com/pret/pokered/tree/0dbf95cd12f5b1511c62ce69efe283000f780a8f) | 202 | 23 | 223 / 1,931 | PalletTown passes | Open |
| [pokeyellow](https://github.com/pret/pokeyellow/tree/b452f2ab07185075140061c5084ab866d5e4a794) | 203 | 23 | 224 / 1,964 | PalletTown passes | Open |
| [pokegold](https://github.com/pret/pokegold/tree/f2cde36f49b994c143bfd18582182302fdc76492) | 205 | 34 | 368 / 3,447 | NewBarkTown passes | Open |
| [pokecrystal](https://github.com/pret/pokecrystal/tree/bd983395006298e976ae1871ef092e87f3385506) | 236 | 18 | 388 / 3,684 | NewBarkTown passes | Open |
| [Polished Crystal](https://github.com/Rangi42/polishedcrystal/tree/1226ea17bb0bdf5de1bad706a688fe89af573981) | 418 | 34 | 607 / 6,518 | NewBarkTown passes | Open |

[Detection tests](../crates/project/tests/format_detection.rs) assert all counts.
All 846 context-resolved classic maps load/render/edit/save/reopen in temporary
copies; 418 attributed maps resolve/load their companions, supplemented by
plusplus rendering/save suites. Maps needing a tileset choice are counted rather
than silently skipped. [Event tests](../crates/project/tests/event_catalog.rs)
check independent declaration counts and exact source bytes across 1,810 scripts. GUI cycles alternate all
five projects and verify unchanged reference inputs.

Red/Yellow each have an intentional size mismatch: `UndergroundPathNorthSouth.blk`
is 92 bytes (4×23), while constants declare 4×24 and document the shortened file.
Tests assert rejection, then use explicit 4×23 options. NG does not pad or rewrite
metadata. Context-specific acceptance for unresolved shared maps remains U3.

## Unified cross-storage asset persistence

The [real-asset GUI suite](../crates/gui/src/editor/project_tests/real_assets.rs) edits,
saves and reopens copied block definitions, supported collisions, tile/roof
pixels, colors and events. It compares actual bytes/pixels, preserving maps during
asset saves and all reference originals. Red/Yellow cover monochrome palettes and
lack collisions/roofs in their chosen contexts; Gold/Crystal/Polished Crystal
cover color, collision and explicitly selected `new_bark` roofs. Attributed tests
also cover occurrence palette/flips. Roof choice must be repeated on reopen
because previews do not rewrite headers.

Mixed-storage tests change assets in both directions while retaining map/history,
events and palette sessions, require Save As after context changes and reopen the
suggested path. This is automated input/persistence evidence; native workflows
below cover only their stated operations and environments.

## Historical native acceptance evidence

The following focused checks remain useful regression evidence. They occurred
before the human handoff on November 8 and do not certify current binaries or
close the full platform matrix. Detailed input/output hashes and commands are
retained in the linked pre-cleanup record at the top of this document.

### Plusplus original-application interoperability

November 6–7 checks used Windows 11 25H2 (26220.9757) NG and unmodified pinned
plusplus on Ubuntu 22.04.5/WSL2 with FLTK 1.4.5, Xft and WSLg X11. Disposable
synthetic and pinned Polished Crystal projects covered:

- Bidirectional map/event/block/attribute/collision/roof/palette save/reopen,
  source-byte audits, external-write conflict rejection and canceled drafts.
- NG compound graphics → original; valid common/standalone graphics → NG.
  Original unique-sheet export reproduced an overread (544 aggregate tiles);
  NG rejected it without changing the file/session. The fixture was explicitly
  reset for subsequent checks; this was not a successful reverse compound roundtrip.
- Plain New Bark Town Print matched all 92,160 RGB pixels. X11 clipboard grid
  output also matched; priority differed by at most one channel unit in 158 pixels.
  Independent alpha math explains FLTK XRender premultiplication versus NG's
  software blend. Text differences stayed inside expected label/event regions;
  native glyph equality is not claimed.
- BMP-only original → NG and PNG NG → original tile/roof clipboard exchange.
  Cross Windows/WSLg image transfer failed in both directions and is not counted.

The native passes exposed batched event/pixel/asset input defects, now covered
by ordered-event regressions. Complete PP3/PP4 workflows remain open.

### Wayland checks and unresolved limits

Separate plusplus at `6044f08` passed standard PNG/BMP clipboard exchange with an
independent peer on Weston 9 nested under WSLg and directly on WSLg, with DISPLAY
unset and no data-control extension. Print capture matched the X11 grid baseline;
a generated tile pasted correctly, and copied selection survived draft closure.
This verifies focused protocol/application exchange, not arbitrary app acceptance.

Later builds verified batched pixel/transfer fixes, native hit-layer registration,
rounded slider reset/outside release, measured scale-two geometry and hidden
sizing-pass suppression. `10019ad` fixed fullscreen startup request ordering;
`fc18238` fixed frame-subsurface keyboard routing, with failing-before/passing-after
protocol probes and native repeats.

Limits remain: these were single-output nested sessions, not mixed monitors.
Unadjusted injected pointer coordinates did not align with scale-two captures;
direct-host verification is required before attributing that to product geometry.
Weston could place the titlebar above the output after fullscreen startup and
could send keyboard leave without refocusing the client when hiding its frame.
A synthesized move did not establish successful capture. Wayland file managers
did not start a valid drag in the attempted input sequences; no successful drop
or NG receiver failure was established. The unified Wayland attempt only reached
startup Map Options, without a completed workflow.

### Unified Windows five-project native checks

Packages `4edcbc6` through `5332c83` exercised representative project alternation,
monochrome/color transitions, map and attributed block save/reopen, mixed-storage
Change Tileset with history/events intact and explicit context-changing Save As.
Later checks covered classic/compound tile and roof output, palette export/import,
ASM collisions, Gen 1 events and combined legacy/plusplus event fields. Exact
byte/pixel audits found only intended changes and source-compatible trimming.
Binary collision coverage used a synthetic fixture, not the five projects.

Windows Paint exchange at `5332c83` verified distinct edited tile/roof images,
both storage contexts, clipboard lifetime after closing drafts and canceled
writes. At `66ca4b6`, actual Ctrl+C in Print worked after fixing native Copy-event
routing; all 16,384 decoded pixels matched the corresponding 128×128 PNG export
in each storage context with all five overlays. This is NG clipboard/export
agreement, not original-app pixel parity. Explorer drops were not delivered
because the automation API rejected the cross-window endpoint. Mixed-monitor,
full desktop/lifecycle and remaining original-application checks stay open.

### Unified Linux X11 original-app exchange and file drops

The `66ca4b6` Linux package ran on isolated Xvfb under Ubuntu 22.04.5/WSL,
software GL, no window manager or portal. Pinned original master/plusplus apps
used FLTK 1.4.5. Plain Print for both New Bark Town contexts matched every one
of 92,160 RGB pixels against the corresponding original. Bidirectional original
BMP/NG PNG tile exchange matched all 64 expected pixels after a deliberate edit.

Actual Thunar drops exercised classic → attributed → classic, workspace/sidebar
eligibility, Open cancellation and dirty/discard guards. Returning to classic
reproduced its original Print baseline. All 12,427 copied input files and reference
originals remained unchanged; every tile draft was canceled and no Save used.
This does not verify portals/native choosers, window-manager focus, mixed DPI,
Wayland, the full Print-overlay matrix, Linux roof exchange or project-save
interoperability. Those limitations remain U3 work.

## Reviewed corrections

| Roadmap item | Implemented corrections and retained verification |
|---|---|
| M8, November 1 report | Per-event shortcut modifiers, physical digit unbinding, disabled implicit whole-UI zoom, selectable credits/errors only, folder chooser, bounded dropdown clients, Dark Theme, About links and scrollbar contrast. Headless regressions, inspected snapshots and focused Windows input checks. |
| M9, November 7 report | Priority alignment, square centered swatches, bounded asset previews, monospace WRAM labels, empty-map guidance, first-launch system theme and original Windows multi-size resources. Geometry/input, asset and focused Windows checks; delivered to both parity profiles. |
| U4, November 8–9 report | macOS indirect-call-validation workaround and font/Print fallbacks; stable Options groups, project/roof context, bounded preview sizing, title/menu/numeric adjustments and input/output CI smoke step. Automated cross-platform verification; older Intel Mac retest remains with humans. No measured RAM savings. |
| Hex alignment follow-up | Palette hex text vertically centered within the unchanged field. Existing input checks and inspected color/monochrome snapshots pass. |
| U5, November 10–11 report | Aligned Project options, fixed opening multiline-field height/frame, egui menu surfaces and toolbar-consistent 26-point status strip. Inspected snapshots plus regressions for bounds, growth and Cancel. |
| U6, right padding | Ten-point inset from the actual native client bounds, accounting for label/spacing/Browse widths. Long closed selections truncate; popup list width is independent. Light/dark 1×/2× geometry and Cancel regressions. |

Current tests live in map-options, numeric-input, palette, event, popup, status,
choice-preview and unified suites linked above; native fonts/roof inference have
[font](../crates/project/src/native_fonts.rs) and [roof-layout](../crates/project/src/roof_layout.rs)
regressions. [Release records](releases.md) identify published revisions; the
[roadmap](roadmap.md) retains completed work and future proposals. `paletteswap`,
NPC previews, native menus/theme/search and other requested features remain
unimplemented future work. Mon-palette and game-specific discussion is out of scope.

## Editor and Mac review

The December 11 scope covers #83, #87–93, #3–6, #19, #33, #38, #58 and #69.
The GUI library tests exercise longer scrollbar holds, captured pixel motion,
signed event hover, Resize Map, right-side block selection at both zooms,
stored settings, Help search and wraparound, usage scopes, packed colors,
24-row scrolling and contact sheets compared to individual block renders in
both storage formats. The menu tests use the real symbol face at 1× and 2×
and check shared command state and disabled actions.

Human checks remain open. On both Mac architectures verify the application
menu and checkmarks, Command+H, shifted Change shortcuts, focused text edits,
Quit and Cancel with unsaved maps and palettes, and modifier alignment in both
themes. Check the tree in Finder, Dock and Command+Tab (#26, #93).
Windows feedback confirms sustained arrow scrolling, warp palette restoration
and Ctrl+E. Repeat navigation and scrolling on Linux and both Macs. Headless checks do not establish native acceptance.

## Help and blockset review

Menu tests check contiguous top-level hit areas from 100% to 200%
in 25% steps and navigation at the minimum client size. Toolbar tests check
control bounds and toggle Rulers across scale changes and back to 100%.
These simulations leave OS scaling, mixed-monitor moves and the native Mac
menu for human verification (#27). Help tests check platform-specific
launch and shortcut text, search in the displayed text, and repeated frames
at different widths. A fixed scrollbar gutter keeps the line width stable.
The native window requests its size when opened and remembers the client
size for reopening. The intermittent Windows reflow (#96) did not recur
in Sylvie’s retest. The Help text checks cover both storage models,
the two printers, the new menu paths and separate palette export.

Print Blockset tests exercise File menu dispatch, cancellation, clipboard
output, independent map preferences and both storage formats. Preference
tests cover older settings and saved Grid, IDs and layout choices. Dialog
geometry tests check that the sidebar layout comes first and all three
choices align at four scales. Core checks cover the
three layouts, grid, IDs and incomplete sheets through 256 blocks.

[Menu tests](../crates/gui/src/editor/menu_popup/tests.rs) exercise usage
marks and sidebar placement at minimum size and check popup opacity without
altering the parent painter. Empty-canvas checks cover both drag settings
and the Open action. See [menus](menus.md) and [printing](usage.md#workspace-and-exports).

## Shared editor controls

The [native dialog harness](../crates/gui/src/editor/dialog_host/tests.rs)
checks all seven brush combinations and key release in both storage models.
The selected tile stays in the client while the native title changes.
Keep a key and modifier down when opening a modal, send input to its blocked
parent and allow the parent to settle. Focus loss clears held input once.
Earlier tests checked cancellation but missed the immediate repaint that
egui schedules for every event, including repeated synthetic focus losses.
The harness checks the repaint delay after settling and repeats the
transition with a second child. Parent close requests still reach the editor.
An unchanged child title also requested another frame on every pass.
Resize Map and both Edit Block layouts now check the first title, changes
of brush and the absence of repeat title commands on subsequent frames.

The Help builder test checks Windows caption initialization in both themes.
The previous Windows report confirmed the light Help interior and identified
an unreadable title. Check Help on a dark Windows desktop after switching
NG to Light and again after reopening. Native confirmation remains part of U3.

The [swatch checks](../crates/gui/src/editor/tileset_editor_tests.rs) sample
both border layers and digit centers in horizontal, vertical and roof layouts.
At 12 points, the Windows UI and Consolas line boxes measured about 15.94
and 14.06 points. Centering the inline code splits that difference, raising
the symbols by one pixel at 100% without shifting standalone inputs.
The two 200-item choice tests exercise the same dropdown and verify that the
last item remains selectable without enlarging either dialog. Asset workflow
tests cover failed previews, selection cleanup and unchanged document state.

## Dialog readability

Help fills its own client area before painting the document. Headless tests
place a contrasting surface underneath and sample the margin and footer
in both themes. Edit Block, Edit Tileset, Edit Roof, Edit Current Palettes
and Overworld Map Size use the configured body font for static labels.
The overworld explanation checks 12- and 13-point text with inline symbols.
Color and monochrome palette tests sample the grid and both one-point
borders around the 22-point preview.

On Windows the [window adapter](../vendor/patches/egui-winit-0.37.0.patch)
sets the dialog theme at creation, before the hidden sizing pass.
The Windows test checks both theme choices and preserves system defaults
for the main window. Native verification remains open under U3. On a dark
Windows desktop, switch NG to Light with F9, open Change Tileset and Edit
Current Palettes, then repeat in Dark. Check caption text, the close glyph
and the background on first show and after reopening.

## High-DPI command icons

The [icon adapter](../crates/gui/src/editor/icons/high_dpi.rs) serves 23
commands with Fugue artwork at 2×. Tests compare the Undo and Redo arrows
and Sylvie’s Resize Blockset ± with their source PNGs at both sizes and in
both themes.
The same commands use matching 16×16 Fugue artwork at 100%, except Grid,
which retains both original palettes. Both scales use a 16-point footprint.
In egui menus, View → Palettes uses the color wheel while Edit Current
Palettes uses a swatch. Native Mac menus omit decorative artwork. Both
keep the selected palette marked. In egui, the grid
uses nearest sampling to keep the original line colors at fractional scales.

Six custom illustrations use the Scale2x neighbor rule above 100%.
Headless previews at 125%, 150%, 175% and 200% cover both themes. The
diagonal tests check that the palette stays intact, including dark Blocks.
Bitmap lettering, priority and collision symbols keep exact edges.

The visual tests compare 1× and 2× output for both button sizes, themes and
enabled states, including compositing partial alpha. The Grid test checks
opaque strokes at 125%, 150%, 175% and 200%. Its 2× pixels match both original
palettes exactly. See [asset sources](assets.md#higher-resolution-command-icons).
Moving a live editor between monitors and checking the system menu on Retina
remain human checks under [#27](https://github.com/vulcandth/polished-map-ng/issues/27).

## Editor controls and launcher review

- [Event dragging](https://github.com/vulcandth/polished-map-ng/issues/129) previews the
  marker until release. The event workflow regression checks a multi-cell drag,
  undo and redo against the original script.
- [Exit warnings](https://github.com/vulcandth/polished-map-ng/issues/130) allow eight
  points on each side of long labels. [Update checks](https://github.com/vulcandth/polished-map-ng/issues/131)
  sit above About. Layout tests include long version tags and both button orders.
- [Shared controls](https://github.com/vulcandth/polished-map-ng/issues/132) use
  one-point resting outlines (`#666` dark, `#aaa` light). Checkbox and text field
  corners use a one-point radius. Menu marks use the same geometry with one
  accessible target per row. Light and dark snapshots replace the obsolete FLTK
  indicator comparison. The independent slider oracle remains.
- [One GUI](https://github.com/vulcandth/polished-map-ng/issues/133) uses NG settings
  and automatic detection. Historical fixed-launcher observations below apply
  to earlier builds only. Classic and attributed document fixtures, preference
  isolation and packaging tests cover the transition. U3 remains open.

## Editor history and distribution review

The [mixed-action tests](../crates/gui/src/editor/file_workflows.rs) walk a
classic map through paint, move, resize, blocks, tiles, roof and palette changes
in both directions. They also exercise the saved dimensions baseline and
Save and Exit with single and multiple writes and a disk conflict. The
[attributed case](../crates/gui/src/editor/project_tests.rs) checks dirty flags
and replacement on Open. [Tilemap vectors](../crates/core/src/tilemap.rs)
span both axes, missing blocks, maximum dimensions and interleaved GBC bytes.
[Release fixtures](../crates/gui/src/editor/updates.rs) cover channel and CPU
selection, malformed responses, digest verification and existing files.

The light panel is #F0F0F0 with #FAFAFA fields. The dark panel is #232323
with #16161D fields. Compare the Project options snapshots in both themes.
The tests check text contrast, selection colors and separate selected and
hovered IDs. These surface changes leave project RGB data untouched.

Check the [Linux bundle](releases.md#linux-flatpak) on X11 and Wayland with a project
under home, picker, save/reopen and image clipboard. Confirm the update
chooser, cancellation and download on each target.
