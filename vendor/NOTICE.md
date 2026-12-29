# Native adapter source notices

Polished Map NG contributors modified the following native adapters.
Each dependency keeps its own license.
The application LGPL-3.0-only license does not replace these terms.

[sources.json](sources.json) records the original Cargo archive checksums and the file hashes.
The [patches](patches/) show the changes to the original files.
Keep the two manifests, all patches, source trees, credits and license texts in the matching source distribution.

## smithay-clipboard 0.7.3

[Smithay](https://github.com/Smithay/smithay-clipboard) supplies the original files under the [MIT license](smithay-clipboard-0.7.3/LICENSE).

The changes of 2026-11-06 use the same MIT terms.
The adapter adds asynchronous binary MIME transfers on the GUI connection.
It keeps input serials and separate data for each source.
It limits the data, time and number of concurrent requests.
It cancels a receive when the caller or seat goes away.

The adapter can use the current selection offer from the host window for text and binary data.
It keeps the independent selection path.
The [protocol tests](../tools/wayland_clipboard_probe.py) check partial transfers, format priority, source replacement and error limits.

## arboard 3.7.0

[arboard](https://github.com/1Password/arboard) and these modifications use
[MIT](arboard-3.7.0/LICENSE-MIT.txt) OR [Apache-2.0](arboard-3.7.0/LICENSE-APACHE.txt).
The source keeps the original metadata and licenses.

| Date | Modifications for Polished Map NG |
|---|---|
| 2026-11-06 | The Linux adapter accepts `image/bmp` from FLTK and gives priority to `image/png`. It enables the BMP decoder and uses `image::ImageReader`. X11 selects the decoder for the requested target. Wayland uses BMP only if PNG is unavailable. Invalid PNG data causes an error. |
| 2026-11-14 | The two manifests specify the applicable objc2 0.3.2 bindings. The code uses the Core Graphics constructors and byte order names from those bindings. It removes unnecessary `unsafe` blocks around safe AppKit and Foundation calls. The RGBA order, provider ownership and pasteboard operations stay the same. |

The [X11 test](../crates/gui/tests/clipboard_images.rs) checks exact RGB values, format priority, incorrect data and excessive BMP dimensions.

## winit 0.30.13

[winit](https://github.com/rust-windowing/winit) and these modifications use [Apache-2.0](winit-0.30.13/LICENSE).
The archive records revision `e9809ef54b18499bb4f2cac945719ecc2a61061b`.
It keeps the original authors, metadata and source comments.
See the [winit patch](patches/winit-0.30.13.patch) and the separate MIT frame notice below.

### 2026-10-29

The new file transfer event gives the paths in sequence, a process identifier for the transfer and physical client coordinates.
The adapter also keeps the original final path events.

- **Windows** — The OLE callback takes `POINTL` by value and converts the screen position.
  The code implements `IUnknown` and `IDropTarget` queries and limits the `CF_HDROP` allocation.
  The specified owner releases `STGMEDIUM` for hover and drop.
- **macOS** — The code gets `draggingLocation` in the flipped content view.
  It applies the display scale once.
- **X11** — The adapter identifies the source and target for each message.
  It requests the URI selection on drop and waits for the corresponding response.
  It limits property reads and supports incremental transfers.
  The decoder preserves filename bytes.
  Later positions do not replace a pending drop position.
  A rejected action uses numeric X11 None.
- **Wayland** — The adapter uses the existing connection and queue for file input.
  It keeps the surface and position for each offer.
  It reads URIs with nonblocking calloop sources and a time limit.
  It permits 16 independent receives per seat.
  It cancels them on removal of the seat or window.
- **Wayland ownership** — The adapter manages `wl_data_device` and the offer lifetime.
  Pending reads can continue after a new pointer entry or exit.
  SCTK supplies the manager connection and pipe helper.
  A separate adapter controls the clipboard.
- **Wayland opacity** — The alpha modifier applies to the main surface and each client frame surface.
  The adapter rejects unsupported frames.
  If support stops, the window becomes opaque and the adapter sends a notification.

### Later changes

| Date | Modifications for Polished Map NG |
|---|---|
| 2026-10-30 | Modal operations keep the two windows alive. Windows restores the previous state of the owner before it removes a child. AppKit attaches and detaches floating children. X11 supplies transient and modal hints. Wayland sets the parent and optional `xdg-dialog` hints. The adapter releases protocol objects before their windows. |
| 2026-11-06 | Each seat keeps its clipboard offer until replacement or removal. The focused window can supply its offer and MIME list. Each offer can have 64 names of up to 255 bytes each. File drops do not change the selection. |
| 2026-11-07 | Keyboard entry and exit on a Wayland frame surface apply to its owner. The [focus test](../tools/wayland_frame_focus_probe.py) checks the main surface and five frame surfaces. |

## Smithay client toolkit 0.19.2 frame adaptation

The Wayland fallback frame adapts `src/shell/xdg/fallback_frame.rs` from [Smithay client toolkit](https://github.com/Smithay/client-toolkit),
copyright (c) 2018 Victor Berger, under [MIT](licenses/SCTK-MIT.txt).
The license text has no changes.
The adapted file is `winit-0.30.13/src/platform_impl/linux/wayland/types/opacity_frame.rs`.
See [adaptations.json](adaptations.json) for the archive, source and license hashes and the [frame patch](patches/sctk-0.19.2-opacity-frame.patch) for the changes.

On 2026-10-29, Polished Map NG contributors changed the imports and added an alpha modifier to each frame surface.
The code synchronizes opacity changes with the parent.
It restores resources for new frame parts and removes the alpha resources before their surfaces.
The changes do not affect drawing, input or geometry.
Production builds use this frame. The optional Adwaita frame rejects opacity when visible.

## egui-winit 0.37.0

The [egui](https://github.com/emilk/egui) archive records revision `7c0b40402271e8d40cda69f87cf3c2617c2e4382`.
The original review could not resolve that revision on GitHub.
The archive checksum identifies the source.

The archive specifies MIT OR Apache-2.0 but omits the repository license files.
[LICENSE-MIT](egui-winit-0.37.0/LICENSE-MIT) and [LICENSE-APACHE](egui-winit-0.37.0/LICENSE-APACHE) contain the original texts from
[revision `cdab9d777f6d5607614b7d171b36fa1de136c6d8`](https://github.com/emilk/egui/tree/cdab9d777f6d5607614b7d171b36fa1de136c6d8).
The changes keep the authors, metadata and source notices.
The [egui-winit patch](patches/egui-winit-0.37.0.patch) uses the same MIT OR Apache-2.0 terms.

| Date | Modifications for Polished Map NG |
|---|---|
| 2026-10-29 | Each viewport has its own queue for completed drops. The position conversion applies native scale and egui zoom once. A viewport can have one active opacity request. The adapter reports loss of support. |
| 2026-10-30 | A registry of weak references connects viewport IDs to live windows. The adapter releases modal ownership before window removal. It rejects obsolete cleanup requests. It filters parent input and keeps window events. Native calls occur outside the egui data lock. |
| 2026-10-30 | A minimized window keeps its previous normal size and position. |
| 2026-11-06 | Each viewport can have one image copy request with a result. The reply follows the native clipboard operation. An unavailable clipboard or a failed write gives an error. Other egui image copy commands keep the original error log. |
| 2026-11-06 | Wayland image transfers use the existing Smithay selection. Workers process PNG and BMP data within size limits. Each viewport receives its own results or cancellation. Other platforms keep arboard. |
| 2026-11-06 | A full screen request at startup has priority over maximization. This prevents a conflicting request on Weston 9. Later window commands keep their original behavior. |
| 2026-12-12 | With native theme synchronization, a Windows dialog gets the editor theme before the first hidden size check. |
| 2026-12-18 | The adapter cancels pending input when a parent becomes inactive. It avoids repeated requests to repaint an idle window. |

## eframe 0.37.0

The [egui](https://github.com/emilk/egui) archive records revision `3c6eb8261c3293ad9c7ea1ed58487e038860ebef`.
The checksum identifies the archive. The source keeps all original files.
The archive omits the repository license texts.
[LICENSE-MIT](eframe-0.37.0/LICENSE-MIT) and [LICENSE-APACHE](eframe-0.37.0/LICENSE-APACHE) use the same revision and original copyrights as egui-winit.
The [eframe patch](patches/eframe-0.37.0.patch) uses the same MIT OR Apache-2.0 terms.

| Date | Modifications for Polished Map NG |
|---|---|
| 2026-10-30 | Three registration calls connect WGPU and Glow window references to their egui-winit state. The public application API and renderers stay in place. |
| 2026-10-30 | Native position, size and scale events update the normal size and position of the main window independently of automatic saves. The code excludes child windows, full screen, maximized and minimized windows, and zero sizes. |
| 2026-11-06 | WGPU and Glow do not present a buffer during a hidden size check. They keep texture changes and process native commands. The first visible Wayland buffer can then use the measured size. |
