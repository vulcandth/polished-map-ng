# Dependencies and native patches

[Cargo.toml](../Cargo.toml) and the crate manifests specify the dependencies and features.
[Cargo.lock](../Cargo.lock) specifies the versions.
The license report covers all workspace features and test dependencies.
A binary package has a smaller inventory for its target.
The matching source archive has the complete set of locked dependencies.

## Dependency selection

| Component | Purpose |
|---|---|
| egui, eframe and wgpu | Editor, windows and textures. The eframe features include clipboard, links, accessibility and preferences. |
| rfd, arboard, smithay-clipboard and webbrowser | File dialogs, clipboard operations and external links |
| Fontique, Skrifa and Vello CPU | Installed fonts, outlines and text masks for Print without a display server |
| dark-light | Initial system theme detection if the user has no saved choice |
| embed-resource | Application icon for the Windows executable at build time |
| rustix, windows-sys, tempfile and fastrand | Directory handles, file flags and exclusive creation of temporary files |
| png and image | Grayscale PNG output and PNG or BMP input |
| serde and serde_json | Settings, command data and JSON output |

The [feature check](../tools/native_features.py) examines the production graph without development dependencies.
It resolves core, project and CLI independently.
It checks that core has no dependency on project. It also checks that the CLI uses core and project.
It also checks for accidental desktop or GPU dependencies in these three crates.

## Native patches

Five production dependencies have local changes.
The [vendor guide](../vendor/README.md) gives the verification and update procedure.
The [notices](../vendor/NOTICE.md) identify reference sources, changes and licenses.

| Local crate | Behavior to test before replacement |
|---|---|
| winit | File drop position, window ownership, Wayland clipboard offers, opacity and keyboard focus |
| egui-winit | Viewport routing, clipboard results, modal input, window state and theme |
| eframe | Registration of live windows, normal window geometry and hidden size measurement |
| arboard | Linux BMP input from Polished Map, PNG priority and macOS clipboard images |
| smithay-clipboard | Binary transfers on the existing Wayland connection, cancellation and resource limits |

The [Smithay frame](../vendor/adaptations.json) is an MIT adaptation inside the winit patch.
It has its own record.
The `third-party/` directory in a release source archive supplies registry files for an offline build.

## License and advisory policy

[deny.toml](../deny.toml) and [about.toml](../about.toml) specify the checks for four targets.
The policy rejects unknown registries and Git sources.
Multiple versions give a warning.

| Dependency | Additional terms |
|---|---|
| `epaint_default_fonts` | Ubuntu-font-1.0 and the other [font notices](../LICENSES/egui-fonts/) |
| `clipboard-win` and `error-code` | [Boost Software License 1.0](../LICENSES/BSL-1.0.txt) |
| `colored` | MPL-2.0 for the optional image comparison tests through `dify` |

The Linux graph includes zbus 5 through AccessKit and dark-light.
The exceptions in `deny.toml` apply to the maintenance notices for
[zvariant](https://rustsec.org/advisories/RUSTSEC-2026-0370.html),
[zbus_names](https://rustsec.org/advisories/RUSTSEC-2026-0371.html) and
[zvariant_derive](https://rustsec.org/advisories/RUSTSEC-2026-0372.html).
See [#186](https://github.com/vulcandth/polished-map-ng/issues/186) for the release review.

## Continuous license checks

The [dependency job](../.github/workflows/ci.yml) specifies the versions of `cargo-deny` and `cargo-about`.
It verifies license coverage and compares the uploaded files with the local JSON and HTML reports.
To repeat the checks in a POSIX shell, install those tools and run these commands.

```sh
cargo deny --all-features check
cargo fetch --locked
mkdir -p .scratch
cargo about generate --workspace --all-features --locked --offline --fail --format json -o .scratch/licenses.json
python3 tools/license_report.py .scratch/licenses.json --output .scratch/licenses.html
python3 -m unittest discover -s tools -p test_license_report.py
```

The [report tool](../tools/license_report.py) compares the report with the Cargo graph for each target.
It rejects missing packages, empty license texts and missing terms from the explicit records.
[about.toml](../about.toml) includes checksums for the project license, Fugue icons, symbol font, FLTK adaptations and Smithay frame.

The [supplement list](dependency-notices.json) identifies files that the published crates do not include.
See the [source rules](../LICENSES/dependency-supplements/README.md) for the source paths and checksums.
CI and source packaging check the complete registry set.
The [package procedure](releases.md#binary-content-policy) selects the relevant records for a binary.

These records do not establish rights to third-party artwork.
See the [asset terms](assets.md) and [project credits](../NOTICE.md).
