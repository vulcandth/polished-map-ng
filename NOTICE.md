# Copyright and provenance

Polished Map NG is a Rust port of [Polished Map](https://github.com/Rangi42/polished-map) by Rangi42 (Rangi) and contributors.

- Original application and Help text. Copyright © 2021 Rangi.
- Rust adaptations and new implementation. Copyright © 2026 Polished Map NG contributors.
- Polished Map NG Help text. Copyright © 2026 vulcandth and Polished Map NG contributors.

The code and Help use LGPL-3.0-only.
See [LICENSE.md](LICENSE.md) and [the GNU GPL](LICENSES/GPL-3.0.txt) for the full terms.
The port changes the language, data ownership, validation, internal structure and user interface toolkit.
Other code, fonts and artwork keep their separate licenses and credits.

## Sources of the adaptations

[upstream.lock.toml](upstream.lock.toml) identifies each source revision.
The module documentation and comparison tools give more detail.
The tables identify the original Polished Map code under LGPL-3.0-only.

| Reference | Revision |
|---|---|
| Polished Map 4.7.1 (`master`) | [8b9bdc2](https://github.com/Rangi42/polished-map/tree/8b9bdc2b8aac8c865809516c2123af69c498da0b) |
| Polished Map++ 2.7.1 (`plusplus`) | [27c1f84](https://github.com/Rangi42/polished-map/tree/27c1f8479107c7495ac0c1818900190a137da6e1) |

### Maps and project files

| Adaptation | Original Polished Map source |
|---|---|
| Graphics in LZ, 2bpp, CHR and assembly files | `Tiled_Image` in `tiled-image.cpp`, related declarations, `Parsed_Asm` and its number parser, `utils.cpp` file size, macro, comment and space functions |
| PNG input and grayscale conversion | `Tiled_Image::read_png_graphics` and `Color::mono_hue` |
| Map metadata | `Map_Options_Dialog` guess methods, `Config`, `Map_Attributes` and `utils.cpp` string functions |
| Graphics, blocks, collisions, palettes, roofs, events and constants | `Config` path functions, `remove_suffix`, `before_suffix` and `after_suffix` |
| Map sizes | `Map_Options_Dialog::{add_valid_sizes,add_map_size,guess_map_size}` and `valid_size` |
| Tileset and roof lists | `Map_Options_Dialog::{limit_blk_options,add_tileset,add_roof,guess_tileset_names}` |
| Large map input and warnings | `Map::{read_blocks,read_asm_blocks}`, `Main_Window::{open_map,save_map}` and `Modal_Dialog` |
| Event files and coordinates | `event.cpp`, `map-events.cpp`, `config.cpp`, `main-window.cpp` and `map.h` |
| External script command | `Main_Window::view_event_script` |
| Save sequence, messages and `meta128` warning | `Main_Window::{save_cb,save_map,save_metatileset,save_tileset,save_roof,save_event_script,export_palettes}` and `preferences.cpp` |

Polished Map NG uses the two sets of `config.cpp` path rules and `option-dialogs.cpp` metadata rules.
It identifies the storage format independently of the file encoding.
The assembly map decoder works with either block format.
A binary copy requires an explicit Save As.
See [compatibility](docs/compatibility.md) for error checks and protection of the original files.

### Editor controls

The `Main_Window` methods below come from `main-window.cpp`.

| Adaptation | Original Polished Map source |
|---|---|
| Windows icon resource | `ide/polished-map.rc` |
| Number fields and Event Options | `hex-spinner.cpp` and `option-dialogs.cpp` |
| Middle button defaults and sliders | `widgets.cpp` classes `Default_Spinner`, `Default_Hex_Spinner` and `Default_Slider`, and default values in `option-dialogs.cpp`, `block-window.cpp` and `palette-window.cpp` |
| Open and New | `Option_Dialog::{refresh,initialize}` and `Map_Options_Dialog::refresh_content` |
| Toolbar sequence, size and availability | `Main_Window::{initialize,update_active_controls}` and `Toolbar::draw` in `widgets.cpp` |
| Status fields, frames and separators | `Main_Window::{initialize,update_status,update_event_cursor}` and `themes.cpp` |
| Block selection and editor access | `Metatile_Button::handle` in `map-buttons.cpp` and `Main_Window::select_metatile_cb` |
| Panning, scroll limits, rulers and zoom | `Workspace::{handle,scroll_to}` in `widgets.cpp`, `Main_Window::{open_map,update_layout,update_zoom}`, `ruler.cpp` and `map.h` |
| Number keys, block selection and badges | `Main_Window::{handle_hotkey,select_metatile,force_add_sub_metatiles,close_cb,change_block_cb}`, `Metatile_Button::draw`, `Block::handle` and `utils.cpp::draw_outlined_text` |
| Event cursor and Game Boy guide | `map-buttons.cpp`, `map.cpp`, `main-window.cpp` and `gameboy-screen.cpp` |
| Grids, colors, selection borders and block IDs | `map-buttons.cpp`, `draw_map_button`, `draw_selection_border`, `themes.cpp`, status methods and `draw_outlined_text` |
| Recent files and titles | `Main_Window::{store_recent_map,update_recent_maps,open_recent,open_map,save_as_cb,close_cb}` and `NEW_MAP_NAME` |
| Theme controls, panels and menu keys | `Main_Window::initialize`, `greybird_theme_cb`, `dark_theme_cb` and `themes.cpp` |
| Window transparency | `Main_Window::apply_transparency`, the F10 and menu actions, and the startup and exit settings |
| Help window | `help-window.cpp` and `HTML_View` in `widgets.cpp` |
| About and message dialogs | `Main_Window::{initialize,about_cb}`, `Modal_Dialog::refresh`, `Default_Button` and `themes.h` |
| Print and export | `Main_Window::{print_map,print_cb}`, `Block::print`, `Event::print`, `draw_outlined_text` and `Print_Options_Dialog` in `option-dialogs.cpp` |
| Installed fonts and Consolas text sizes | `themes.cpp::use_native_fonts`, `ruler.cpp` and `event.cpp` |
| Original preference file reader | `preferences.cpp`, `main.cpp` and `Main_Window` startup and exit code |

### Attributed blocks and shared editors

| Adaptation | Original Polished Map++ source |
|---|---|
| Tile attributes and block placement | `tile.cpp`, `block-window.cpp`, `metatileset.cpp` and `config.cpp` |
| Graphics, tile data, roof paths and PNG output | `deep-tile.cpp`, `tileset-window.cpp`, `metatileset.cpp`, `tileset.cpp`, `image.cpp`, `tiled-image.cpp`, `config.cpp` and `utils.cpp` |
| Map files and palette selection | `config.cpp`, `option-dialogs.cpp`, `map.cpp`, `main-window.cpp` and `colors.cpp` |
| Event catalogs, coordinates and warps | `map-events.cpp`, `event.cpp`, `config.cpp` and `main-window.cpp` |
| Asset input and output | `Main_Window::{open_map,save_tileset,save_roof,save_metatileset}` and `palette-window.cpp` |
| Tileset and roof selection, tile bank controls | `Main_Window::{change_tileset_cb,change_roof_cb,read_metatile_data,allow_512_tiles_cb,arrange_0_before_1_cb,update_512_tile_controls}` and `option-dialogs.cpp` |
| Block and tile lists | `Workspace` in `widgets.cpp`, `block-window.cpp` and `tileset-window.cpp` |
| Application and preference defaults | `main.cpp`, `version.h`, `preferences.cpp` and `Main_Window` startup and exit code |

The map, event, warp, Save As, Print and palette operations adapt `Main_Window` from both sources.
The editors adapt `block-window.cpp`, `tileset-window.cpp`, `roof-window.cpp` and the clipboard and resize actions.
Input uses the `Pixel_Button`, `Metatile_Button`, `Deep_Tile_Button` and `Color_Button` handlers in `map-buttons.cpp` from both sources.

One application opens the two formats.
The library can also read preferences from Polished Map.
The application does not import settings from earlier launchers.
The [Help notice](crates/gui/assets/help/NOTICE.md) identifies the two original manuals and the changes for Polished Map NG.

## FLTK and egui

Polished Map NG is based in part on the work of the FLTK project (<https://www.fltk.org>),
Copyright 1998-2024 Bill Spitzak and others.
[LICENSES/FLTK.txt](LICENSES/FLTK.txt) contains the original license and exceptions.
The Rust adaptation follows LGPL-3.0 under the FLTK version-selection provision.

| Adaptation | FLTK 1.4.5 source |
|---|---|
| Number input, repeat interval and field width | `Fl_Spinner.cxx`, `Fl_Repeat_Button.cxx`, `Fl_Button.cxx`, `Fl_Input.cxx`, `Fl_Input_.cxx` and `fl_draw.cxx` |
| Slider input | `Fl_Slider.cxx` and `Fl_Valuator.cxx` |
| PNG input and color conversion | `Fl_PNG_Image::load_png_`, `Fl_RGB_Image::desaturate` and `Fl_WinAPI_System_Driver::png_extra_rgba_processing` |
| File name order | `numericsort.c`, Copyright 1998-2018 Bill Spitzak and others |
| Label positions | `Fl_Group::draw_outside_label` and `fl_labeltype.cxx` |
| Default fonts | GDI, Quartz and Xlib/Xft tables |
| Menu size, dividers, colors, contrast and key search | `Fl_Menu.cxx`, `Fl_get_system_colors.cxx` and `Enumerations.H` |
| Escape key | Modal window cancel action |
| Preference paths, macOS home folder and parser | `Fl_Preferences.cxx`, `Fl_Unix_System_Driver.cxx`, `Fl_cocoa.mm` and `Fl_WinAPI_System_Driver.cxx` |

The rounded sliders adapt `widgets/slider_core.rs` from egui 0.37.
The list buttons adapt `containers/combo_box.rs`.
The menu marks use the dimensions of `Checkbox` and `RadioButton`.
The full row accepts input.
The egui terms are MIT OR Apache-2.0.

## Artwork and test data

[Asset sources and terms](docs/assets.md) gives the file hashes and identifies limits on the available records.
Some original images have no independent record of the underlying rights.
Attribution alone does not establish permission from third parties.
The same conditions apply to copies of the artwork in screenshots.

- The [icon notice](crates/gui/assets/icons/NOTICE.md) identifies 41 original XPM files and their adaptations.
  The repository keeps the source pixels and their RGBA equivalents.
  Polished Map NG calculates disabled colors and enlarges some drawings with adjacent colors.
- **Fugue Icons**, copyright © 2013 Yusuke Kamiyamane, use [CC BY 3.0](https://creativecommons.org/licenses/by/3.0/).
  See [the collection](https://p.yusukekamiyamane.com/) and [the license text](LICENSES/CC-BY-3.0.txt).
  Rangi and Polished Map contributors changed colors and simplified the original icons under LGPL-3.0-only.
- The editor uses shadowless Fugue 3.5.6 icons and [Chris Billington's 2× set](https://github.com/chrisjbillington/fugue-2x-icons/tree/17d919241568d93c506dcbadcd36551a95798ec8).
  Both sets keep the CC BY 3.0 terms.
  Polished Map NG combines folder components and applies the two Grid palettes.
  Sylvie (Rangi42) supplied both sizes of the blue ± icon for Resize Blockset.
- The Windows executable uses a multi-size ICO.
  See the [application artwork](crates/gui/assets/application/NOTICE.md) and [original artwork](crates/gui/assets/artwork/NOTICE.md) notices.
  The [reference inventory](docs/artwork-inventory.json) includes the Polished Map ICO and the message images.
- The event backgrounds and Game Boy guide use rectangles and the original colors and opacity values.
  Rangi added `warp_digits_png_buffer` in `8f457b682f35388bb143cfd7c36fc6c109b30898` on 2022-03-28.
  The digit masks keep the original LGPL-3.0-only terms.
- Rangi added the priority pattern in Polished Map++ commit `d090450b5649b5cfcc7645884d44f6414c3f0a96`.
  Polished Map commit `0a627967a3ff6e68ca062aef69184065e16a4efe` includes the pattern and the toolbar icon.
  The three RGBA patterns keep the LGPL-3.0-only terms.
  The code adapts `Tile::draw_with_priority` and `Metatileset::draw_metatile`.
- The [README screenshot](docs/assets.md#readme-screenshot) shows Cherrygrove City from [Polished Crystal](https://github.com/Rangi42/polishedcrystal) by Rangi42 and contributors.
  Polished Crystal is based on Pokémon Crystal.
  The project LGPL does not give rights to the game artwork.

The [reference tools](tools/README.md) use extracts from the sources above.
They keep original functions, source hashes and temporary code in local test folders.
Their inputs include synthetic maps, colors, assembly files and test images.
Packages exclude the external projects, game maps and reference checkouts.

The PNG comparison uses the reference copies of libpng 1.6.44 and zlib 1.3.1 with their original notices.
The editor uses the Rust `png` dependency under its own terms.

## Native adapters and dependencies

See the [native adapter notices](vendor/NOTICE.md) for the original archives, changes and licenses.
Supply the modified sources, patches and notices with each distribution.

| Component | Use | License |
|---|---|---|
| winit 0.30.13 | Native input and window operations | Apache-2.0 |
| egui-winit 0.37.0 and eframe 0.37.0 | File transfer, clipboard results, opacity, dialogs and window geometry | MIT OR Apache-2.0 |
| arboard 3.7.0 | Linux PNG and BMP clipboard input and macOS image support | MIT OR Apache-2.0 |
| smithay-clipboard 0.7.3 | Wayland clipboard transfers | MIT |
| Smithay client toolkit 0.19.2 | Wayland window frame, copyright (c) 2018 Victor Berger | [MIT](vendor/licenses/SCTK-MIT.txt) |
| clipboard-win 5.4.3 and error-code 3.4.0 by Douman | Windows clipboard images | [Boost Software License 1.0](LICENSES/BSL-1.0.txt) |

The [adaptation record](vendor/adaptations.json) identifies the Smithay frame source and patch.
The other Rust dependencies also keep their licenses.
Supply the [dependency notices](docs/dependencies.md), matching source and [rebuild instructions](REBUILD.md) with each release.

### Fonts

Noto Sans Symbols 2 is Copyright 2022 The Noto Project Authors.
Polished Map NG uses the original font for Mac menu shortcuts.
See the [font notice](crates/gui/assets/fonts/NOTICE.md) and [OFL-1.1 text](LICENSES/egui-fonts/NotoSansSymbols2-OFL.txt).

The default fonts from `epaint_default_fonts` 0.37.0 include Ubuntu Light, Hack, Noto Emoji, emoji-icon-font and egui icons.
They keep the Ubuntu Font Licence, SIL OFL, MIT and applicable [component notices](LICENSES/egui-fonts/).
Keep the Ubuntu Font Licence and notice with the embedded font.

Fontique finds installed fonts.
Skrifa and Vello CPU process outlines and draw text for Print.
These libraries keep their MIT or Apache-2.0 terms.
The packages contain no copies of installed system fonts.
Fonts from a caller keep their original terms.

Tests use the default fonts and add synthetic `fvar` and `gvar` tables to Hack in memory.
The tests change the outlines and advance widths for the test only.
They write no modified font files.
