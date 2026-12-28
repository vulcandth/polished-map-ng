# Releases and distribution

Development packages are not parity or production releases. Native acceptance
and final delivery gates remain open in the [roadmap](roadmap.md). The links below
identify published builds; later source/CI artifacts are not automatically releases.

## Development packages

| Application | Development build | Source revision | Tester guide |
|---|---|---|---|
| Polished Map NG | [December 28 editor review](https://github.com/vulcandth/polished-map-ng/releases/tag/dev-2026-12-28-editor) | [Tagged source](https://github.com/vulcandth/polished-map-ng/tree/dev-2026-12-28-editor) | [Tester guide](testing-unified.md) |
| Fixed master | [November 7](https://github.com/vulcandth/polished-map-ng/releases/tag/dev-2026-11-07-618aefd) | `618aefd47f29bd6b0025ff3db6d0faf5a1e5c454` | [Master](testing.md) |
| Fixed plusplus | [November 7](https://github.com/vulcandth/polished-map-ng/releases/tag/dev-plusplus-2026-11-07-618aefd) | `618aefd47f29bd6b0025ff3db6d0faf5a1e5c454` | [Plusplus](testing-plusplus.md) |

Current NG builds offer [installers and portable downloads](../INSTALL.md#install-or-run-a-portable-build),
matching complete source and SHA-256 files. Windows x64 has per-user Setup
and a ZIP. Linux x64 has a Debian package, Flatpak and tarball. Apple Silicon
and Intel Macs each have a disk image and an app-bundle ZIP.
See [platform prerequisites and verification](testing.md). Older release narratives
remain in Git history and [GitHub release notes](https://github.com/vulcandth/polished-map-ng/releases).

<a id="unified-development-packaging"></a>

## Polished Map NG development packaging

The binary workflow sets `POLISHED_MAP_DEV_COMMIT` to the packaged revision.
Help checks published NG development builds on demand using system curl
and GitHub Releases. Builds without that variable check stable numeric
version tags only. The optional download checks size and SHA-256 against
GitHub metadata and refuses to replace an existing file.

The Linux x86-64 development build also has a [Flatpak bundle](#linux-flatpak).
Use the [current tester checklist](testing-unified.md) for the map, collision,
menu and native input checks. The [editing gestures](compatibility.md#editing-gestures)
and [display color comparison](compatibility.md#display-color-accuracy) document
which checks ran automatically.

See [shared editor controls](compatibility.md#shared-editor-controls),
[dialog readability](compatibility.md#dialog-readability),
[icon checks](compatibility.md#high-dpi-command-icons),
[Help and blockset review](compatibility.md#help-and-blockset-review)
and [Mac checks](compatibility.md#editor-and-mac-review) for automated
evidence and outstanding human verification.

The November 15 build came from `main` at `7b3fd7a`. It restored the
original Help with targeted corrections, uses the supplied single-tree icons,
retains the last-used automatic palette independently of theme, and adopts the
`polished-map-ng` executable and shorter archive/extraction paths. Its
[full CI](https://github.com/vulcandth/polished-map-ng/actions/runs/43752273138)
and all five [source/platform packaging jobs](https://github.com/vulcandth/polished-map-ng/actions/runs/43752273043)
passed. All four binaries were built offline from the accompanying source archive.
Source/archive contents, uploaded asset digests, licenses, executable architectures,
Windows icon frames/extraction paths, macOS bundle metadata/signatures and Linux
launcher assets were verified. See the [archive audit](#initial-release-archive-audit).
Human native acceptance remains open, and general aesthetic matching is deferred.

## Plusplus development packages

Master and plusplus were built from the same shared-source revision with separate
launchers, settings and macOS identities. The November 7 review fixes passed
[shared CI](https://github.com/vulcandth/polished-map-ng/actions/runs/42426696741),
[master packaging](https://github.com/vulcandth/polished-map-ng/actions/runs/42426711300)
and [plusplus packaging](https://github.com/vulcandth/polished-map-ng/actions/runs/42426713272).
All platform archives and matching source passed identity/hash/license checks;
packaged CLI smoke checks and macOS ad-hoc signature verification passed on their
build hosts. This does not close either launcher's native parity gates.

## Creating a development package

The [manual workflow](../.github/workflows/development.yml) creates complete source
and builds all four targets **offline from that archive**. It builds a single
NG application and CLI. Historical packages above remain available for reference.
BUILD-INFO records the source commit and timestamp, toolchain, build host,
target, source archive and signing status.
Run the [rebuild/packaging commands](rebuild.md) from a clean, committed checkout.

Each candidate must pass CI and package checks before publication as a prerelease.
Verify archive contents, hashes, source identity, executable modes/architecture,
notices, Windows resources, macOS bundle metadata and native CLI smoke checks.
Publish matching source and binaries together; do not mark development builds
latest stable. Windows packages have no publisher certificate; macOS has local
ad-hoc signatures only, without Developer ID signing or notarization.

### Installer checks

The [installer builders](../tools/installers) use the same staging directory
as each portable archive. The portable builds remain available, including
through the editor's existing update check.

- Windows uses [Inno Setup](https://jrsoftware.org/isinfo.php) by Jordan Russell
  and Martijn Laan. CI verifies the compiler download against its pinned
  SHA-256, installs twice on a clean runner, checks Start and desktop shortcuts,
  compares installed files with the ZIP and runs the CLI. Removal must leave
  a separately created user file alone.
- The Debian package shares its [Linux file layout](../tools/package_files.py)
  with the Flatpak. CI validates the desktop entry, installs the package with
  APT, checks installed files and the CLI, then removes the package. A source
  timestamp orders development builds before a stable release of that version.
- Each Mac job verifies and mounts its disk image read-only, compares every
  file with the staged app, CLI and notices, checks the Applications link,
  verifies the app signature and runs the CLI from the mounted volume.

These checks leave interactive installation, desktop launch and native
acceptance with [human testers](testing-unified.md).

### Binary content policy

Binaries ship one selected GUI launcher (a bundle on macOS), the headless CLI,
BUILD-INFO, TESTING, INSTALL and REBUILD, the editing/menu/preferences/CLI and
tester guides, project/asset/vendor attribution, complete applicable license
texts and a dependency notice inventory. Fonts, Help and UI images are embedded;
no loose runtime asset tree is needed. macOS bundles also carry their ICNS icon;
Linux packages include an optional desktop-entry template and launcher PNG.
Shared supplemental license texts are
stored once under `LICENSES/dependency-supplements`; each inventory record points
to those paths relative to `LICENSES`. The record's `notices` paths are relative
to `LICENSES/dependencies/NAME-VERSION`.
The packager includes license files declared in Cargo manifests and searches
for notices even under source and test directories. A shared filename check keeps
documents such as `COPYING.LIB` and `tests/COPYRIGHT` while excluding source
modules and screenshots that happen to start with the same words.
The [notice check](dependencies.md#continuous-license-checks) runs during CI
and source packaging before the platform builds and again for each binary package.

Internal roadmap, design/compatibility evidence, test fixtures, screenshots,
source code, tools and build caches do not belong in binary archives. User help
links to shipped documents work offline; links to source-only documents are
rebased to the exact commit on GitHub. Project notice text is preserved with
only those link destinations adjusted; dependency and license text bytes remain
unchanged. The complete source archive retains the originals, the full locked
dependency sources, patch records, development tools and rebuild instructions.
It also retains the specifically authorized README screenshot with attribution.
That is not authorization to bundle game-project fixtures.

Packaging from Git rejects a dirty working tree. Fresh packages always use NG. Binary packages built from the source archive inherit its
commit/profile. Source repackaging from an extracted archive is rejected so a
containing Git checkout cannot silently supply unrelated source. Mac bundle
versions come from the workspace manifest. The
[package regressions](../tools/test_development_package.py) check the explicit
content policy, offline links, immutable source links, notice hashes, dependency
selection, profile identity and executable modes. The production notice graph
uses Cargo's [normal and build edges](https://doc.rust-lang.org/cargo/commands/cargo-tree.html#feature-unification),
without all-feature/test expansion. This is a conservative attribution inventory,
not a claim that every selected crate contributes machine code to the executable.

### Initial-release archive audit

The November 12 review found internal/test-only documentation, broken local help
links and redundant license copies in the November 11 binaries. It also restored
explicit vendor adaptation notices: the complete SCTK MIT terms were already
present elsewhere, but their adaptation notice/link was missing. The current
package policy fixes these issues without removing corresponding source.

The completed [R3 review](roadmap.md#initial-release-review) established the package
policy. It was reverified for the published November 15 development build at
`7b3fd7a16b3fc46a4d17872d44dda0d72f45ba18`, with the successful CI and packaging
runs linked above. This is a tester release, not initial-release acceptance.

| Verified target | Files | Dependency notice records | Compressed bytes | Support bytes excluding GUI/CLI executables |
|---|---:|---:|---:|---:|
| Windows x86-64 | 454 | 232 | 10,141,612 | 2,636,907 |
| Linux x86-64 | 585 | 308 | 11,451,351 | 3,211,920 |
| macOS Apple Silicon | 444 | 229 | 8,599,653 | 2,532,967 |
| macOS Intel | 444 | 229 | 9,465,953 | 2,532,967 |

Independent inspection checked each archive's SHA-256, BUILD-INFO, selected
launcher, native executable architecture/modes, explicit content allowlist,
offline help links, exact curated/dependency license bytes and supplemental
notice hashes. Test-only notice entries and internal documentation are absent.
All ten uploaded archives/checksum files match their local SHA-256 digests.
The packaged Windows CLI inspected a synthetic two-block map, and all seven
embedded icon frames match the selected artwork. Packaging ran each platform's
CLI on its build host; both macOS jobs verified their ad-hoc signatures. Developer ID
signing and native user acceptance remain separate gates. These archive sizes
measure distribution overhead, not application memory use.

The corresponding source contains 23,255 files (496,624,221 bytes unpacked).
Its 968 tracked files match the commit exactly; all 460 registry source packages
were checked against their lockfile archive checksums and individual file hashes.
Generated offline Cargo configuration, BUILD-INFO and the exact copied REBUILD
instructions account for the additional non-registry files. Complete source,
lockfile, licenses and relink instructions remain available together; registry
sources are deliberately retained for offline rebuilding.

## Final release gate

Before a parity/production release:

- Close applicable compatibility/native/clean-machine gates, including minimum OS
  claims and both Mac architectures. Keep deferred aesthetics separate from
  functional acceptance. macOS bundles now include icon metadata; human shell
  display and high-DPI acceptance remain P2 work.
- Retain project/upstream attribution, LGPL v3 and GPL v3 texts, and applicable
  dependency/asset notices. Keep the [original-artwork rights limits](assets.md)
  visible; attribution does not independently establish third-party permission.
- Publish matching complete source with Cargo.lock, toolchain, all registry
  sources, native patches/manifests, original/converted UI assets and rebuild/relink
  instructions. Preserve the root Cargo patch table and verify an offline rebuild.
- Verify source assets using `artwork_assets.py`, `application_assets.py`, `icon_assets.py`, `font_assets.py`
  and `help_assets.py`; verify patches using `vendor_sources.py`. Retain source
  inventories, original Help, font/FLTK/Fugue/SCTK terms and modification notices.
  Binary packages retain embedded assets and notices under the policy above;
  game-project fixtures are excluded from both, except the authorized README image
  in source documentation.
- Verify all four archives and checksums, packaged CLI, Windows multi-size icon
  resources, executable permissions and macOS bundle metadata. Record the actual
  tested OS/architecture and signing status. Never claim signing/notarization that
  has not occurred.

## Development binary size

Release builds use thin LTO, one codegen unit and symbol stripping, as configured
in [Cargo.toml](../Cargo.toml). Source bundle size, executable size and process
memory measure different things. The archive audit above measures packaging;
it does not establish runtime savings.

### November 9 unified footprint investigation

The published Windows `66ca4b6` unified executable is 19,182,080 bytes
(18.29 MiB): PE sections contain 13,565,952 bytes of machine code and
5,209,600 bytes of read-only data, with the rest in unwind/resource/relocation
sections and headers. The release profile already uses thin LTO, one codegen
unit and symbol stripping. This is not an accidentally distributed debug build.
Rust dependencies, egui/eframe, wgpu, shader translation, platform adapters and
bundled fonts contribute to the linked executable. These section sizes do not
attribute an exact number of bytes to each dependency. Both format adapters
share one GUI stack; the unified binary does not embed two independent apps.

The reported 165 MB versus 14.9 MB process memory is not yet a controlled
measurement. The newer GPU renderer introduces driver/resource allocations,
font atlases and rendering caches absent from the original FLTK design. Resident
memory, private committed memory and GPU memory are different measurements;
a single Task Manager reading does not establish a leak or an exact breakdown.

The small review change selects wgpu 30.0.1
[`MemoryHints::MemoryUsage`](https://docs.rs/wgpu/30.0.1/wgpu/enum.MemoryHints.html),
keeping every backend and the existing limits. In wgpu-hal's allocator policy,
initial device/host block sizes change from 128/64 MiB to 8/4 MiB. Those are
allocation-policy parameters, **not measured process savings**; some backends
ignore the hint. No before/after resident-memory or latency result is claimed.
Human testing should compare the same release configuration, project, map and
window size on one machine, after idle and after repeated map changes.

The current block renderer also uploads one 32×32 texture per block. An atlas
is a concrete profiling candidate for reducing per-texture overhead, but is not
part of this small policy change.

Further work, if warranted by measurement, is a dependency size profile and a
comparison of size-oriented compiler optimization against render/edit speed.
Changing renderer, removing backends or deleting font coverage is deferred;
compatibility takes priority over matching the original executable size.

## Linux Flatpak

NG provides an additional x86-64 development bundle. Install Flatpak and
configure the Flathub user remote for the Freedesktop 25.08 runtime.
Verify the matching checksum in the download directory, then run the
following commands with the downloaded filename.

```sh
flatpak install --user --bundle ./polished-map-ng-dev-REVISION-linux-x64.flatpak
flatpak run io.github.vulcandth.PolishedMapNG//development
```

Install a subsequent bundle the same way. NG publishes the app on GitHub.
Flathub supplies the runtime only. The app uses Wayland or fallback X11,
IPC and graphics acceleration, network access for manual update checks,
and read/write home access for projects whose maps reference sibling files.
Keep projects outside hidden Flatpak configuration directories.

[Packaging](../tools/flatpak_bundle.py) verifies the Linux archive, stages
both binaries, license inventory, guides, icon and desktop entry, then
exports and reimports the bundle. To reproduce, run
`python3 tools/flatpak_bundle.py .scratch/dist` with the single Linux NG
archive and its checksum, Python 3.12, Flatpak and OSTree. Use the same
[matching source and rebuild procedure](rebuild.md) as the tarball.
