# Repository tools

Use Python 3.12 from the repository root. Keep generated files in `.scratch/`.
The [CI workflow](../.github/workflows/ci.yml) gives the commands, tools and environment variables for each job.

| Task | Tools |
|---|---|
| Make packages and select guides | [Development packages](development_package.py), [offline documentation](package_docs.py), [installers](installers/) and [Flatpak](flatpak_bundle.py) |
| License checks | [Report](license_report.py) and [license checks](../docs/dependencies.md#continuous-license-checks) |
| Find duplicate controls and dimensions | [Interface checks](ui_conventions.py) |
| Test native features and the command line dependencies | [Feature checks](native_features.py) |
| Compare local patches | [Source verification](vendor_sources.py) and [instructions](../vendor/README.md) |
| Test embedded files | [Application](application_assets.py), [artwork](artwork_assets.py), [icons](icon_assets.py), [fonts](font_assets.py) and [Help](help_assets.py) |
| Compare Fugue components with the source archive | [Component comparison](icon_components.py) with Pillow |
| Test the Windows executable icon | [Windows resource test](windows_icon_resources.py) |
| Get the five test projects | [Project files](fetch_project_fixtures.py) |
| Compare Rust results with the reference code | `*_oracle.py` and the `reference` job |
| Check Wayland protocols on Linux | `wayland_*_probe.py` and the [adapter guide](../vendor/README.md) |

Run the tool tests after a change.

```text
python -m unittest discover -s tools -p "test_*.py"
```

## Project tests

1. Install Git and the [build tools](../INSTALL.md#build-from-source).
2. Get the test revisions from [upstream.lock.toml](../upstream.lock.toml).

```text
python tools/fetch_project_fixtures.py
```

The tool uses `.reference/` by default.
It stops if an existing project has a different revision or changes to tracked files.

3. Set each variable to the absolute path of the specified folder.

| Variable | Folder |
|---|---|
| `POLISHED_MAP_POKERED` | `.reference/pokered` |
| `POLISHED_MAP_POKEYELLOW` | `.reference/pokeyellow` |
| `POLISHED_MAP_POKEGOLD` | `.reference/pokegold` |
| `POLISHED_MAP_POKECRYSTAL` | `.reference/pokecrystal` |
| `POLISHED_CRYSTAL_FIXTURE` | `.reference/polishedcrystal` |

4. Run the tests with these variables in the same environment.

```text
cargo test -p polished-map-project --locked --test format_detection --test event_catalog --test collisions -- --ignored --nocapture
cargo test -p polished-map-gui --locked --lib pinned_projects -- --ignored
cargo test -p polished-map-gui --locked --lib real_plusplus_ -- --ignored
cargo test -p polished-map-gui --locked --lib review_real_palette_warp_destinations -- --ignored
```

See [project coverage](../docs/compatibility.md#five-project-compatibility-matrix) and [WSL tests](../docs/compatibility.md#wsl-paths-on-windows).
Keep all copies of game files out of Git and release packages.

## Reference tests and packages

The comparison tools compile small programs with code from the specified revisions.
The editor has no runtime dependency on these tools.
[Desktop tests](../docs/testing.md) cover behavior that the reference programs cannot test.

For a source package, use a clean Git checkout.
For a binary package, use the corresponding source archive.
See [the release procedure](../docs/releases.md) and [rebuild instructions](../REBUILD.md).
