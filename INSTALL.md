# Install Polished Map NG

Open [GitHub Releases](https://github.com/vulcandth/polished-map-ng/releases).
For the stable version, select the release marked **Latest**.
For a test build, select a release marked **Pre-release**.
Select a package for your computer. The table gives the last part of each filename.

| System | Installer or disk image | Portable archive |
|---|---|---|
| Windows x64 | `windows-x64-setup.exe` | `windows-x64.zip` |
| Linux x64 | `linux-x64.deb` or `linux-x64.flatpak` | `linux-x64.tar.gz` |
| macOS on Apple Silicon | `macos-arm64.dmg` | `macos-arm64.zip` |
| macOS on Intel | `macos-x64.dmg` | `macos-x64.zip` |

Use your own copy of the game project.
The packages contain the editor, the `polished-map` command-line tool and the documentation.
See the [test guide](docs/testing.md) for the checks on a new installation.

## Download checksum

1. Download the package and its `.sha256` file to the same folder.
2. Open a terminal in that folder.
3. In the applicable command, replace `FILE` with the full package filename.
4. Run the command.
5. Before you open the package, compare the result with the table.

| System | Command | Correct result |
|---|---|---|
| Windows PowerShell | `(Get-FileHash -Algorithm SHA256 -LiteralPath 'FILE').Hash` | The value is the same as the first field in `FILE.sha256`. Ignore letter case. |
| Linux | `sha256sum -c FILE.sha256` | `OK` |
| macOS | `shasum -a 256 -c FILE.sha256` | `OK` |

If the values differ, do not use the file.
Check the signature status in the release notes.
The Windows packages have no publisher certificate.
Mac applications have an ad hoc signature without Apple notarization.
If local policy prevents installation, see [Build from source](#build-from-source).

## Windows

1. Close the editor before an installation or update.
2. Run the Setup file for your account.
3. Select the optional desktop shortcut if necessary.
4. Start **Polished Map NG** from the Start menu.

For a portable copy, extract the ZIP file. Run `polished-map-ng.exe` in the extracted folder.
If Windows reports a missing `VCRUNTIME140.dll`, install the [Microsoft Visual C++ x64 runtime](https://learn.microsoft.com/en-us/cpp/windows/latest-supported-vc-redist).
To remove the installed editor, use **Settings → Apps**.

## macOS

1. Open the disk image.
2. Drag **Polished Map NG** to **Applications**.
3. For the command-line tool and guides, also copy **CLI and documentation** to your Mac.
4. Eject the disk image.
5. Open **Polished Map NG** in **Applications**.

For a portable copy, extract the ZIP file. Open `Polished Map NG.app`.
The application bundle specifies macOS 11 as the minimum version.
See [Mac compatibility tests](https://github.com/vulcandth/polished-map-ng/issues/28) for test results on older systems.
To remove the editor, quit the application. Move `Polished Map NG.app` to the Trash.
Remove the separate CLI and documentation folder if you no longer need it.

## Linux

Use an X11 or Wayland desktop with a graphics driver and fonts.
The portable build uses Fontconfig and libxkbcommon. X11 also uses `libxkbcommon-x11.so.0`.
The optional update check uses `/usr/bin/curl`.

### Debian package

Replace `FILE.deb` with the package filename. Run this command in the download folder.

```sh
sudo apt install ./FILE.deb
```

Start **Polished Map NG** from the desktop menu or run `polished-map-ng`.
The guides are in `/usr/share/doc/polished-map-ng`.
To remove the package, run `sudo apt remove polished-map-ng`.

### Portable archive

Extract the `.tar.gz` archive. In the extracted folder, run `./polished-map-ng`.
The archive includes a desktop entry and a PNG icon.
Extraction does not install the desktop entry or change file associations.

### Flatpak

Install Flatpak. Configure the Flathub user remote for the Freedesktop 25.08 runtime.
The application bundle comes from GitHub.
It uses the home folder for related project files and the network for manual update checks.
See [Flatpak permissions](docs/releases.md#linux-flatpak).

Replace `FILE.flatpak` with the package filename. Run these commands in the download folder.

```sh
flatpak install --user --bundle ./FILE.flatpak
flatpak run io.github.vulcandth.PolishedMapNG//stable
```

For a development bundle, replace `//stable` with `//development`.
To remove the stable application, run `flatpak uninstall --user io.github.vulcandth.PolishedMapNG//stable`.

## Updates

On the first start with the new application ID, the editor uses the [initial settings](docs/preferences.md#settings-file).
It does not import preferences or recent files from development builds with the previous ID.
The change keeps your old settings files and project files in place.

To change from a development build to a stable release, download and install the stable package manually.
Close the editor before you replace an installation.
For a portable package, extract the new version into an empty folder.
To remove a portable copy, first move any projects out of its folder.
Then delete the folder that contains the extracted application.

Select **Help → Check for Updates** to search GitHub for releases.
Stable builds check for stable releases. Development builds check for development releases.
**Download** saves an archive or Flatpak for your system.
Select a new filename. The editor checks the SHA-256 digest before it saves the package.

Install the update manually. For Setup, Debian packages and disk images, use the [release page](https://github.com/vulcandth/polished-map-ng/releases).

## Build from source

For a release source archive, use [REBUILD.md](REBUILD.md).
For a Git checkout, install [rustup](https://rustup.rs/) and the tools for your platform.
[rust-toolchain.toml](rust-toolchain.toml) specifies the toolchain. `Cargo.lock` specifies the dependency versions.

- **Windows** — Install the Visual Studio Build Tools with **Desktop development with C++** and a Windows SDK.
  Use the MSVC toolchain. Keep the path to the source folder short.
- **macOS** — Run `xcode-select --install` to install the command line tools.
- **Linux** — Install a C++ compiler, pkg-config, fonts and the display libraries.
  The following commands include the Ubuntu 24.04 test dependencies.

```sh
sudo apt-get update
sudo apt-get install -y build-essential pkg-config libxkbcommon-dev libxkbcommon-x11-0 libwayland-dev libx11-dev libxcursor-dev libxi-dev libxrandr-dev libgl1-mesa-dev fonts-liberation xvfb xauth
```

In the repository root, examine the toolchain version. Build the editor and the command-line tool.

```text
rustup show
cargo build --release --locked -p polished-map-gui -p polished-map-cli
```

Cargo puts the executables in `target/release` by default.
You can also run each tool with Cargo.

```text
cargo run -p polished-map-gui --bin polished-map-ng --locked --
cargo run -p polished-map-cli --locked -- --help
```

To open a map at startup, add its path after `--` in the first command.
See the [editing guide](docs/usage.md), [CLI guide](docs/cli.md) and [contributor guide](CONTRIBUTING.md).
