# Architecture decisions

The [roadmap](roadmap.md) owns delivery status. This document records boundaries
and constraints that a change must preserve; [compatibility](compatibility.md)
owns verification evidence and [deviations](deviations.md) owns intentional differences.

## Unified application boundary

`polished-map-ng` is the only GUI on `main`. The desktop launcher and embedded
editor share the same startup path. Settings and window identity are independent
of the document format. Historical launchers live on `codex/master-review` and
`codex/plusplus-port`.

Detection separates **map encoding** (binary/ASM) from **attribute storage**
(per raw tile/per occurrence). `project::detect_map_format` uses metadata and the
selected tileset, returning evidence or a typed missing-context/conflict error.
A single [discovery path](../crates/project/src/discovery.rs) reads the nearest
supported root or an explicit override, metadata macros, filename hints and
both graphics inventories. Root markers do not select storage. A malformed
preferred asset fails without retrying another interpretation. The project
format supplies binary extensions to the chooser and guarded Save As.

[Document navigation](../crates/gui/src/editor/file_workflows.rs) keeps a single
pending action for the discard prompt. Recent files and drops provide a path,
warps may skip confirmed options, and only Exit needs to protect palette
sessions across shutdown. Consume document shortcuts in input order after
block bindings. A transition ends editor shortcut dispatch for that frame.

Open and New share [project context](../crates/gui/src/editor/map_options/context.rs)
and prepare a complete candidate before adoption. Replacing or closing a map
resets input, view and event targets together. NG retains one palette session
per storage model, including import consent for edited colors.
[Change Tileset](../crates/gui/src/editor/tileset_workflows.rs) stages graphics,
blocks, collision suggestions, roof and previews while retaining map history,
events and palette sessions. [Switching storage](../crates/gui/src/editor/tileset_workflows/switch_storage.rs)
requires explicit Save As even after switching back. It never converts
companion files or rewrites headers. Cancellation retains edits and any
existing Save As requirement.

NG accepts the combined source layouts and event catalog, with storage-
appropriate bounds and persistence. Both formats share one Options menu.
Only controls relevant to the loaded assets are enabled.

## ADR 1: Separate domain logic from platform adapters immediately

### Crate and module layout review

Keep the five crates. Core/project separation protects pure editing from I/O;
platform separation makes unsafe/native interop auditable; CLI stays usable
without a GUI or display server. A smaller file is not by itself a reason for
another crate. Font discovery/rasterization serves both GUI and headless Print
and belongs in project, outside core.

The [contributor source map](../CONTRIBUTING.md#where-to-make-a-change) routes common
changes to their owning modules. GUI `lib.rs` is a small public facade;
`editor.rs` owns private session state. Its child modules separate startup,
frame routing, views, drafts, workflows and reusable widgets. Event canvas/form
code and tile clipboard/dialog code have dedicated files. Native startup lives
with preferences. NG never imports the original editors’ settings.
The CLI separates argument grammar, command execution and JSON records.

Within [the editor](../crates/gui/src/editor), [dialog_host](../crates/gui/src/editor/dialog_host.rs)
builds native child windows and manages modal ownership. Help and Check for
Updates use the same companion window host without a modal lease. Updates
centers the outer frame using the owner's borders and title bar, correcting
for any difference measured when the child opens. Help uses a fixed offset.
Placement applies only on opening so a repaint cannot undo a user move. The embedded
fallback shares placement and minimum sizes. The host routes confirmation
and cancellation after checking for popups at the start and end of the
frame. Each form decides whether Enter is available to the default action. [Choice dialogs](../crates/gui/src/editor/choice_preview/dialog.rs)
own selection, preview layout and confirmation for Change Roof and Change
Tileset. The workflow modules validate and apply replacements.
[Palette controls](../crates/gui/src/editor/widgets/palette.rs) own color order,
names, selectors and swatch frames. [Shortcuts](../crates/gui/src/editor/shortcuts.rs)
maps digit keys to palettes. [Document adapters](../crates/gui/src/editor/documents.rs)
upload block textures for both storage models. [Active assets](../crates/gui/src/editor/documents/assets.rs)
resolve the tileset, roof and palette session. Both storage models render
proposed colors before publishing the palette and textures. Attributed previews take
[borrowed render inputs](../crates/gui/src/editor/attributed_assets.rs) from
the active document and replace only the draft component being previewed.

For a UI change, start with the [review guide](review.md). Shared command
names and bindings live in [commands](../crates/gui/src/editor/commands.rs).
Menu and toolbar clients supply presentation and availability. Input routes
retain their scope, exact-modifier rules and alternate keys.
[Fonts](../crates/gui/src/editor/fonts.rs) owns text roles and measurement.
[Widgets](../crates/gui/src/editor/widgets.rs) owns single-line fields, form labels
and control styles. [Field input](../crates/gui/src/editor/widgets/field_input.rs)
keeps typing on the correct side of a Tab transition and selects replaceable
values on keyboard focus. [Actions](../crates/gui/src/editor/widgets/actions.rs)
owns button order, layout, padding and focus. Fixed rows and columns register
buttons in visible order, keep focus attached to the action and return
responses in logical order.
The [dialog host](../crates/gui/src/editor/dialog_host.rs) handles default
and cancel keys after the focused control and any popup have had their turn. [Grid](../crates/gui/src/editor/widgets/grid.rs)
owns cell geometry and keyboard navigation. The caller decides which cells
are valid and what activation does. [Dropdowns](../crates/gui/src/editor/widgets/dropdown.rs)
share edge-to-edge rows, bounded lists and placement-aware shadows. The
[scrollbar](../crates/gui/src/editor/widgets/scrollbar.rs) owns track width,
thumb outline, line buttons and paging for all visible scroll areas. The outline
and page targets follow the visible thumb even beyond a scroll limit. Each
view supplies its logical step. Combo buttons open a popup directly so the
list has a single scroll area. Editable suggestions keep free text and focus
separate from the highlighted choice. [Collision discovery](../crates/project/src/collisions/catalog.rs)
provides project names and the default for newly added rows. Edit Block and
the clipboard share block snapshots, including occurrence attributes and
collisions. The [tile sheet](../crates/gui/src/editor/block_editor/atlas.rs)
packs the picker and preview into one nearest-neighbor texture.

[Asset discovery](../crates/project/src/asset_paths.rs) resolves each automatic
asset against the selected project directory. Documents retain the resolved
path. For palettes and event scripts beside a map, the [WSL path helper](../crates/project/src/asset_paths/wsl.rs)
can derive a relative name through either WSL share spelling. The project
still resolves and checks that name under its own root. Explicit opens and
Save As use the user's file selection.

The [directory adapter](../crates/project/src/file_io/directory.rs) holds each
destination directory through staging, publication and rollback. Unix uses
descriptor-relative operations. Windows holds directory handles that prevent
renames and checks for reparse points. The adapter accepts only a file name
for each operation within the directory.

Project `map_document` owns the map lifecycle. [File I/O](../crates/project/src/file_io.rs)
owns bounded reads, observed destinations, save previews (path, length and
digest) and single-file publication. `transaction` owns paired
staging/rollback; `error` owns shared failures and CLI error codes. Attributed
block persistence lives in `attributed/blockset`, alongside its tile, roof and
palette adapters, rather than in the module facade.

Implementation names describe storage, not upstream branches. Core/project
`attributed` owns per-occurrence attributes; shared events, map commands, codecs
and persistence remain shared. Event macro catalogs describe source syntax and
are independent of attribute storage. `plusplus` is only a compatibility import
alias in the public libraries. Existing public type/variant names, serialized
values, preference keys and provenance stay intact. The editor uses
[attribute storage](../crates/project/src/format.rs) directly for file suffixes
and tile capacity. Public format names remain available for existing clients.

Avoid a trait layer solely to hide two storage models: enum dispatch in GUI
`documents` makes the supported cases explicit. `Loaded` is the publication
boundary for a fully prepared candidate; failed open/preview/save operations
must not partially replace the current document. Feature `impl Editor` blocks
can access private parent state without exposing it to library callers.

Events use one parser and source-span serializer. The document retains the
original macro, source spans, dirty state and conflict hash. Map and
palette adapters still enforce different output extension and palette-slot
constraints, so their typed boundaries remain. Tile drafts name their actual
storage (`Classic`, `AttributedTiles`, `AttributedRoof`), not source branches.
The editor registry lists production modules separately from regression tests.

### Domain and adapter responsibilities

| Layer | Contract |
|---|---|
| Core | Validated models, commands, history and deterministic CPU pixels. No filesystem, egui, GPU or unsafe code. Validate whole command batches before mutation. |
| Project | Discovery, bounded codecs, source-span preservation, hashes and staged persistence. Public APIs are experimental until objective 4. |
| GUI / CLI | Presentation and orchestration over shared backend commands. The current CLI exposes classic map and asset workflows and shared event operations. |
| Platform / native patches | Narrow OS operations, borrowed live handles, typed failures, explicit lifetimes and target-specific features. |

Attributed occurrences own palette, bank, flips and priority; raw tiles own pixels
and independent definition flags. Do not widen classic IDs globally or reinterpret
classic palette-map bytes as occurrence attributes. Paired offsets/attributes stay
synchronized behind validated APIs. Shared raster, brush and collision operations
sit below concrete document adapters. [Tile sources](../crates/project/src/tile_sources.rs)
resolve compound graphics, keep the row offsets and prepare PNG changes for
both storage types. The classic adapter handles reserved slots and palette
maps. The attributed adapter enforces its bank limit and definition flags.

Script discovery tries project directories before the adjacent script for
both map types. Loading, reloading and CLI inspection use the same 30 macros.
The edit precondition binds the source checksum to the recognized lines and
macro names so an older list of indices cannot silently redirect a command.
[Asset preparation](../crates/gui/src/editor/map_loading.rs) stages
Open, New and cross-storage tileset changes. [Palette sessions](../crates/gui/src/editor/palette_session.rs)
resolve import decisions, warn about missing roof colors and validate the
rendered candidate before changing the active document. Only the classic
palette bank has a ninth monochrome slot. Both formats use the same selection
rules and preserve edited colors when returning to a cached session.

Core/project/GUI/CLI forbid unsafe. Platform interop isolates and documents it.
External script opening validates a regular file, preserves native path encoding
and passes arguments as data, never shell code. Windows owns its worker COM
lifetime; Linux uses `xdg-open`, macOS `open`. The Windows color chooser borrows
its palette window only for the modal call; custom colors are instance state.

## ADR 2: Geometry derived from FLTK

Use pinned source measurements, not screenshot estimates: baseline main client
800×600, menu 21, toolbar 26, toolbar buttons 24×24, master block editor 466×304.
NG opens at 896×600 to fit the single toolbar row with the host palette font.
Saved geometry takes precedence and the window can still shrink to 335×262.
The original status strip was 23 points; the reviewed NG strip is 26. Map blocks
are [32, 64, 96 or 128 points](../crates/gui/src/geometry/zoom.rs). The sidebar
uses four columns capped at 64 points each plus a scrollbar. Both surfaces
share [block painting](../crates/gui/src/editor/map_buttons.rs).
The same layout supplies the left or right sidebar and hit testing. A native
menu returns its 21 points to the editor. The command definitions in
[menus.rs](../crates/gui/src/editor/menus.rs) feed either egui or a snapshot
via [the menu presenter](../crates/gui/src/editor/menu_popup/presenter.rs).
The [AppKit adapter](../crates/platform/src/app_menu.rs) owns the target and
queues actions for validation on the next editor frame. The View item uses
AppKit's standard `toggleFullScreen:` selector on that same target so the
system recognizes it and the editor retains the modal and focus guards.
Platform callbacks never take a mutable editor reference.
Take event margins from `map-buttons.h`. Measure text, apply DPI once and snap
physical edges; keep independent geometry/hit-test fixtures.

Desktop forms use immediate native viewports with client origin (0,0). Native
chrome supplies titles. Initial centering accounts for child decoration; Wayland
placement belongs to its compositor. Reopening recenters, ordinary repaint does
not undo a user's move. Embedded egui fallbacks support deterministic tests.

Eframe registers weak references to renderer-owned winit windows. Egui-winit
validates modal ownership and takes scoped live-window leases; it restores input
before releasing children. No native call holds egui's data lock or uses cached
raw handles after replacement. Windows ownership, AppKit child ordering, X11
transient/modal hints and Wayland parent/xdg-dialog hints preserve this model.

The complete form callback runs in its viewport, including post-render keys and
clipboard shortcuts. Close means Cancel; active modals guard parent commands,
Help and root close. Nested errors retain the inactive draft. Exit targets ROOT.
Help alone is nonmodal, resizable and transient. Its viewer consumes generated
static blocks from the pinned help literals, not arbitrary HTML; external links
open only on activation. See [asset provenance](assets.md#branch-specific-help-documentation).

## ADR 3: Deterministic CPU pixel source

Core rasterizes pixels; eframe/wgpu displays nearest-neighbor textures. Visible
regions and dirty caches avoid full-map work each frame. Headless exports share
the same rendering. The Print compositor receives validated text coverage masks
and separate layout/ink offsets from the font adapter; font choice and outlines
remain outside core. Each distinct font/text pair is rasterized once per image.

`PrintFonts` uses Fontique, Skrifa and Vello CPU, preserving collection indices
and variable-axis coordinates. Explicit font bytes bypass system discovery.
Bounds include 32 MiB per font, 4,096 outline elements and 128×64 ink masks.
GUI Print captures document data and startup font faces, then renders/encodes on
a worker. UI-thread clipboard publication follows completion. Native metrics and
rasterization are not established by CPU reference comparisons alone.

`PngExportTarget` records the chosen path and streamed content hash. The GUI
requires overwrite consent, including a separately confirmed path when adding
`.png` changes the destination. Encoding stages beside the target and rechecks
the hash before installation. CLI exports use atomic no-clobber installation.
Existing-file replacement retains a narrow check/rename race; it is not an OS
compare-and-swap. Clipboard handoff is not proof of delivery to another app.

## ADR 4: Fail safely without pretending to have upstream parity

Validate before mutation, retain observed hashes, stage writes before replacement
and mark each domain clean only after success. Block/collision pairs and compound
tileset outputs stage a manifest plus before/after bytes, preflight all hashes and
attempt rollback on failure. Keep recovery data when rollback cannot safely finish.
These are individual replacements, not atomic publication across files. Automatic
journal discovery/replay remains objective 4.

Main Save processes tileset, roof, blockset, events and map in order. Failure or a
canceled destination stops the sequence; earlier successful domains remain saved.
ASM imports require binary Save As. Changed collision/event/palette-map rows retain
unrelated source, comments and line endings; ambiguous rewrites fail preflight.

Tileset and roof drafts have independent dirty state and guarded output plans.
Palette colors have a separate edited flag and explicit export: map Save/close
does not implicitly save them. Imports resolve ordered per-file consent before
adopting a new map. Required failures retain the old map; optional roof-color or
event failures warn without partially publishing that optional data.

GUI resize validates map and loaded events together in memory. Separate CLI map
resize and event translation do not imply a multi-document transaction. Dimension
constants remain caller-owned. Map WRAM capacity is a post-save warning, not a
mutation of engine limits. See [deviations](deviations.md) for specific safety changes.

## Native external-file-drop integration gate

The pinned registry window stack lacks the complete position/lifetime events
required by the source's workspace-only drop policy. Local patches retain the
transfer identity, viewport, ordered native paths and final position. The GUI
consumes only complete positioned transfers, never ordinary cached pointer state.
It opens the first path through guarded Open and ignores non-workspace/modal
locations. Internal asset dragging is independent.

Windows uses the by-value OLE drop point; macOS converts the dragging location
through its content view; X11 retains the matching position until selection/INCR
completion; Wayland uses the offer's surface-local position. Convert to egui
points once using native scale × egui zoom. Unix URI decoding preserves path bytes
and rejects remote/non-file URLs, malformed escapes and NULs.

Limits: 4 MiB, 4,096 paths, 16 queued transfers per viewport; Wayland allows 16
receives per seat, bounded nonblocking dispatch and a ten-second timeout. Pending
completed offers survive later hover leave/enter and cancel on seat/window
teardown. Clipboard offers are separately owned. See [transfer deviations](deviations.md#external-transfer-bounds-and-ole-correctness),
[vendor maintenance](../vendor/README.md) and [native evidence](compatibility.md#native-adapter-evidence).
Real file-manager, cancellation, clipboard coexistence and mixed-DPI acceptance
remain human checks.

## Native window-opacity boundary

`set_window_opacity` accepts borrowed window handles and a two-value enum. GUI
requests are queued once, with accepted state separate from saved intent; failure
reports an error without frame-by-frame retries. Windows uses layered-window
alpha, X11 a locked live display and native-long format-32 property buffer, and
macOS main-thread NSWindow alpha. Core/project pixels are unchanged.

Wayland uses alpha-modifier on the existing connection, including all five
subsurfaces of the adapted SCTK fallback frame. Resources are destroyed before
their surfaces and rebuilt with frames. Missing support, unavailable client
frames, visible compositor-owned decoration or optional Adwaita frames return
capability errors. Acquiring an unsupported frame restores opaque state and
notifies the GUI. Protocol acceptance cannot prove compositor pixel output.

## Standard Wayland image clipboard

The patched Smithay adapter transfers PNG/BMP through standard
`wl_data_device_manager` on the GUI connection. Prefer PNG; malformed preferred
data errors instead of falling back. Each viewport has a queued request and
matching acknowledgment; closing a draft cancels pending work, while completed
copies belong to the root. Print keeps its focused native dialog alive until
bounded publication completes. Text/images share the retained selection offer;
file-drop offers remain independent.

Workers own seat serials, immutable source payloads and nonblocking pipes. Limits:
64 MiB encoded, 8,192 pixels per axis, 16 Mi decoded pixels, 16 outstanding
requests/sources/transfers, four codec workers and ten-second pipe deadlines.
Dispatch advances at most 256 KiB per transfer. Teardown and failures release
resources; stale replies cannot alter later drafts. The
[protocol probe](../tools/wayland_clipboard_probe.py) uses real sockets/descriptors;
[desktop evidence](compatibility.md#wayland-checks-and-unresolved-limits) records
its distinct limits.

## Branch policy

New work and normal CI target `main`. `codex/master-review` and
`codex/plusplus-port` retain the historical launchers.
Promotion commit `4f595496f1ce7001e9dff528e413ff79c7782f4e` preserved both
ancestries without a force push. Manual packaging builds NG and the CLI.

## Paletteswap preview after the initial release

Deferred under I3. Before implementation, define supported declarations,
rectangle coordinates/overlap order, palette/time-of-day interactions and behavior
for unsupported script expressions. Map and Print must agree without rewriting
project scripts; verify selected semantics against project/reference outputs.

## Editor action history

[History](../crates/gui/src/editor/history.rs) orders committed actions from
the toolbar, menu and keyboard. Pixel edits use the core map stacks. Resize
swaps dimensions and stacks together while the live saved baseline stays in
the core model. Other actions own reversible checkpoints of the affected
model, taken only at commit. Graphics rebuild before publication. File
replacement and save boundaries prevent stale document hashes from being
restored. See [undo coverage](usage.md#undo-save-and-exit).

## Styling and command discovery

**Retain the shared Light and Dark controls.** [Theme detection](../crates/gui/src/editor/startup_theme.rs)
provides a first-run default. Saved preferences and explicit changes win.
[Widget styles](../crates/gui/src/editor/widgets.rs), [font roles](../crates/gui/src/editor/fonts.rs)
and [menu marks](../crates/gui/src/editor/menu_popup/marks.rs) also control
text measurement, hit targets, focus and contrast. A different palette alone
cannot fix a lost outline in a nested menu. Check actual ink in both schemes,
keyboard navigation, AccessKit state and high DPI before replacing a control.

The [theme assessment](https://github.com/vulcandth/polished-map-ng/issues/37)
compared these versions against egui 0.37.0. No new dependencies were added.

| Candidate | Compatibility and trade-off |
| --- | --- |
| [native-theme-egui 0.8.1](https://docs.rs/native-theme-egui/0.8.1/native_theme_egui/) and [companion widgets](https://crates.io/crates/native-theme-egui-widgets/0.8.1) | This release targets egui 0.37. The [0.8.2 connector](https://crates.io/crates/native-theme-egui/0.8.2) targets 0.38. An exact pin, the theme model and font parser, plus review of default fonts and icons, would be needed. The connectors offer MIT, Apache-2.0 or 0BSD. The [base crate](https://github.com/tiborgats/native-theme#license) also requires Apache-2.0 notices. Useful for system themes if that scope changes. |
| [egui_native_look 0.2.0](https://github.com/MojzisekJan/egui_native_look) | Supports 0.37 and owns interaction and accessibility as well as painting. Replacing widgets means retesting keyboard, gestures and native styles across hosts. Its MIT-0 license would need review under the current allowlists. |
| [egui-macview 0.6.11](https://crates.io/crates/egui-macview/0.6.11) | Supports 0.37, uses existing serde dependencies and offers MIT or Apache-2.0. Its [AppKit-style controls](https://github.com/oversluizen/egui-macview) would introduce a separate layout and interaction model for forms. |

These are manifest and design comparisons. No runtime accessibility or
performance claim follows from a crate's feature list. Additional themes
remain a separate [proposal](https://github.com/vulcandth/polished-map-ng/issues/36).

**Keep command search as a future option.** The [menu definitions](../crates/gui/src/editor/menu_popup/specs.rs)
at the [assessment revision](https://github.com/vulcandth/polished-map-ng/tree/dde23cc)
contain 80 fixed actions and choices across eight menus and three fixed
submenus, excluding Open Recent. A search for “roof” could usefully distinguish
changing a roof, editing its tiles and loading colors. First check whether
testers can find those commands through the existing menus and shortcuts.

If repeated discovery failures warrant [command search](https://github.com/vulcandth/polished-map-ng/issues/67),
reuse the [menu visitor](../crates/gui/src/editor/menu_popup/presenter.rs) and
revalidate availability at activation. Show the full menu path, current
shortcut and checked state. Keep unavailable actions disabled. Test selection,
Escape, focus restoration, text entry, modals and both storage formats. Avoid
a second command registry or a shortcut that displaces an existing binding.

## Deferred proposals

The complete feature wishlist belongs to [I1–I3](roadmap.md#5-improvement-and-refactoring--not-started).
Two proposals need more than a UI toggle:

- NPC previews need project sprite/constants resolution and a whitelist of known
  movement conventions, retaining generic markers for unsupported/custom data.
- External popup windows need a compatible winit/egui integration plus ownership,
  focus, grabs and dismissal on all backends. The popup API from
  [winit PR 4543](https://github.com/rust-windowing/winit/pull/4543) is not compatible
  with the pinned 0.30 adapter; bounded in-window dropdowns remain the current design.

Neither proposal resumes general deferred appearance matching.
