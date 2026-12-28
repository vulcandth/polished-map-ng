# Copyright and provenance

Polished Map NG is a derivative Rust port of Polished Map by Rangi42/Rangi
and contributors: <https://github.com/Rangi42/polished-map>.
The original application identifies Copyright © 2021 Rangi. Original notices
are retained; see `upstream.lock.toml` for exact reference revisions.

Rust adaptations and new implementation: Copyright © 2026 Polished Map NG
contributors. Code is distributed under LGPL-3.0-only. See `LICENSE.md` and
`LICENSES/GPL-3.0.txt` for the complete applicable license texts.

This port changes implementation language, ownership, validation, architecture,
and UI toolkit. Individual modules identify upstream algorithm sources.
The Windows resource build adapts upstream `ide/polished-map.rc` to embed the
maintainer-selected multi-resolution application ICO in the NG desktop executable; native window
selection uses winit. Artwork attribution and provenance remain separately
recorded in `docs/assets.md` and the artwork notices.

The compressed-graphics reference harness extracts unchanged master
`tiled-image.cpp` LZ/2bpp loader functions and constants, relevant header
declarations and `utils.cpp::file_size`, under LGPL-3.0-only. Generated source
and per-snippet hashes stay in ignored scratch storage; the checked-in driver
and synthetic corpus document these sources without distributing game graphics.

The assembly/CHR reference harness extracts unchanged `Parsed_Asm`, its numeric
parser, `utils.cpp` macro/comment/whitespace helpers and `Tiled_Image` assembly
loading/bitplane conversion, under LGPL-3.0-only. Generated snippet hashes retain
source attribution; its only file adapter uses standard streams for synthetic
ASCII paths. Empty-image acceptance follows the original 2bpp/CHR loaders; the
Rust parser deliberately reports malformed operands instead of substituting bytes.

Binary-map metadata discovery adapts master `Map_Options_Dialog` guess methods,
`Config` path selection, `Map_Attributes` and `utils.cpp` string helpers under
LGPL-3.0-only. The reference harness compiles unchanged snippets with inert widget
storage and standard streams for synthetic ASCII paths. Generated source and
snippet hashes remain in ignored storage; no project/game assets are distributed.
The unified source adapters combine both pinned Config layouts and master CHR
imports with the appropriate storage model, sharing bounded codecs and guarded
PNG persistence. The fixed parity adapters keep their original source rules.

Middle-click defaults adapt master `widgets.cpp::Default_Spinner`,
`Default_Hex_Spinner` and `Default_Slider`, and the control default-capture calls
in `option-dialogs`, `block-window` and `palette-window`, under LGPL-3.0-only.
The Rust adapter keeps capture with the editing session and abandons interrupted
gestures; palette channel/hex/chooser edits retain the selected swatch baseline.

Integer input and Event Options adapt master `hex-spinner.cpp` and
`option-dialogs.cpp` under LGPL-3.0-only. Decimal input, repeat timing and field
measurement also adapt FLTK 1.4.5 `Fl_Spinner.cxx`, `Fl_Repeat_Button.cxx`,
`Fl_Button.cxx`, `Fl_Input.cxx`, `Fl_Input_.cxx` and `fl_draw.cxx`, Copyright 1998-2024 Bill
Spitzak and others, under the retained FLTK license/version-selection terms
below and in `LICENSES/FLTK.txt`. The Rust implementation uses egui for text
editing and drawing; numeric limits and interrupted gestures are checked.

Palette slider interaction adapts master `widgets.cpp::Default_Slider` and
FLTK 1.4.5 `Fl_Slider.cxx`/`Fl_Valuator.cxx` under the retained FLTK terms above.
Rounded rail/handle drawing follows egui 0.37 `widgets/slider_core.rs`, under
MIT OR Apache-2.0; original dependency copyrights and license texts are retained
in `vendor/NOTICE.md`. The shared dropdown button adapts the button layout
from egui 0.37 `containers/combo_box.rs` under the same terms.
Reference tools compile unchanged pinned input functions
in ignored scratch storage; they do not redistribute OS fonts.

The asset-path reference harness extracts unchanged master `Config` graphics,
block, collision, palette, roof, event and constants-path functions, plus
`remove_suffix`, `before_suffix` and `after_suffix`, under LGPL-3.0-only. Its
standard-filesystem adapter uses synthetic readable ASCII fixtures; generated
source and snippet hashes remain in ignored storage.

PNG decoding adapts master `Tiled_Image::read_png_graphics`, `Color::mono_hue`,
FLTK 1.4.5 `Fl_PNG_Image::load_png_`, `Fl_RGB_Image::desaturate` and
`Fl_WinAPI_System_Driver::png_extra_rgba_processing`. FLTK attribution, license
and version-selection terms are retained below and in `LICENSES/FLTK.txt`.
The comparison harness compiles unchanged functions and the pinned checkout's
bundled libpng 1.6.44/zlib 1.3.1 only in ignored scratch storage, preserving
their source copyright/license notices and recording each file's hash. Those
libraries are reference tools, not new product dependencies or bundled assets.
The product decoder uses the existing Rust `png` dependency under its own terms.

Oversized map prefix loading and its acknowledgment warning adapt master
`Map::{read_blocks,read_asm_blocks}`, `Main_Window::{open_map,save_map}` and
`Modal_Dialog`, under LGPL-3.0-only. Structured load reports and whole-source
conflict hashes are additions; strict library opening remains available.

Map-size selection adapts master `Map_Options_Dialog::{add_valid_sizes,
add_map_size,guess_map_size}` and `valid_size`, under LGPL-3.0-only. The reference
harness compiles unchanged selection methods with inert dropdown storage;
generated source and snippet hashes remain in ignored scratch storage.

Open/New asset choice construction and selection adapt master
`Map_Options_Dialog::{limit_blk_options,add_tileset,add_roof,guess_tileset_names}`
under LGPL-3.0-only. Filename ordering adapts FLTK 1.4.5 `numericsort.c`,
Copyright 1998-2018 Bill Spitzak and others, under the retained FLTK terms below.
The reference harness extracts unchanged numeric comparison and UTF-8 decoding
functions, recording snippet hashes; generated source stays in ignored storage.

Open/New client geometry and modal actions adapt master
`Option_Dialog::{refresh,initialize}` and `Map_Options_Dialog::refresh_content`
under LGPL-3.0-only. Outside-label positioning follows FLTK 1.4.5
`Fl_Group::draw_outside_label` under the retained FLTK terms. NG keeps its
project overrides outside the source client rectangle.

Installed GUI font preferences adapt master `themes.cpp::use_native_fonts`;
Consolas-specific text sizes adapt `ruler.cpp` and `event.cpp`, under
LGPL-3.0-only. Backend default names follow pinned FLTK 1.4.5's GDI, Quartz and
Xlib/Xft font tables under the retained FLTK terms below. Fontique discovers local
faces; no native font files are redistributed. Bundled fallback fonts retain
their separate licenses even when used through these font-role aliases.

The complete toolbar order, control extents, grouping and availability rules
adapt master `Main_Window::{initialize,update_active_controls}` and
`widgets.cpp::Toolbar::draw`, under LGPL-3.0-only. All toolbar positions now use their pinned upstream artwork; attribution
bases are recorded in the per-file inventory and icon notice.

The five status fields, fixed measurement samples and hover formatting adapt
master `Main_Window::{initialize,update_status,update_event_cursor}`. Their
Greybird/Dark frames and separators adapt `themes.cpp`; label insets follow
FLTK 1.4.5 `fl_labeltype.cxx` under the retained FLTK terms described below.

Sidebar press/release selection and block-editor entry adapt master
`Metatile_Button::handle` in `map-buttons.cpp` and
`Main_Window::select_metatile_cb` in `main-window.cpp`, under LGPL-3.0-only.
Parent middle-button interception, integer anchored panning, scroll limits and
correlated ruler updates adapt `widgets.cpp::Workspace::{handle,scroll_to}` and
`Main_Window::update_layout`, under LGPL-3.0-only. Transient capture cancellation
and egui viewport sizing are Rust integration code.
Initial Open/New positioning adapts the integer scrollbar/margin formula in
`Main_Window::open_map`, under LGPL-3.0-only. Applying it only after successful
staged document publication preserves the port's failure-atomic opening boundary.
Numeric block assignment, selection reveal and digit badges adapt
`Main_Window::{handle_hotkey,select_metatile,force_add_sub_metatiles,close_cb}`,
`Metatile_Button::draw` and `utils.cpp::draw_outlined_text`. Map picking adapts
`Block::handle` and `Main_Window::change_block_cb`, including press-time selection.

Event handling adapts master `event.cpp`, `map-events.cpp`, event path discovery
in `config.cpp`, and resize/drag coordinate rules in `main-window.cpp`/`map.h`.
The reference harness extracts original event functions and metadata unchanged,
with generated source/provenance kept outside distributed assets. Assembly byte
preservation and input validation changes are recorded in `docs/deviations.md`.
Event marker backgrounds reconstruct the flat fill and one-pixel border from
the LGPL source's embedded texture data using rectangles and RGB/alpha constants;
no original texture PNG payloads are distributed. Normal-size warp digits adapt
the embedded `warp_digits_png_buffer` added by Rangi in commit
8f457b682f35388bb143cfd7c36fc6c109b30898 (2022-03-28), under the repository's
LGPL-3.0 license. Decoded pixel patterns are stored as row masks; original
attribution and LGPL-3.0-only terms remain. See `docs/assets.md` for hashes,
history, verification and the separate attribution records for toolbar icons.
External script dispatch and known Windows editor line arguments adapt
`Main_Window::view_event_script` in master `main-window.cpp`; native calls,
worker lifetime, validation and error reporting are Rust implementations.
The Help window adapts `help-window.cpp` and `widgets.cpp::HTML_View`. Its
bundled original documentation is Copyright © 2021 Rangi under LGPL-3.0-only;
see `crates/gui/assets/help/NOTICE.md` for the immutable source, reproducible
Windows/Unix reference conversion and preserved upstream attribution. The
displayed `ng-help.html`/`ng.json` manual preserves the original structure and prose,
merging attributed controls and targeted correctness/branding edits for current NG
behavior, including obsolete installer/product claims; Copyright © 2026
vulcandth and Polished Map NG contributors, LGPL-3.0-only.
About adapts `Main_Window::initialize/about_cb`, `Modal_Dialog::refresh` and
the platform sizes in `themes.h`. Its text distinguishes NG's own identity from
the retained Rangi/Fugue notices. The maintainer-selected application artwork has
separate provenance in `crates/gui/assets/application/NOTICE.md`; preserved original
artwork retains the notices in `crates/gui/assets/artwork/NOTICE.md`.
The shared error/warning/success message layout also adapts `Modal_Dialog::refresh`
and the 280/700 width range in `Main_Window::initialize`. Enter follows
`Default_Button`; Escape follows FLTK's modal-window cancel dispatch. Shield
image slots retain their geometry, but the unverified shield images are not bundled.
Root-window titles and Print filename suggestions adapt
`Main_Window::{open_map,save_as_cb,close_cb}` and `NEW_MAP_NAME` under LGPL-3.0-only,
retaining a separate NG development identity and successful-save publication.
The initial Theme submenu adapts `Main_Window::initialize`, `greybird_theme_cb`
and `dark_theme_cb`, retaining the source radio behavior under LGPL-3.0-only.
Popup panel borders adapt the Greybird/Dark panel functions in `themes.cpp`;
divider drawing and gray-ramp colors adapt FLTK 1.4.5 `Fl_Menu.cxx`,
`Fl_get_system_colors.cxx` and `Enumerations.H`, under the retained FLTK terms.
Popup sizing adapts the pinned master's menu labels/flags and FLTK 1.4.5
`Fl_Menu.cxx` measurement/drawing calculations. Polished Map NG is based in part
on the work of the FLTK project (<https://www.fltk.org>), Copyright 1998-2024
Bill Spitzak and others. The original FLTK license and exceptions are retained
in `LICENSES/FLTK.txt`; the Rust adaptation follows LGPL-3.0 under its
version-selection provision. Menu text retains the color average
and CIELAB contrast logic. The new passive menu marks follow egui 0.37's
`Checkbox` and `RadioButton` geometry (MIT OR Apache-2.0, see dependency
notices), with input and accessibility handled by the entire menu row.
Whole-window transparency adapts master `Main_Window::apply_transparency`,
its F10/menu callback and startup/exit preference handling under LGPL-3.0-only.
The native Rust boundary preserves the Win32/X11 alpha encodings and uses
NSWindow's equivalent on macOS; checked errors and LP64-safe Xlib storage are
port corrections. Wayland integration remains incomplete.
The unchanged Noto Sans Symbols 2 font is Copyright 2022 The Noto Project
Authors and remains OFL-1.1. Its separate family supplies Mac menu modifiers;
see `crates/gui/assets/fonts/NOTICE.md` and the full copyright/license in
`LICENSES/egui-fonts/NotoSansSymbols2-OFL.txt`.
Event cursor and Game Boy guide placement/borders adapt `map-buttons.cpp`,
`map.cpp`, `main-window.cpp` and `gameboy-screen.cpp`. The guide's uniformly
colored source image is represented by a rectangle and its RGBA constant;
the original image bytes are not distributed.
Map ruler rectangles, tick/label placement, coordinate limits and paired
highlighting adapt master `ruler.cpp`, `main-window.cpp` and `map.h`.
Zoom offset scaling and sidebar resets adapt `Main_Window::update_zoom/update_layout`.
Recent-file ordering, labels and open/save lifecycle adapt
`Main_Window::store_recent_map/update_recent_maps/open_recent`; native path
serialization and validation are Rust implementations.
Block-ID overlays and decimal/hexadecimal hover formats adapt master
`map-buttons.cpp`, `Main_Window::update_status/update_event_cursor` and
`utils.cpp::draw_outlined_text`. Native font selection/weight remains unfinished.
CPU Print composition adapts `Main_Window::print_map`, `Block::print`,
`Event::print` and `draw_outlined_text`, with font coverage supplied separately.
Its differential harness compiles those functions unchanged, plus the original
warp-label placement and event metadata, in ignored scratch storage. The harness
uses extracted event/priority/warp images solely as test inputs; it does not
distribute additional assets or native fonts.
The Print Options layout and preference/cancellation semantics adapt
`Print_Options_Dialog` in `option-dialogs.cpp` and `Main_Window::print_cb`.
Worker dispatch, observed PNG replacement and clipboard handoff are Rust
implementations; native frame/font/clipboard fidelity remains under verification.
Priority zigzag artwork by Rangi originates in Polished Map++ commit
`d090450b5649b5cfcc7645884d44f6414c3f0a96`, ported to master with the toolbar
icon in `0a627967a3ff6e68ca062aef69184065e16a4efe`. The three source PNG patterns
are represented as periodic RGBA masks under LGPL-3.0-only; source PNG payloads
are not distributed. Drawing adapts `Tile::draw_with_priority` and
`Metatileset::draw_metatile`. See `docs/assets.md` for source hashes and pixel checks.
Map/sidebar grids and shared map/event/editor selection rings adapt
`map-buttons.cpp::draw_map_button/draw_selection_border`. The portable grid colors
come from the Greybird and Dark inactive colors in master `themes.cpp`.

Save-success messages, domain order and the collision-blockset `meta128` warning
adapt master `main-window.cpp::{save_cb,save_map,save_metatileset,save_tileset,
save_roof,save_event_script,export_palettes}` and `preferences.cpp`. The Rust
continuation state machine retains NG's staged-write and conflict protections.

Read-only legacy preference migration adapts master `preferences.cpp`,
`main.cpp` and `Main_Window` construction/exit settings, under LGPL-3.0-only.
Its parser and path precedence adapt pinned FLTK 1.4.5 `Fl_Preferences.cxx`,
`Fl_Unix_System_Driver.cxx`, `Fl_cocoa.mm` and `Fl_WinAPI_System_Driver.cxx`,
Copyright 1998-2024 Bill Spitzak and others, under the retained FLTK license and
version-selection terms above. No original preference files are distributed.

## Assets and fixtures

No project game graphics, example maps or native font files are redistributed.
Tests create synthetic data. Forty-one original toolbar/editor icon images are
included with unchanged XPM sources, decoded RGBA pixels and provenance hashes.
Some adapt **Fugue Icons**, copyright © 2013 Yusuke Kamiyamane, under **CC BY 3.0**:
<https://p.yusukekamiyamane.com/> and <https://creativecommons.org/licenses/by/3.0/>.
Polished Map simplified/recolored that artwork; its adaptations remain attributed
to Rangi/Polished Map under LGPL-3.0-only. NG preserves source pixels, converts
storage and generates disabled appearances. Matching commands use the original
shadowless Fugue 3.5.6 PNGs at standard density, including both Zoom In and
Zoom Out. Higher-resolution variants use
[Chris Billington’s Fugue 2× artwork](https://github.com/chrisjbillington/fugue-2x-icons/tree/17d919241568d93c506dcbadcd36551a95798ec8)
under the same CC BY 3.0 terms. NG composes folder overlays and restores
the two Grid palettes. Sylvie (Rangi42) supplied the blue ± adaptation of
Fugue’s plus symbol for Resize Blockset at both densities. NG doubles selected Polished Map illustrations
using neighboring source colors for diagonal edges. See the [icon notice](crates/gui/assets/icons/NOTICE.md). The original asset terms are not
replaced by this code license. See `crates/gui/assets/icons/NOTICE.md`,
`docs/assets.md` and `LICENSES/CC-BY-3.0.txt`, also applicable to icon-containing
GUI snapshots. Additional original message/application images and the Windows
ICO retain upstream attribution in `crates/gui/assets/artwork/NOTICE.md` and
`docs/artwork-inventory.json`. The upstream UI artwork includes images of
unresolved origin. Attribution does not establish or replace independent
underlying third-party rights. Reference checkouts are not shipped.

Rust dependencies retain their own licenses. Dependency notices must accompany
binary releases. This notice does not relicense third-party assets.

The native transfer, image-copy acknowledgment, opacity, modal and geometry-tracking implementations include modified winit 0.30.13
(Apache-2.0), egui-winit 0.37.0 and eframe 0.37.0 (MIT OR Apache-2.0) source. Original archive
checksums, modifications and full license texts are retained under `vendor/`;
see [vendor/NOTICE.md](vendor/NOTICE.md). Include those patched sources and
notices with corresponding binary/source distributions.
The Wayland client frame adapts Smithay client toolkit 0.19.2's fallback frame,
copyright (c) 2018 Victor Berger, under MIT. Its complete license, source hashes
and modification patch are retained in `vendor/licenses/SCTK-MIT.txt`,
`vendor/adaptations.json` and `vendor/patches/`; these accompany distributions too.
Print font enumeration uses Fontique, and CPU outline processing/rasterization
uses Skrifa and Vello CPU, under their retained MIT/Apache-2.0 terms. Installed
OS fonts are read locally and are not included in project assets or releases.
Explicit caller-supplied font data remains subject to its own license. Existing
epaint_default_fonts faces are reused only as test inputs for this adapter.
Variable-instance tests add minimal synthetic fvar/gvar tables to the already
licensed Hack face in memory, with controlled outline/advance deltas. No modified
font file is bundled or written; Hack's original dependency notices remain.

egui's default fonts include Ubuntu Light, Hack, Noto Emoji, emoji-icon-font,
and egui icons. They remain under their respective Ubuntu Font Licence, SIL OFL,
MIT, and component notices, copied from epaint_default_fonts 0.37.0 into
`LICENSES/egui-fonts/`. The Ubuntu Font Licence permits embedding with its
notice and original license retained. These fonts are not relicensed as LGPL.

Windows image clipboard support includes clipboard-win 5.4.3 and error-code
3.4.0 by Douman, under the Boost Software License 1.0. Its complete text is
retained in `LICENSES/BSL-1.0.txt`. These dependencies retain their own license;
see `docs/dependencies.md` for the scoped review and release requirements.

Menu mnemonic routing adapts master Main_Window::initialize and FLTK 1.4.5
Fl_Menu.cxx's deepest-menu-first search. macOS legacy home discovery adapts
FLTK Fl_cocoa.mm::getUserPreferencesDirectory, using caller-owned bounded passwd
storage. The existing upstream/FLTK notices and separate FLTK license apply.
Development distributions include matching dependency source and notices plus
rebuild/relink instructions; see docs/releases.md and docs/rebuild.md.

Plusplus attribute block editing adapts `tile.cpp`, `block-window.cpp`,
`metatileset.cpp` and `config.cpp` at the pinned plusplus revision under
LGPL-3.0-only. The differential harness compiles unchanged tile method bodies
and the block placement callback with synthetic widget values. Generated code
and snippet hashes stay in ignored scratch storage. The Rust implementation
reuses the existing collision codec and guarded multi-file persistence; no
Polished Crystal fixture assets are distributed.

Plusplus raw graphics editing/rendering adapts `deep-tile.cpp`,
`tileset-window.cpp`, `metatileset.cpp`, `tileset.cpp`, `image.cpp` and
`tiled-image.cpp` under LGPL-3.0-only. Pixel edits, RGB conversion and map/Print
composition are shared with master. The extended oracle compiles the original
metatile draw routine with synthetic RGB buffers and an image-stride recorder;
it does not import game pixels or emulate native driver rasterization.

Plusplus project graphics/roof adapters derive compound ordering, discovery and
PNG destination rules from pinned `config.cpp`, `utils.cpp`, `tileset.cpp` and
`image.cpp`, under LGPL-3.0-only. Roof commands reuse the existing pixel editor
and persistence through a profile-specific adapter; project/game inputs and
rendered acceptance images remain untracked temporary fixtures.

Unified detection and shared asset resolution adapt the pinned master/plusplus
`config.cpp` path precedence and `option-dialogs.cpp` metadata conventions under
LGPL-3.0-only. Detection evidence and storage/encoding separation are NG additions;
no project/game graphics are incorporated or redistributed by these tests.

Plusplus map discovery/lifecycle and palette sessions adapt pinned `config.cpp`,
`option-dialogs.cpp`, `map.cpp`, `main-window.cpp` and `colors.cpp`, under
LGPL-3.0-only. They reuse the master map/history, RGB editing, palette import
continuations and guarded persistence. Source-reference harnesses compile
unchanged metadata and palette function bodies with synthetic storage/input;
the palette export harness records the corrected six-label table separately.

Plusplus event catalogs, source parsing, coordinate formatting and warp handling
adapt `map-events.cpp`, `event.cpp`, `config.cpp` and `main-window.cpp` at the pinned
revision, under LGPL-3.0-only. The common event model, source-span persistence and
Print compositor are reused. Differential harnesses retain original function
bodies and catalog data; Latin-1 marker bytes are reported numerically for valid
UTF-8 test output. NG uses the intended Unicode punctuation in its font adapters.
The unified event entry points combine those catalogs while retaining master
map-warp/script-command disambiguation and the shared source-span serializer.

The shared GUI document/renderer boundary adapts the pinned master and plusplus
`Main_Window` map/event lifecycle, Save As, warp and Print filename behavior under
LGPL-3.0-only. It reuses map/event controls and native adapters with explicit
format-specific persistence/rendering. Integration tests use synthetic pixels,
palettes and scripts; no external project artwork is added.

Plusplus GUI asset-session loading, palette controls and save dispatch adapt
`Main_Window::{open_map,save_tileset,save_roof,save_metatileset}` and
`palette-window.cpp` at the pinned plusplus revision, under LGPL-3.0-only.
The master controls, palette import prompts, texture cache and save feedback
are shared. Polished Crystal integration tests operate on ignored fixtures and
temporary outputs; those project/game assets are not distributed.

The shared block GUI and plusplus occurrence controls adapt pinned
`block-window.cpp`, `map-buttons.cpp` and `Main_Window` clipboard/resize callbacks,
under LGPL-3.0-only. Existing modal, collision, sidebar and save workflows are
reused; tile occurrence rendering is shared with the CPU map compositor.

The shared tile/roof GUI adapts pinned master and plusplus `tileset-window.cpp`,
`roof-window.cpp` and `map-buttons.cpp`, under LGPL-3.0-only. Separate asset drafts
reuse pixel editing, clipboard handling, modal hosting and guarded persistence;
source geometry is retained without porting FLTK painting. Real-project tests
edit temporary copies and do not distribute project graphics.

Plusplus asset switching and tile-mode menu controls adapt pinned
`Main_Window::{change_tileset_cb,change_roof_cb,read_metatile_data,
allow_512_tiles_cb,arrange_0_before_1_cb,update_512_tile_controls}` and
`option-dialogs.cpp`, under LGPL-3.0-only. Master selector geometry, dirty guards,
keyboard routing and staged preview construction are reused with explicit
plusplus discovery and asset documents.

The separate plusplus launcher, settings defaults/migration and Help/About
identity adapt pinned plusplus `main.cpp`, `version.h`, `preferences.cpp` and
`Main_Window` initialization/exit behavior, under LGPL-3.0-only. They reuse
master's native startup, validated settings codec and read-only FLTK parser.
Original plusplus `res/help.html` and generated platform-specific documents
retain their source bytes, provenance and copyright in
`crates/gui/assets/help/NOTICE.md`; the shared converter/viewer adapts both
branches without distributing external linked content or game graphics.

Plusplus's expanded block/raw-tile list panning adapts `widgets.cpp::Workspace`
and the list setup in `block-window.cpp`/`tileset-window.cpp` at the pinned
plusplus revision, under LGPL-3.0-only. It reuses the existing gesture adapter
and source frame calculations without introducing FLTK widget painting.

Linux clipboard image interoperability uses a narrowly patched arboard 3.7.0,
under its original MIT OR Apache-2.0 terms. The patch accepts FLTK's BMP offers
while preserving PNG preference. Original licenses, immutable archive hashes
and complete patch records are retained in [vendor notices](vendor/NOTICE.md).

Standard Wayland image clipboard transport adapts smithay-clipboard 0.7.3 under
MIT, with asynchronous PNG/BMP dispatch in the MIT OR Apache-2.0 egui-winit
adapter. Original licenses, archive hashes and modification patches accompany
these sources in [vendor notices](vendor/NOTICE.md). The Rust editor changes
remain LGPL-3.0-only; native test probes contain generated images only.

Ordered tile/roof pixel input adapts pinned master/plusplus
`map-buttons.cpp::Pixel_Button::handle` and the corresponding editor callbacks,
under LGPL-3.0-only. Native dialog hit-layer registration uses egui's public
API; no upstream egui code or additional artwork is copied by this change.

Ordered internal asset transfers adapt pinned master/plusplus `map-buttons.cpp`
Metatile_Button, Deep_Tile_Button and Color_Button drag handlers, under
LGPL-3.0-only. The shared adapter preserves swap/copy, live palette RGB8 and
profile-specific block/tile data while handling batched native events.

The unified launcher adapts both pinned branches' Open/New, palette-session and
event workflows under LGPL-3.0-only. Its ASM map import reuses the master decoder
with either attribute model; original assembly is retained until explicit binary
Save As. No new
artwork or external game fixtures accompany this integration.


The README application screenshot depicts Cherrygrove City from
[Polished Crystal](https://github.com/Rangi42/polishedcrystal), by Rangi42 and
contributors, based on Pokémon Crystal. Game artwork retains its separate rights;
it is not licensed under this project's LGPL code license. See
[screenshot provenance](docs/assets.md#readme-screenshot).
