# Native window adapters

The [Cargo patch table](../Cargo.toml) selects these five modified crates for the editor and its dependencies.
See the [modification notices](NOTICE.md) and [replacement criteria](../docs/dependencies.md#native-patches).

[sources.json](sources.json) gives the original Cargo archive checksums, the original and current file hashes and the [patches](patches/).
The source trees keep the original files, examples, notices and license texts.
The inventory does not include the local extraction marker from Cargo.
[adaptations.json](adaptations.json) identifies the separate Smithay frame source and its MIT license.

## Source checks

From the repository root, run the local check.

```text
python tools/vendor_sources.py
```

To include the source files, replace `DIR` with the folder that contains the six source `.crate` files.
Use the five versions in [sources.json](sources.json) and `smithay-client-toolkit-0.19.2.crate`.

```text
python tools/vendor_sources.py --archives DIR
```

## Change a patch

1. Examine the source archive and license.
2. Make only the necessary changes to the local source.
3. Update [NOTICE.md](NOTICE.md) with the date, scope and terms.
4. Run `python tools/vendor_sources.py --refresh --archives DIR`.
5. Review the differences in each patch and manifest.
6. Repeat the source checks without `--refresh`.
7. Run the [development checks](../CONTRIBUTING.md#development-checks) and the applicable platform tests.

Keep the original credits and terms.
Include the sources, patches, manifests and notices in the matching source archive.
CI verifies the files without a refresh.

## Native tests

The [CI workflow](../.github/workflows/ci.yml) gives the prerequisites and commands for each host.
The probes use temporary displays or dedicated protocol connections where applicable.

| Test | Scope |
|---|---|
| Windows OLE | Position, path bytes and ownership of `CF_HDROP` data in a hidden window |
| X11 file drop | Normal and incremental selections, scale, late input, rejection and cleanup |
| `native_modals` | Parent and child ownership, nested windows, replacement and cleanup |
| [Wayland file drops](../tools/wayland_file_drop_probe.py) | Paths, sequence, scale, limits, cancellation and independent clipboard ownership |
| [Wayland clipboard](../tools/wayland_clipboard_probe.py) | Image data, format priority, cancellation and limits |
| [Wayland opacity](../tools/wayland_opacity_probe.py) | Six surfaces, resource lifetime and loss of support |
| [Wayland dialog](../tools/wayland_modal_probe.py) | Parent and modal requests with and without `xdg-dialog` |
| [Wayland frame focus](../tools/wayland_frame_focus_probe.py) | Keyboard input on the root window and frame surfaces |

Use the [desktop tests](../docs/testing.md) for real file managers, native focus, clipboard exchange and display scale.
