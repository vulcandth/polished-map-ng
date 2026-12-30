# Rebuild and relink Polished Map NG

## Get the matching source

1. Find `source_archive` and `commit` in the binary package file `BUILD-INFO.json`.
2. Get that source archive and its `.sha256` file from the [same release](https://github.com/vulcandth/polished-map-ng/releases).
3. [Compare the download checksum](INSTALL.md#download-checksum).
4. Extract the source archive into a new folder.
   On Windows, use a short path such as `C:\src\pmng`.
   A long output path can cause [linker error LNK1104](https://learn.microsoft.com/en-us/cpp/error-messages/tool-errors/linker-tools-error-lnk1104?view=msvc-170#paths-that-are-too-long).
5. Compare `commit` in the two `BUILD-INFO.json` files. Use the source with the same commit.

The source archive includes the Rust workspace, lockfile, toolchain specification, license files, assets and package tools.
It contains the registry sources in `third-party/`.
`.cargo/config.toml` directs Cargo to those sources.
The patch table in `Cargo.toml` selects the modified native libraries in `vendor/`.
Keep those patches for a build with the same platform behavior.

## Build without a network

1. Install the [platform tools](INSTALL.md#build-from-source) and the Rust toolchain in `rust-toolchain.toml` before you disconnect.
2. Open a terminal in the extracted source folder.
3. Check `development` in `BUILD-INFO.json`.
   For a stable build, leave `POLISHED_MAP_DEV_COMMIT` unset.
   For a development build, set it to the full value of `commit` in that file.
4. Run the build.

```text
cargo build --offline --locked --release -p polished-map-gui -p polished-map-cli
```

The default output folder is `target/release`.
The editor is `polished-map-ng`. The CLI is `polished-map`. On Windows, each name has an `.exe` extension.
A different compiler, operating system or SDK can change the binary bytes.

## Relink a modified library

1. Change the library source in `crates/core` or `crates/project`.
   To use a replacement library, change the applicable workspace dependency path.
2. If the dependency graph changes, update the lockfile with Cargo.
   For an offline build, supply a local copy of each new dependency.
3. Repeat the build command. Cargo links the modified libraries into the executables that use them.
4. Test the new executables with a project copy.

For a local Mac application, replace `Polished Map NG.app/Contents/MacOS/polished-map-ng` in a copy of the bundle.
Apply an ad hoc signature from the folder that contains the copy.

```sh
codesign --force --sign - "Polished Map NG.app"
codesign --verify --deep --strict "Polished Map NG.app"
```

You can build and relink without a publisher key or Git checkout.
See the [code license](LICENSE.md) and [notices](NOTICE.md).

## Create packages

Use the [release procedure](docs/releases.md#build-the-packages) for a new source archive or platform package.
For a source package, use a clean Git checkout.
For a binary package, you can also use the extracted source from the same commit.
The package tool selects the channel from the source archive.
Identify packages from changed source as modified builds.
