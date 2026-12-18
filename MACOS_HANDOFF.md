# Polished Map NG · macOS handoff

**Start with the packaged editor on the available Mac.** Establish a baseline with
[#28](https://github.com/vulcandth/polished-map-ng/issues/28), then investigate
[#146](https://github.com/vulcandth/polished-map-ng/issues/146) and
[#94](https://github.com/vulcandth/polished-map-ng/issues/94). Most other fixes
already shipped. Reproduce a failure before changing them.

## Brief for the next agent

> Read this handoff, [AGENTS.md](AGENTS.md), the [review guide](docs/review.md),
> [roadmap](docs/roadmap.md) and [Mac checklist](docs/testing-unified.md#mac-checks).
> Refresh the issues, including comments and images. Work through the open,
> pre-release Mac issues you can reproduce and verify on this machine. Fix shared
> causes wherever they occur, add regression coverage and report the remaining
> hardware and human checks. Ask the maintainer about ambiguous design choices.

Use this branch as a reference. Start implementation from current `origin/main`
in a fresh clone. Keep the handoff out of product changes.

```sh
gh repo clone vulcandth/polished-map-ng
cd polished-map-ng
git fetch origin
mkdir -p .scratch
git show origin/codex/macos-handoff:MACOS_HANDOFF.md > .scratch/MACOS_HANDOFF.md
git switch -c codex/macos-review origin/main
git log -1 --oneline
gh issue list --state open --limit 200 --search='-label:post-release'
gh issue view 146 --comments
```

Read each linked issue in a browser for the attachments. Distinguish the original
failure, desired mockup and current implementation. Check related closed issues
before filing a new one. The issue list below is a snapshot, so check for newer
commits, reports and label changes first.

## What the last pass established

- The December 18 audit ended with 40 open issues. Of those, 21 were deferred,
  17 had Mac work below, [#17](https://github.com/vulcandth/polished-map-ng/issues/17)
  was Linux-specific and [#70](https://github.com/vulcandth/polished-map-ng/issues/70)
  concerned launch announcements. Leave deep features such as `paletteswap`, new
  themes and original-font matching deferred.
- [The editor development release](https://github.com/vulcandth/polished-map-ng/releases/tag/dev-2026-12-18-editor)
  came from [3f2adbbe](https://github.com/vulcandth/polished-map-ng/commit/3f2adbbed0588c5c7b6cfc60641717c57f00e6e1).
  [CI](https://github.com/vulcandth/polished-map-ng/actions/runs/50389539572)
  and [packaging](https://github.com/vulcandth/polished-map-ng/actions/runs/50389580469)
  passed for Intel and Apple Silicon. The Windows pass covered workspace tests,
  visual tests and pinned project checks. AppKit focus, actual input delivery,
  installed fonts and Finder behavior still need native evidence.
- Earlier reports established basic launch, editing and trackpad scrolling on
  macOS 11 and working system menus and Help search on Retina. Preserve those
  behaviors. The old Intel startup and Print failures need a current retest.
- Maintain one editor for both storage models. Keep format-specific storage rules,
  keyboard conventions and licensed artwork intact. The prior release request
  was fulfilled. Leave publication of another build to a new maintainer request.

## Reproduce on a Mac

Record `sw_vers`, `uname -m`, chip/GPU, actual display scale, input device and
theme. Check whether the terminal is translated under Rosetta. Choose the
hardware-native package. An Intel binary under Rosetta cannot establish behavior
on the older Intel GPU. Use a clean test account if possible to isolate preferences.

Run this in a shell on Apple Silicon. On Intel change `arm64` to `x64`.
The development bundle is ad-hoc signed. Keep system protections intact and
record any launch refusal separately from editor startup errors.

```sh
(
  set -e
  zip=polished-map-ng-dev-3f2adbbe-macos-arm64.zip
  out=$(mktemp -d)
  echo "$out"
  cd "$out"
  gh release download dev-2026-12-18-editor -R vulcandth/polished-map-ng \
    -p "$zip" -p "$zip.sha256"
  shasum -a 256 -c "$zip.sha256"
  ditto -x -k "$zip" unpacked
  app="unpacked/polished-map-ng/Polished Map NG.app"
  codesign --verify --deep --strict "$app"
  open "$app"
)
```

For source work use Xcode Command Line Tools, rustup with the
[pinned toolchain](rust-toolchain.toml) and Python 3.12 as in CI.
See [installation](INSTALL.md) and [rebuild instructions](docs/rebuild.md).
From the repository root, prepare **whole project copies** to preserve discovery
and relative paths. Keep the [pinned originals](upstream.lock.toml) pristine.

```sh
python3 tools/fetch_project_fixtures.py
sample=$(mktemp -d .scratch/mac-projects.XXXXXX)
cp -R .reference/pokecrystal .reference/polishedcrystal "$sample/"
echo "$PWD/$sample"
```

Open `pokecrystal/maps/CherrygroveCity.blk` and
`polishedcrystal/maps/CherrygroveCity.ablk` from the printed directory.
Alternate between them in one session. Try cancel, save, reopen and undo where
applicable. Compare changed files to the originals. Never commit fixtures,
system fonts, personal paths, private exports or unsanitized screenshots.

## Native work queue

### First pass and investigations

| Issue | What to do and what to preserve |
| --- | --- |
| [#28](https://github.com/vulcandth/polished-map-ng/issues/28) · Startup and Print | Launch normally without environment overrides. Check Metal startup, open/save, trackpad, clipboard, dialog focus and preferences after restart. On a map with visible events, try Print → Copy and Export with Events off, then on. Inspect both images for readable labels. The historic failure was missing bold monospace. Record the resolved font on failure. Repeat on older Intel and current Apple Silicon where available. |
| [#146](https://github.com/vulcandth/polished-map-ng/issues/146) · Text services | Compare Edit → Start Dictation and Emoji & Symbols on the canvas, in a real field and immediately after closing Help Find. Inspect the key window, first responder, IME state and egui focus. Check whether hidden fields receive input using harmless text. An OS-inserted menu item alone does not establish stale focus. Preserve active-field services and Help search. Avoid microphone activation, global defaults and menu-index or title tricks. |
| [#94](https://github.com/vulcandth/polished-map-ng/issues/94) · Body text | Compare About, ordinary labels and mixed text with native regular text at the same scale on macOS 11 and newer. The bold title only illustrates letter shapes. Record selected face, fallback, size, tracking, weight and rasterization before tuning. Check clipping, hit areas and fallback when the face is missing. Preserve Windows lookup. |

### AppKit menus and dispatch

Check with no document, a loaded map, text focus, a modal, then focus returned
to the editor. Compare the menu, keyboard and toolbar. A disabled command must
stay disabled. Each active gesture should execute exactly once.

| Issue | Check in the packaged app |
| --- | --- |
| [#38](https://github.com/vulcandth/polished-map-ng/issues/38) · System menus | Verify one native menu bar, application name, About and credits, enabled and checked state, Help search, window switching and command routing. |
| [#144](https://github.com/vulcandth/polished-map-ng/issues/144) · Tabs | The app opts out of automatic tabbing. Look for tab strips and unsupported tab actions in View on editor and child windows. Record the existing system preference. Avoid changing global settings. |
| [#145](https://github.com/vulcandth/polished-map-ng/issues/145) · Menu alignment | Decorative icons were removed from native commands. Compare the left edges of Undo, Copy Block and Swap Block. Preserve View selection marks, Help search and toolbar artwork. |
| [#89](https://github.com/vulcandth/polished-map-ng/issues/89) · Resize | Reopened for native confirmation. ⌘E opens Resize Map. ⇧⌘E invokes Events. Check the advertised shortcut, actual dispatch and disabled states. |
| [#90](https://github.com/vulcandth/polished-map-ng/issues/90) · Quit | Use application Quit and ⌘Q. File should have no Exit or ⌥F4 hint. Try a clean document, unsaved edits and unexported palettes. Cancel must leave work intact without duplicate prompts or a queued quit. |
| [#91](https://github.com/vulcandth/polished-map-ng/issues/91) · Hide and Change | ⌘H hides. ⌘T and ⌘F edit Tileset and Roof respectively. ⇧⌘T opens Change Tileset and ⇧⌘F opens Change Roof. ⌘F in Help searches. Check focus after returning. |

### Real mouse and trackpad input

Earlier synthetic Control events missed the distinction between logical Command
and physical Control. Current [gesture tests](docs/compatibility.md#editing-gestures)
exercise Command with Control up. Verify what macOS actually delivers.

| Issue | Check on both projects where supported |
| --- | --- |
| [#149](https://github.com/vulcandth/polished-map-ng/issues/149) · Edit Block | Compare title, preview, placed IDs and attributes at the center and sheet edges. ⌘ places contiguous 2×2, ⇧⌘ places 4×4. ⌥⌘ places sequential 2−2 with rows going backwards, ⇧⌥⌘ places 4−4−4−4 in that order. Also try Command-drag to copy blocks, tiles and colors. |
| [#150](https://github.com/vulcandth/polished-map-ng/issues/150) · Hue replacement | In Edit Tileset and Edit Roof, ⌘-click one of several disconnected pixels of the same hue. All matches in that tile change. Check neighbors, preview, accept and undo. |
| [#151](https://github.com/vulcandth/polished-map-ng/issues/151) · Map replacement | ⌘-click replaces separated matching blocks once. Move before releasing, check for a trailing stroke and undo once. Repeat with Shift fill, Option swap, secondary pick, Shift-secondary Edit Block and Events. |

Try a quick click and a held click. Release modifiers before the button, then
make a plain edit. Compare physical Control-click with a secondary click.
Inspect press, movement and release events before altering translation. Keep
physical Control shortcuts intact. Check both same-frame and split-frame input
in tests, including which modifiers are sampled on press versus drop.

### Display, windows and artwork

| Issue | Check on the available displays |
| --- | --- |
| [#92](https://github.com/vulcandth/polished-map-ng/issues/92) · Shortcut symbols | Compare ⇧⌘R in the Rulers tooltip with in-window shortcut labels at both font sizes and in both themes. Check visible glyph centers. AppKit draws the system bar separately. |
| [#93](https://github.com/vulcandth/polished-map-ng/issues/93) · App switcher | The running app used to override the padded ICNS. Check ⌘Tab selection margins before and after opening Help. Compare macOS 11 and newer masking where available. |
| [#26](https://github.com/vulcandth/polished-map-ng/issues/26) · Shell icon | Inspect the supplied single cherry tree in Finder, Dock and the running app at small and large sizes. Preserve the artwork. Keep outstanding Windows and Linux checks separate. |
| [#27](https://github.com/vulcandth/polished-map-ng/issues/27) · Mixed DPI | Move parent and child windows between real displays. Check text, icons, popups, resizing and pointer-to-cell picking before and after the move. Separate display scale from map zoom. Record actual scales. Simulated 1×, 1.5× and 2× layouts cannot close mixed-display acceptance. |
| [#135](https://github.com/vulcandth/polished-map-ng/issues/135) · Updates | Move the owner, open Check for Updates, then drag the child while checking. It should center once and stay put when results arrive. Check link placement and Close beside Retry or Download at minimum size. Help keeps independent placement. |

## Where to investigate

Start with the [source map](docs/architecture.md#crate-and-module-layout-review)
and [native menu evidence](docs/compatibility.md#editor-alignment-and-native-menus).
GUI paths below are relative to [the editor](crates/gui/src/editor).

- **Menus and focus** — [AppKit adapter](crates/platform/src/app_menu.rs),
  [platform startup](crates/platform/src/lib.rs), `menus.rs`, `commands.rs`,
  `shortcuts.rs`, `frame.rs` and `dialog_host.rs`. Trace first responder and
  egui keyboard focus through modal transitions. Keep native callbacks on the
  main thread and queue commands for the editor to avoid reentrant dispatch.
- **Input** — [shared pointer handling](crates/gui/src/editor/pointer.rs),
  `asset_drag.rs`, `project_tests/gestures.rs`, `tileset_editor_tests.rs` and
  `drag_tests.rs`. Follow events back through egui-winit and winit in `vendor/`
  if the adapter sees unexpected modifier or button values.
- **Rendering** — `graphics_setup.rs`, `fonts.rs`, `menu_popup.rs` and `printing.rs`.
  Compare [UI font discovery](crates/project/src/native_fonts.rs) with
  [print font selection](crates/project/src/print_fonts.rs). A good screen
  font does not establish that Print can resolve a bold monospace face.
- **Windows and packaging** — `updates.rs`, `dialog_host.rs`, `artwork.rs` and
  [the packager](tools/development_package.py). Preserve the bundle identifier
  for settings continuity. Compare the first frame with the settled window.

When one screen fails, identify the shared rule. Search for equivalent code in
other commands, dialogs and editors. Consolidate duplicate paths immediately,
keep intentional platform differences and test a second affected feature.
Past misses include testing labels without dispatch, measuring control rectangles
without painted text, checking only the steady state and inspecting a static
asset without checking the running app. See the
[review examples](docs/review.md#transfer-a-lesson-between-features).

## Build and verify

For quick iteration use `cargo run --locked -p polished-map-gui --bin polished-map-ng`.
For Finder, menu, icon, preferences and update checks use a real bundle.
Quit other copies first. From a clean, committed revision, use a native Rust
host matching the hardware and the [development workflow](.github/workflows/development.yml).

```sh
(
  set -e
  target=$(rustc -vV | awk '/^host:/ {print $2}')
  echo "$target"
  export MACOSX_DEPLOYMENT_TARGET=11.0
  export POLISHED_MAP_DEV_COMMIT=$(git rev-parse HEAD)
  cargo fetch --locked
  cargo build --release --locked --target "$target" -p polished-map-gui -p polished-map-cli
  python3 tools/development_package.py binary --target "$target"
)
```

The packager signs and verifies the app and writes the ZIP to `.scratch/dist/`.
Unpack into a new directory as above. Repeat the failing interaction in the
rebuilt app and record the exact revision.

### Focused checks

Run the relevant filters and verify they selected tests. Use the fixtures above
for the last command. These historical test names cover the current editor.

```sh
cargo test -p polished-map-gui --locked --lib -- command gesture shortcut native_commands
cargo test -p polished-map-project --locked --lib -- --ignored installed_native_font installed_bold_faces --nocapture
cargo test -p polished-map-gui --locked --lib installed_native_fonts -- --ignored --nocapture
cargo test -p polished-map-cli --locked --test printing installed_print_fonts -- --ignored --nocapture

export POLISHED_MAP_POKERED="$PWD/.reference/pokered"
export POLISHED_MAP_POKEYELLOW="$PWD/.reference/pokeyellow"
export POLISHED_MAP_POKEGOLD="$PWD/.reference/pokegold"
export POLISHED_MAP_POKECRYSTAL="$PWD/.reference/pokecrystal"
export POLISHED_CRYSTAL_FIXTURE="$PWD/.reference/polishedcrystal"
cargo test -p polished-map-gui --locked --lib -- --ignored real_plusplus_ review_real_palette_warp_destinations pinned_projects --nocapture
```

### Before handing back code

Follow [CI](.github/workflows/ci.yml) and AGENTS.md. Inspect visual differences
before accepting any baseline changes. Check dependency and license gates if
the graph changes.

```sh
python3 tools/ui_conventions.py
python3 tools/native_features.py
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked --document-private-items
cargo test -p polished-map-gui --locked --features visual-tests -- --test-threads=1
git diff --check
```

## Evidence to return

Use one row per issue and environment. Distinguish automated results, native
observations and checks blocked on hardware or a human tester.

| Issue and commit | OS, CPU/GPU, scale, input, theme | Map, focus and exact action | Expected and observed, before and after | Test or cropped evidence | Still needed |
| --- | --- | --- | --- | --- | --- |
| #… | … | … | … | … | … |

Keep each GitHub report focused on one change. Update an existing report or
reopen an incomplete fix when appropriate. Include relevant cropped UI evidence
with captions distinguishing actual behavior from a mockup. Close only when
all acceptance criteria are supported. Record changes in the owning docs and
keep native acceptance gates U3, P1 and P4 with human testers. Restrict desktop
work to the authorized Mac checks. Report any missing Intel, Apple Silicon,
second-display or other-platform coverage explicitly.
