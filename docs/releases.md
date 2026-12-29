# Releases and distribution

[GitHub Releases](https://github.com/vulcandth/polished-map-ng/releases) lists the published packages.
[INSTALL.md](../INSTALL.md) gives the download and installation instructions.
[REBUILD.md](../REBUILD.md) gives the procedure to rebuild and relink a distributed copy.

## Release criteria

Use the [issue index](roadmap.md) for the scope, test evidence and decisions for each release.
Use the same commit for the review, source archive and platform packages.

| Area | Evidence for acceptance |
|---|---|
| Compatibility | Results for each map format and the [five reference projects](compatibility.md#five-project-compatibility-matrix) |
| Desktop use | Human [test results](testing.md) for Windows, X11, Wayland, Intel Macs and Apple Silicon Macs |
| Installation | Startup, update and removal results on clean systems and evidence for each minimum OS version |
| Build | Successful CI checks and an offline build of each target from the matching source |
| Distribution | Matching package versions, checksums, licensing evidence, source, notices and relink instructions |
| Identity | Correct name, icon, application ID, [settings location](preferences.md#settings-file), update channel and actual signature status |

Record explicit exceptions with the affected requirement.
A test of one desktop does not give acceptance for another.
A build result alone gives no evidence of native focus, file dialogs or desktop integration.

For 1.0.0, use [#174](https://github.com/vulcandth/polished-map-ng/issues/174) for the package review and [#175](https://github.com/vulcandth/polished-map-ng/issues/175) for the artwork decision.
The current workflow makes development builds.
A Git tag alone does not change the development metadata.
See [#176](https://github.com/vulcandth/polished-map-ng/issues/176) for publisher signatures and notarization.

## Development packages

The [development workflow](../.github/workflows/development.yml) runs on request.
The source job runs the Python tests and creates the source archive.
Each platform job verifies the source checksum before extraction.
Cargo builds the binaries from the extracted source with `--offline --locked`.

| Platform | Rust target | Packages |
|---|---|---|
| Windows x64 | `x86_64-pc-windows-msvc` | ZIP and Setup |
| Linux x64 | `x86_64-unknown-linux-gnu` | tar.gz, Debian and Flatpak |
| macOS on Intel | `x86_64-apple-darwin` | ZIP and DMG |
| macOS on Apple Silicon | `aarch64-apple-darwin` | ZIP and DMG |

`BUILD-INFO.json` records the source revision, time, toolchain, host, target, profile and signature status.
A development package uses the `ng` profile and the prefix `polished-map-ng-dev-`.
The next eight characters identify the source commit.
The checksum for each file has the suffix `.sha256`.

## Build the packages

### Source archive

1. Use a clean Git checkout at the intended commit.
2. Install the [build tools](../INSTALL.md#build-from-source) and Python 3.12.
3. Run the tests and the package command from the repository root.

```text
python -m unittest discover -s tools -p "test_*.py"
python tools/development_package.py source
```

The script uses `git archive` and `cargo vendor`.
It checks the dependency notices before it writes the source archive.
The archive includes the locked registry sources and the patches for the native adapters.
The source command rejects an extracted source package.

### Binary archives and installers

1. Compare the source archive checksum with the published checksum. Extract it into an empty folder.
2. In the extracted folder, set `POLISHED_MAP_DEV_COMMIT` to the full commit in `BUILD-INFO.json` before the build.
   The editor uses this variable to select the development channel.
3. On macOS, set `MACOSX_DEPLOYMENT_TARGET` to `11.0` for the development target.
4. Replace `TARGET` in each command with the target from the table.
5. Install the target and the installer tools for your system.
6. Build the packages.

```text
rustup target add TARGET
cargo build --release --offline --locked --target TARGET -p polished-map-gui -p polished-map-cli
python tools/development_package.py binary --target TARGET --installer
```

For the portable archive alone, run the command without `--installer`.
The default output folder is `.scratch/dist`.
An extracted source package supplies the commit and timestamp for the binary packages.
For a modified distribution, use a new source commit and its matching archive.

| System | Installer tools |
|---|---|
| Windows | [Inno Setup 7.1.1](https://github.com/jrsoftware/issrc/releases/tag/is-7_1_1). Put `ISCC.exe` on PATH or set `NG_ISCC` to its path. |
| Debian or Ubuntu on amd64 | `dpkg-dev` and `desktop-file-utils` |
| macOS | `hdiutil` and `codesign` |

### Installer checks

Run installation and removal tests only on disposable systems.
The [installer tools](../tools/installers) use the same files as the portable archives.

- **Windows** — The workflow verifies the installer compiler.
  It checks installation, reinstallation, shortcuts, files, the CLI and removal.
  Removal must keep files that the user adds.
- **Linux** — The builder checks the desktop entry and calculates the package dependencies.
  The workflow installs the package with APT. It checks the files and CLI before removal.
- **macOS** — The builder mounts each disk image for read access only.
  It compares the installed files with the files in the package.
  It checks the Applications link and the signature. It runs the CLI from the image.

### Linux Flatpak

Install Flatpak and OSTree on the Linux build host.
Put one Linux archive and its checksum in the output folder.
Run the following command from the source root.

```sh
python3 tools/flatpak_bundle.py .scratch/dist
```

The builder verifies the archive, creates the bundle and imports it into a new test repository.
The application ID is `io.github.vulcandth.PolishedMapNG`. The branch is `development`.
Flathub supplies the Freedesktop 25.08 runtime.
GitHub supplies the application bundle.

The application uses Wayland or X11, graphics acceleration and interprocess communication.
Network access permits manual update checks.
Read and write access to the home folder permits project files in related folders.
See [installation](../INSTALL.md#flatpak) and [desktop checks](https://github.com/vulcandth/polished-map-ng/issues/17).

## Binary content policy

A binary package contains the editor, the CLI, build information, user guides, rebuild instructions and notices.
The editor contains the fonts, Help and interface images.
Mac bundles also have an ICNS file. Linux packages have a desktop entry and an icon.

The [documentation tool](../tools/package_docs.py) keeps local links between the supplied guides.
Links to files that only the source contains use the source commit on GitHub.
The source contains the [README screenshot](assets.md#readme-screenshot).
Exclude game projects, build caches and test data from binary packages.

The package records applicable license files in `LICENSES/dependency-inventory.json`.
Each `notices` path starts at `LICENSES/dependencies/NAME-VERSION`.
Each supplemental path starts at `LICENSES`.
See [license checks](dependencies.md#continuous-license-checks) and [asset evidence](assets.md).

## Publication

1. Examine the commit, version, platform and channel in each package.
2. Compare the checksums, file permissions, icons and bundle metadata with the expected values.
3. Test the editor and CLI from each package.
4. Examine the applicable [licenses](../LICENSE.md), [credits](../NOTICE.md), native patches and dependency records.
5. Supply the complete source archive, all target packages and the matching checksums together.
6. Record the tested systems, signature status and known limitations in the release notes.
7. For a development build, select **Pre-release** on GitHub.
8. Test the public download links. Examine the results of **Check for Updates**.

For the first stable release, also record the [announcement decision](https://github.com/vulcandth/polished-map-ng/issues/70).
