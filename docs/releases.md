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
Select the release channel before you make the source archive.
A Git tag alone does not change the channel.
See [#176](https://github.com/vulcandth/polished-map-ng/issues/176) for publisher signatures and notarization.

## Package workflows

Start [Stable packages](../.github/workflows/release.yml) or [Development packages](../.github/workflows/development.yml) on the required revision.
Both use the [same build steps](../.github/workflows/packages.yml).
The workflows upload files to GitHub Actions. They do not create tags or publish releases.
The source job runs the Python tests and creates the source archive.
Each platform job verifies the source checksum, revision and channel.
Cargo builds the binaries from the extracted source with `--offline --locked`.

| Platform | Rust target | Packages |
|---|---|---|
| Windows x64 | `x86_64-pc-windows-msvc` | ZIP and Setup |
| Linux x64 | `x86_64-unknown-linux-gnu` | tar.gz, Debian and Flatpak |
| macOS on Intel | `x86_64-apple-darwin` | ZIP and DMG |
| macOS on Apple Silicon | `aarch64-apple-darwin` | ZIP and DMG |

`BUILD-INFO.json` identifies the source revision, time, version, channel, toolchain, host, target, profile and signature status.
The profile is `ng` for both channels.

| Channel | Example filename | Value of `development` | Update source |
|---|---|---|---|
| Stable | `polished-map-ng-1.0.0-windows-x64.zip` | `false` | [Latest stable release](https://docs.github.com/en/rest/releases/releases#get-the-latest-release) |
| Development | `polished-map-ng-dev-12345678-windows-x64.zip` | `true` | Most recent published development build |

The stable filename contains the version from the workspace.
The development filename contains the first eight characters of the source commit.
The checksum for each file has the suffix `.sha256`.

## Build the packages

### Source archive

1. Use a clean Git checkout at the intended commit.
2. Install the [build tools](../INSTALL.md#build-from-source) and Python 3.12.
3. For a stable release, compare the workspace version with the intended tag. For example, use `v1.0.0` for version `1.0.0`.
4. Run the tests and the source command from the repository root.

```text
python -m unittest discover -s tools -p "test_*.py"
python tools/package_release.py source --channel stable
```

For a development build, use `--channel development`. A Git checkout uses this channel by default.
The script uses `git archive` and `cargo vendor`.
It checks the dependency notices before it writes the source archive.
The archive includes the locked registry sources and the patches for the native adapters.
The source command rejects an extracted source package.

### Binary archives and installers

1. Compare the source archive checksum with its checksum file. Extract it into an empty folder.
2. Open a terminal in the extracted source folder.
3. On macOS, set `MACOSX_DEPLOYMENT_TARGET` to `11.0`.
4. Replace `TARGET` in each command with the target from the table.
5. Install the target and the installer tools for your system.
6. Build the packages.

```text
rustup target add TARGET
python tools/package_release.py binary --target TARGET --installer
```

For the portable archive alone, run the command without `--installer`.
The default output folder is `.scratch/dist`.
The tool runs Cargo with the channel from the source archive.
For a development build, the tool sets `POLISHED_MAP_DEV_COMMIT` to the source commit.
For a stable build, it removes that variable from the build environment.
The tool rejects a different channel or workspace version.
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
The application ID is `io.github.vulcandth.PolishedMapNG`.
The branch is `stable` or `development`. It must match the Linux archive.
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
7. For a stable release, tag the approved commit with `v` and the workspace version. Select **Latest** on GitHub.
8. For a test release, select **Pre-release**. Use the `dev-` tag prefix only for development builds.
9. Verify the draft before publication. Include the nine platform downloads, complete source and ten checksum files.
10. After publication, test the public download links. Examine the results of **Check for Updates**.

### Announce a stable release

The optional [announcement workflow](../.github/workflows/announce.yml) uses the GitHub
[release publication event](https://docs.github.com/en/actions/reference/workflows-and-actions/events-that-trigger-workflows#release).
Only public stable releases with a tag such as `v1.1.0` qualify.
Development packages, pre-releases, commits, pull requests and issues do not send messages.

1. Get the webhook URL from the channel administrator.
2. Add `PRET_POLISHED_MAP_WEBHOOK_URL` to the [repository secrets](https://docs.github.com/en/actions/how-tos/write-workflows/choose-what-workflows-do/use-secrets).
3. Use the URL as its value. Keep the URL out of files, issues and logs.
4. After publication, check the workflow result and the channel before a retry.

Without the secret, the workflow sends no message.
The [Discord webhook](https://docs.discord.com/developers/resources/webhook#execute-webhook) receives only the version and release link.
The message disables mentions.
