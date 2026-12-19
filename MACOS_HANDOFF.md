# Polished Map NG · macOS handoff

**Next, verify the merged editor on a Metal-capable Mac.** Start with
[#28](https://github.com/vulcandth/polished-map-ng/issues/28#issuecomment-7869956397) on the previously affected Intel hardware or a current Apple
Silicon Mac. Use a build that contains [PR #157](https://github.com/vulcandth/polished-map-ng/pull/157), merged
into `main` on December 19, 2026 as [`a323ea1d`](https://github.com/vulcandth/polished-map-ng/commit/a323ea1d2e853016c8a6d74099fad452ff64b49d).
The [December 18 download](https://github.com/vulcandth/polished-map-ng/releases/tag/dev-2026-12-18-editor)
at `3f2adbbe` predates these fixes. Use it only to reproduce the old behavior.
No new release was published in this pass.

This branch hosts the handoff only. Work from current `origin/main`. Read
[AGENTS.md](https://github.com/vulcandth/polished-map-ng/blob/main/AGENTS.md), the [review guide](https://github.com/vulcandth/polished-map-ng/blob/main/docs/review.md),
[roadmap](https://github.com/vulcandth/polished-map-ng/blob/main/docs/roadmap.md) and [Mac checklist](https://github.com/vulcandth/polished-map-ng/blob/main/docs/testing-unified.md#mac-checks).
All 17 Mac issues received evidence. They stayed open for the checks below.
Human acceptance remains with U3, P1 and P4.

## What changed and why

| Merged change | Failure and resolution |
| --- | --- |
| [`84ba8a93`](https://github.com/vulcandth/polished-map-ng/commit/84ba8a9355bba4f5f8faad019f529a80fdda7755) · Text and startup width | The Mac system face defaulted to optical size 28 when loaded from disk. AppKit used 17 at 13 pt. Matching that axis improved body text without changing weight, tracking or Print fonts. The last Roof button extended to 824.8 pt in an 800 pt window. First launch now uses 896 × 600. Saved sizes are respected. |
| [`b8d70fe1`](https://github.com/vulcandth/polished-map-ng/commit/b8d70fe16ccc7b0ec32b5c10a75f7c3fe4c6fea3) · Cherry tree icon | Icon Services placed the inset square inside another pale tile. Rounding the grass in the supplied artwork fills the tile and preserves the transparent outer margin for ⌘Tab. At 128 px the colored span grew from 70 to 101 px. Omitting two small 1× representations avoided banding in Apple's decoder. |
| [`9e2d7ed6`](https://github.com/vulcandth/polished-map-ng/commit/9e2d7ed69363b50c3d7967b322f58b5cd4d781c4) and [`2e227821`](https://github.com/vulcandth/polished-map-ng/commit/2e227821645afa220c721157213c246d4bb0ef48) · Idle dialogs | Repeated synthetic focus losses on a blocked parent and repeated title writes on a child each scheduled more frames. The input adapter now sends focus loss once. The dialog host updates a title only when it changes. Tests check that idle windows settle and a second modal still clears input. |
| [`76c81ef6`](https://github.com/vulcandth/polished-map-ng/commit/76c81ef6492367751e93e4d8285968b0e6328978) · Native menus and shortcuts | AppKit added Enter Full Screen beside the editor command. Using `toggleFullScreen:` on the editor's own target keeps a single guarded View action. The shared bindings drive dispatch, menu labels, tooltips and Help. A live AppKit probe checks the selector, modifiers, enabled state and command queue. |
| [`2b7e374e`](https://github.com/vulcandth/polished-map-ng/commit/2b7e374e43fefc14c4be1a7fcf25bed701067889) · Edit Block headings | At 13 pt, the block and hovered tile IDs could overlap by 5.3 pt. The old test checked only the selected ID. Both storage layouts reserve space for all three values. Edit Block, Edit Tileset and Edit Roof share clipped-name hints. |
| [`7cc29d92`](https://github.com/vulcandth/polished-map-ng/commit/7cc29d922c54f08b2088902701fd25d5fa623af9) · Check for Updates | Centering the requested client within the owner's frame left the visible window 16 pt low on a Mac with a 32 pt title bar. The host estimates the complete frame from the owner, then corrects for different child decorations only on opening. Help keeps its independent offset. |

**Shortcut decisions.** On macOS use ⌃⌘F for Full Screen, ⇧⌘Z for Redo,
⌘+ and ⌘− for individual zoom steps, and unshifted ⌘= for the existing
quick toggle. The plus key may arrive as Shift with Equals or Plus. Test
both forms. Windows and Linux retain F11, Ctrl+Y, `Ctrl+]` and `Ctrl+[`.
Keep the [menu reference](https://github.com/vulcandth/polished-map-ng/blob/main/docs/menus.md) aligned with dispatch.

## Evidence and limits

- **Intel Mac, macOS 26.7.4 (25G429).** Core i7-4790, AMD display device
  `1002:6610`, one 1920 × 1080 display at 1×, dark appearance. The December
  18 x64 archive passed SHA-256 and strict signature checks but exited before
  creating a window. wgpu reported `RequestAdapterError::NotFound` for Metal.
  There was no active Metal driver. Startup on supported Intel hardware
  remains unverified.
- **Local interaction.** A separate, untracked build used Apple's software
  OpenGL renderer. Computer Use delivered keyboard and mouse events through
  AppKit. This let us test routing, input and saved files in complete copies
  of both Cherrygrove projects. Production rendering is unchanged. Transient
  distortion during resizing and the appearance of outer corners need a
  Metal comparison before changing production drawing. Reuse one signed
  bundle where possible because a rebuild can trigger another file-access prompt.
- **Apple Silicon CI, macOS 26.7.3.** The [arm64 job](https://github.com/vulcandth/polished-map-ng/actions/runs/50506882559/job/155842315335)
  passed the native menu probe, modal ownership and restoration, five isolated
  preference startup and shutdown phases, and installed font checks. A person
  still needs to launch the distributed app and exercise Print and the Dock.
- **Regression and packaging.** All eight [PR jobs](https://github.com/vulcandth/polished-map-ng/actions/runs/50506882559)
  and all eight [branch jobs](https://github.com/vulcandth/polished-map-ng/actions/runs/50506842605) passed.
  See also the [merge checks](https://github.com/vulcandth/polished-map-ng/actions/runs/50510434744).
  The merged tree matches the reviewed head `7cc29d9`.
  Local build metadata records `028e3ad2`, whose Git tree is identical.
  Publishing the seven commits through GitHub changed their commit IDs.
  The stock Intel ZIP and matching offline source passed checksum checks.
  The app passed strict ad-hoc signature verification. Visual comparisons
  ran on Linux. Simulated scales cannot establish behavior across real displays.

## Native work queue

Each issue link opens the December 19 findings. Check for newer comments,
attachments and label changes before retesting. Resize, Quit, Hide and Command-click
worked locally. The historical Print font failure did not recur. Preserve
those paths unless a supported setup reproduces the reported problem.

### Startup, fonts and text services

| Report | Observed | Remaining check |
| --- | --- | --- |
| [#28](https://github.com/vulcandth/polished-map-ng/issues/28#issuecomment-7869956397) · Startup and Print | With Events off and on, both clipboard and exported 640 × 288 PNGs matched the release CLI byte for byte. Labels were readable. Menlo Bold resolved at face 1. Open, cancel, save, undo, reopen and isolated preference restarts worked. | Launch normally without renderer overrides on older Intel and Apple Silicon. Repeat Copy and Export on the same map with visible events. Record the GPU, font faces and any error. Check trackpad scrolling and settings after restart. |
| [#146](https://github.com/vulcandth/polished-map-ng/issues/146#issuecomment-7869674595) · Text services | AppKit showed Dictation and Emoji on the canvas, in Help Find and after Escape. The winit view stayed first responder. IME input ended when Find closed. Typing left the hidden query unchanged. Tests also reject late text and IME commits after Done. | Check direct service delivery to a real field and after dismissal. Preserve system Help search. Only change validation if a supported app-scoped mechanism is available. Avoid microphone activation, global defaults and filtering by title or index. |
| [#94](https://github.com/vulcandth/polished-map-ng/issues/94#issuecomment-7859850821) · Regular text | At 13 pt the first About credit measured 374.78 pt before and 424.34 after, versus 419.16 in AppKit. Installed and fallback font checks passed. | Compare regular labels and About at matching sizes on macOS 11 and Retina. Check glyph clipping, hit areas and the rightmost toolbar actions on first launch. |

### AppKit menus and dispatch

Check an empty editor, a loaded map, a real text field, a modal and the
return to the editor. Compare menu, keyboard and toolbar. Confirm each
enabled gesture runs once and disabled actions stay blocked.

| Report | Observed | Remaining check |
| --- | --- | --- |
| [#38](https://github.com/vulcandth/polished-map-ng/issues/38#issuecomment-7869865988) · System menus | One system bar, product name, About credits and a single visible Full Screen action. ⌃⌘F entered 1920 × 1080. The menu restored the original size and position. ⇧⌘? gave focus to AppKit search. | Select a native Help search result. Repeat fullscreen, Redo and both zoom actions with a packaged build and a modal. |
| [#144](https://github.com/vulcandth/polished-map-ng/issues/144#issuecomment-7869829025) · Tabs | With AppKit reporting In Full Screen and a process-only Always override, the editor, Help and Updates had no tab strip or unsupported View commands. Switching projects replaced the map. | Repeat with Manual and check window switching. Only the standalone preference probe covered Manual. Leave global preferences untouched. |
| [#145](https://github.com/vulcandth/polished-map-ng/issues/145#issuecomment-7869670984) · Alignment | Undo, Copy Block and Swap Block had zero indentation and no item image. Grid kept its mark and Night / Day changed the toolbar selection. | Visually compare their painted title insets in the native menu. |
| [#89](https://github.com/vulcandth/polished-map-ng/issues/89#issuecomment-7861600536) · Resize | ⌘E, menu and toolbar each opened one Resize Map dialog. ⇧⌘E selected Events once focus returned. A modal blocked both actions. | Confirm on the packaged app with and without a map. |
| [#90](https://github.com/vulcandth/polished-map-ng/issues/90#issuecomment-7869834244) · Quit | Application Quit and ⌘Q exited cleanly or showed a single warning for dirty maps and unexported palettes. Cancel preserved the edit and Undo restored the original. File had no Exit or ⌥F4 hint. | Repeat both paths on a supported Mac and check that a canceled quit never runs later. |
| [#91](https://github.com/vulcandth/polished-map-ng/issues/91#issuecomment-7869834854) · Hide and Change | ⌘H hid the app. ⌘T and ⌘F edited Tileset and Roof. ⇧⌘T and ⇧⌘F opened the corresponding Change dialogs. ⌘F in Help found text. | Verify return from Hide, disabled Roof without a selection and command routing with a physical keyboard. |

### Physical mouse and trackpad input

The [gesture tests](https://github.com/vulcandth/polished-map-ng/blob/main/docs/compatibility.md#editing-gestures)
distinguish logical Command from physical Control. Quick and held clicks reached
the Intel editor. Control-click and secondary pick worked. For the remaining
checks, release the modifier before the button while moving, then make a plain
edit. Compare press and drop modifiers and check the undo boundary.

| Report | Observed on both formats | Remaining check |
| --- | --- | --- |
| [#149](https://github.com/vulcandth/polished-map-ng/issues/149#issuecomment-7869852684) · Edit Block | ⌘ placed 2×2, ⇧⌘ placed 4×4, ⌥⌘ placed 2−2 and ⇧⌥⌘ placed 4−4−4−4 with rows going backwards. Center and edge cases matched all 2,048 classic bytes and both 3,968-byte attributed streams. Collision data was intact. | Try physical Command-drag copies in the block, tile and color panels. Compare the title, preview and hovered ID on bank boundaries. |
| [#150](https://github.com/vulcandth/polished-map-ng/issues/150#issuecomment-7869514589) · Hue replacement | ⌘-click changed all disconnected matches in one tile. Classic and attributed Johto changed 10 and 20 pixels respectively. Both Azalea roofs changed 10. Preview, neighbors and single Undo were correct. | Repeat with real pointer movement and release in Edit Tileset and Edit Roof. |
| [#151](https://github.com/vulcandth/polished-map-ng/issues/151#issuecomment-7869297453) · Map replacement | Replacing block 5 with 0 changed 63 classic and 65 attributed cells. Shift-fill changed 16 each. Option-swap changed 104 and 102. Undo restored the original bytes. Events did not paint. | Check physical modifier release, no trailing stroke and one Undo. Repeat secondary pick and Shift-secondary Edit Block. |

### Display, artwork and windows

| Report | Observed | Remaining check |
| --- | --- | --- |
| [#92](https://github.com/vulcandth/polished-map-ng/issues/92#issuecomment-7869148644) · Symbols | Menu and hint painters aligned glyph centers within half a device pixel at 12 and 13 pt in both themes at simulated 1×, 1.5× and 2×. The in-window font uses a caret for Control. AppKit and accessibility retain ⌃. | Compare the live ⇧⌘R Rulers tooltip with other shortcut labels on Retina. |
| [#93](https://github.com/vulcandth/polished-map-ng/issues/93#issuecomment-7861089179) · App switcher | The 824 px rounded tile retains a transparent margin on the 1024 px canvas. Icon Services showed no pale inner frame. | Inspect the selected ⌘Tab tile before and after opening Help, including macOS 11 where available. |
| [#26](https://github.com/vulcandth/polished-map-ng/issues/26#issuecomment-7861432945) · Shell icon | All eight ICNS frames matched the generator. NSWorkspace rendered the signed bundle at 16 through 512 px. | Check Finder and the running Dock at small and large sizes. Keep Windows and Linux shell checks separate. |
| [#27](https://github.com/vulcandth/polished-map-ng/issues/27#issuecomment-7869734358) · Mixed DPI | Native 1× selection and window restoration worked. Only one physical display was available. | Move the editor and child between different scales. Check pointer-to-cell picking, popups, resizing and placement after restart. Keep map zoom separate. |
| [#135](https://github.com/vulcandth/polished-map-ng/issues/135#issuecomment-7869853389) · Updates | The corrected centers matched. Moving the left edge during a delayed check preserved the new origin and 330 × 152 client. The release link stayed above Download and Close. Help retained its 48 pt offset. | From a moved editor check first-frame placement, drag the title bar while checking, and verify Retry and Close after an error. The final initial-position refinement has automated coverage. |

## Reproduce on a Mac

Record `sw_vers`, `uname -m`, chip, GPU and Metal support, actual display
scale, input device and theme. Check for Rosetta translation. Intel under
Rosetta cannot establish behavior on an older Intel GPU. Keep system
protections intact and distinguish a launch refusal from an adapter error.

For a fresh checkout, use the following commands. Keep this document on
`codex/macos-handoff`. Read the active code and guides on `main`.

```sh
git clone https://github.com/vulcandth/polished-map-ng.git
cd polished-map-ng
git fetch origin
mkdir -p .scratch
git show origin/codex/macos-handoff:MACOS_HANDOFF.md > .scratch/MACOS_HANDOFF.md
git switch -c codex/macos-verification origin/main
git log -1 --oneline
```

Refresh the [open pre-release issues](https://github.com/vulcandth/polished-map-ng/issues?q=is%3Aissue+is%3Aopen+-label%3Apost-release)
and review attachments and relevant closed issues before changing code.
Preserve one editor for both storage models, existing artwork, file semantics
and the deferred roadmap scope. The [completed review](https://github.com/vulcandth/polished-map-ng/blob/main/docs/roadmap.md#initial-release-review) covers R33–R38.
Leave publication of a new release to a separate maintainer request.

### Use a matching bundle

Use a package containing the merged work or build from a clean, committed
checkout. Check `BUILD-INFO.json` against the revision under test. Prefer a
single native bundle for the entire pass. Quit other copies first. Use Xcode
Command Line Tools, rustup with the [pinned toolchain](https://github.com/vulcandth/polished-map-ng/blob/main/rust-toolchain.toml)
and Python 3.12. See [installation](https://github.com/vulcandth/polished-map-ng/blob/main/INSTALL.md),
[rebuilding](https://github.com/vulcandth/polished-map-ng/blob/main/docs/rebuild.md) and the [packaging workflow](https://github.com/vulcandth/polished-map-ng/blob/main/.github/workflows/development.yml).

```sh
(
  set -e
  target=$(rustc -vV | awk '/^host:/ {print $2}')
  case "$target" in
    aarch64-apple-darwin) arch=arm64 ;;
    x86_64-apple-darwin) arch=x64 ;;
    *) echo "Use a native Mac toolchain" >&2; exit 1 ;;
  esac
  export MACOSX_DEPLOYMENT_TARGET=11.0
  POLISHED_MAP_DEV_COMMIT=$(git rev-parse HEAD)
  export POLISHED_MAP_DEV_COMMIT
  cargo fetch --locked
  cargo build --release --locked --target "$target" -p polished-map-gui -p polished-map-cli
  python3 tools/development_package.py binary --target "$target"
  cd .scratch/dist
  short=$(printf '%.8s' "$POLISHED_MAP_DEV_COMMIT")
  zip="polished-map-ng-dev-$short-macos-$arch.zip"
  shasum -a 256 -c "$zip.sha256"
  out=$(mktemp -d)
  ditto -x -k "$zip" "$out"
  app="$out/polished-map-ng/Polished Map NG.app"
  codesign --verify --deep --strict "$app"
  echo "$app"
)
```

On a supported Mac, open the verified bundle normally without renderer
overrides. Check startup before switching maps.

On the original Intel test machine the reusable software build is in the
ignored `.scratch/local/Polished Map NG.app` directory. It is specific to
that checkout. Keep the software adapter, test instrumentation and fixture
files out of the product.

### Prepare disposable projects

From the repository root, copy whole projects to preserve discovery and
relative paths. Keep the [pinned originals](https://github.com/vulcandth/polished-map-ng/blob/main/upstream.lock.toml)
pristine.

```sh
python3 tools/fetch_project_fixtures.py
sample=$(mktemp -d)
cp -R .reference/pokecrystal .reference/polishedcrystal "$sample/"
echo "$sample"
```

Open `pokecrystal/maps/CherrygroveCity.blk` and
`polishedcrystal/maps/CherrygroveCity.ablk` from the printed directory.
Alternate between them in one session. Try cancel, save, reopen and undo.
Compare changed files with the originals. Never commit external fixtures,
system fonts, private exports, personal paths or unsanitized screenshots.

## Where to investigate

Start with the [source map](https://github.com/vulcandth/polished-map-ng/blob/main/docs/architecture.md#crate-and-module-layout-review)
and [native menu evidence](https://github.com/vulcandth/polished-map-ng/blob/main/docs/compatibility.md#editor-alignment-and-native-menus).
GUI paths below are relative to [the editor](https://github.com/vulcandth/polished-map-ng/tree/main/crates/gui/src/editor).

- **Menus and focus** — [AppKit adapter](https://github.com/vulcandth/polished-map-ng/blob/main/crates/platform/src/app_menu.rs),
  [platform startup](https://github.com/vulcandth/polished-map-ng/blob/main/crates/platform/src/lib.rs), `menus.rs`, `commands.rs`,
  `shortcuts.rs`, `frame.rs` and `dialog_host.rs`. Trace first responder and
  egui keyboard focus through modal transitions. Keep native callbacks on the
  main thread and queue commands for the editor to avoid reentrant dispatch.
- **Input** — [shared pointer handling](https://github.com/vulcandth/polished-map-ng/blob/main/crates/gui/src/editor/pointer.rs),
  `asset_drag.rs`, `project_tests/gestures.rs`, `tileset_editor_tests.rs` and
  `drag_tests.rs`. Follow events back through egui-winit and winit in `vendor/`
  if the adapter sees unexpected modifier or button values.
- **Rendering** — `graphics_setup.rs`, `fonts.rs`, `menu_popup.rs` and `printing.rs`.
  Compare [UI font discovery](https://github.com/vulcandth/polished-map-ng/blob/main/crates/project/src/native_fonts.rs) with
  [print font selection](https://github.com/vulcandth/polished-map-ng/blob/main/crates/project/src/print_fonts.rs). A good screen
  font does not establish that Print can resolve a bold monospace face.
- **Windows and packaging** — `updates.rs`, `dialog_host.rs`, `artwork.rs` and
  [the packager](https://github.com/vulcandth/polished-map-ng/blob/main/tools/development_package.py). Preserve the bundle identifier
  for settings continuity. Compare the first frame with the settled window.

When one screen fails, identify the shared rule. Search for equivalent code in
other commands, dialogs and editors. Consolidate duplicate paths immediately,
keep intentional platform differences and test a second affected feature.
Past misses include testing labels without dispatch, measuring control rectangles
without painted text, checking only the steady state and inspecting a static
asset without checking the running app. See the
[review examples](https://github.com/vulcandth/polished-map-ng/blob/main/docs/review.md#transfer-a-lesson-between-features).

## Build and verify

### Focused checks

Run the relevant filters and verify they selected tests. Use the fixtures above
for the last command. These historical test names cover the current editor.

```sh
cargo test -p polished-map-gui --locked --lib -- command gesture shortcut native_commands
cargo test -p polished-map-gui --locked --lib -- native_companion center_only_on_open native_resize_has_exact_client native_window_builder update_window_fits_long_tags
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

On macOS, the native menu probe exercises AppKit without an editor surface.
The modal and preferences probes open short-lived windows. Run the preferences
probe on a Mac with a working production graphics adapter.

```sh
POLISHED_MAP_NATIVE_MENU_PROBE=1 cargo run -p polished-map-platform --locked --example native_menu
POLISHED_MAP_NATIVE_MODAL_PROBE=1 cargo run -p polished-map-platform --locked --example native_modals
POLISHED_MAP_NATIVE_PREFERENCES_PROBE=1 cargo run -p polished-map-gui --locked --features native-tests --example native_preferences
```

### Before handing back code

Follow [CI](https://github.com/vulcandth/polished-map-ng/blob/main/.github/workflows/ci.yml) and AGENTS.md. Inspect visual differences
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
