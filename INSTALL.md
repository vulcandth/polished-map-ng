# Building and running Polished Map NG

[Download development packages](docs/releases.md#development-packages)
for compatibility testing. See the [tester instructions](docs/testing-unified.md)
and [roadmap](docs/roadmap.md). Each download has a matching SHA-256 file.

The main application's display name is **Polished Map NG**. Its executable
is `polished-map-ng` (`.exe` on Windows). Existing settings are retained;
update shortcuts that point to the old executable name. On macOS, new packages contain `Polished Map NG.app`.

## Install or run a portable build

- **Windows x64.** Run the unsigned `-setup.exe` to install for your account.
  Setup adds a Start menu shortcut and offers an optional desktop shortcut.
  Close the editor before reinstalling. Remove it under Settings → Apps.
  For a portable copy, extract the ZIP and run `polished-map-ng.exe`.
- **macOS.** Choose `macos-arm64` for Apple Silicon or `macos-x64` for Intel.
  Open the DMG, drag **Polished Map NG** to Applications and eject the disk.
  Copy **CLI and documentation** separately if wanted. The ZIP contains
  the same app. The app is ad-hoc signed and has no Apple notarization.
- **Linux x64.** On Debian-based systems, use `sudo apt install ./FILE.deb`
  with the downloaded filename. Launch **Polished Map NG** from the desktop
  menu or run `polished-map-ng`. Remove it with `sudo apt remove polished-map-ng`.
  The CLI is `polished-map`. Guides and notices are under
  `/usr/share/doc/polished-map-ng`.

Linux users can also install the [development Flatpak](docs/releases.md#linux-flatpak)
or extract the tarball and run `./polished-map-ng` inside its folder.
Install curl for the optional update check. To update an installed copy,
download the new Setup, DMG or Debian package from the release page.

Linux archives also include `polished-map-ng.desktop` and `polished-map-ng.png`
for optional launcher integration. Before installing the desktop entry under
`~/.local/share/applications`, set its `Exec` to the quoted absolute executable
path followed by `%f`, and its `Icon` to the absolute PNG path. Alternatively,
place the executable on PATH and install the PNG as `polished-map-ng.png` under
`~/.local/share/icons/hicolor/256x256/apps`. Extracting the archive does not install
desktop entries or register file associations automatically.

## Prerequisites

Install Rust with rustup. The repository's [rust-toolchain.toml](rust-toolchain.toml)
selects the development toolchain, and `Cargo.lock` pins dependencies. The
workspace's minimum supported Rust version is checked separately in CI.

- Windows: install Visual Studio Build Tools with Desktop development with C++
  and a Windows SDK; use the MSVC Rust toolchain. The SDK resource compiler
  embeds the original multi-resolution application icon during the GUI build.
- macOS: install Xcode Command Line Tools (`xcode-select --install`).
- Linux: install a C/C++ toolchain, pkg-config, X11/Wayland development libraries
  and fonts. On Ubuntu 24.04, the CI dependency set is:

```sh
sudo apt-get update
sudo apt-get install -y build-essential pkg-config libxkbcommon-dev libxkbcommon-x11-0 libwayland-dev libx11-dev libxcursor-dev libxi-dev libxrandr-dev libgl1-mesa-dev fonts-liberation xvfb xauth
```

The Linux GUI needs a working X11 or Wayland desktop and graphics driver.
The X11 backend also loads `libxkbcommon-x11.so.0` at runtime; installing only
`libxkbcommon-dev` does not supply that separate library on a minimal system.
Installed-font discovery uses Fontconfig; headless rendering can instead accept
explicit font files. CI compilation/tests do not establish complete native desktop
compatibility on any platform.

## Build and run

From a local checkout of this repository:

```text
rustup show
cargo run -p polished-map-gui --bin polished-map-ng --locked --
cargo run -p polished-map-cli --locked -- --help
```

Pass an optional map path after `--` to open it at startup.

The Polished Map NG application detects storage from the map and selected tileset, uses
its own settings, and has no mode selector. Published packages include the
[tester guide](docs/testing-unified.md). Integrated/native acceptance
remains open in the [roadmap](docs/roadmap.md#3-unified-editor--in-progress).

For optimized binaries:

```text
cargo build --release --locked -p polished-map-gui -p polished-map-cli
```

Cargo places binaries under `target/release`. Open a project you supply; game
assets are not bundled. See the [editing guide](docs/usage.md) and
[CLI guide](docs/cli.md) for project options and commands.

## Development checks

Follow [AGENTS.md](AGENTS.md) for required checks. The normal workspace suite is:

```text
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo doc --workspace --no-deps --locked
```

For contributor navigation, add `--document-private-items --open` to the doc
command. CI also builds public and private documentation with `RUSTDOCFLAGS="-D warnings"`.
See [Rust API documentation](CONTRIBUTING.md#rust-api-documentation) for coverage
and writing conventions.

The GUI package defaults to the Polished Map NG launcher. License collection and its
pinned tools are documented in [dependency checks](docs/dependencies.md#continuous-license-checks).

Additional reference, real-project, visual, native-adapter and license checks are
defined in [CI](.github/workflows/ci.yml). Their fixtures and prerequisites differ
from the normal suite; see [compatibility evidence](docs/compatibility.md).
`python tools/fetch_project_fixtures.py` fetches the five immutable project
fixtures from `upstream.lock.toml` into ignored `.reference/` checkouts. It refuses
to change an existing checkout at another revision or with tracked edits. The
`real-project` CI job lists the environment variables and exact test commands.
Redistribution must also satisfy the [release requirements](docs/releases.md).

Native modal/settings and X11/Wayland protocol probes have different isolation
requirements. Use the exact commands and environments in [CI](.github/workflows/ci.yml)
and the [tool guide](tools/README.md). They do not replace integrated human
acceptance on real desktops.
