# Polished Map NG contributor instructions

## Objective and order

Implement the complete roadmap in `docs/roadmap.md`. Deliver master parity,
plusplus parity, unified editing, a stable Rust/JSON interface, measured
improvements, and distributable Windows/Linux/macOS builds. The core and CI
exist from day one; a partial slice is not a completed parity milestone.

## Documentation ownership and hygiene

- Keep `README.md` a short, user-facing landing page. Follow the structure of
  [upstream's pinned README](https://github.com/Rangi42/polished-map/blob/8b9bdc2b8aac8c865809516c2123af69c498da0b/README.md):
  purpose, availability/install link, basic controls, further help and credits.
  Describe only support this port actually provides. Do not copy upstream's
  release claims, project support promises, screenshots or assets unverified.
- Never append implementation progress, test counts, internal type names,
  per-turn notes, detailed CLI examples or outstanding-task lists to README.
  Change it only when its user-facing introduction or navigation needs changing.
- Bundled Help is an adaptation of the original manuals: preserve their prose,
  section order, examples and list structure. Make targeted correctness and
  naming changes; do not replace the manual with a newly authored guide unless
  the maintainer explicitly requests a rewrite.
- Routine implementation completion is not a reason to edit README. Keep one
  concise development/availability notice and link to the roadmap for milestone
  status; do not duplicate the roadmap's status table or next task there.
- `docs/roadmap.md` is the authoritative execution plan. Before feature work,
  choose the next unchecked item in the active milestone. Update that item and
  its evidence when work advances; do not append a chronological narrative.
  Add newly discovered work as an actionable item with an acceptance condition.
  Keep completed work visible and separate implementation from verification.
  Close a milestone only when its full acceptance gate passes or an explicitly
  approved exception is recorded. Never move unfinished work out of scope just
  to mark a milestone complete.
- Put build/setup instructions in `INSTALL.md`, GUI workflows in `docs/usage.md`,
  and command/JSON examples in `docs/cli.md`. Keep menu and setting details in
  `docs/menus.md` and `docs/preferences.md`.
- Put source comparisons, geometry calculations, test observations and native
  verification limits in `docs/compatibility.md`; design decisions in
  `docs/architecture.md`; intentional behavior changes in `docs/deviations.md`;
  provenance in `docs/assets.md`/`NOTICE.md`; distribution in `docs/releases.md`.
  Link to the owning document instead of duplicating its details.
- Update existing statements when behavior changes. Do not leave contradictory
  "pending" claims next to newer evidence. Clearly label historical observations
  as historical; they must not override the roadmap's current task status.
  Keep temporary work logs in ignored `.scratch/`, not product documentation.
- Keep documentation proportional to its purpose. User guides describe current
  behavior; evidence documents retain contracts, reproducible checks and open
  limits. Replace superseded observations instead of appending dated session
  reports, repeated test counts or release inventories. Git history and release
  notes retain old narratives. Keep future proposals in the roadmap, linking
  design notes only where they contain a decision that still needs resolving.
- Keep the roadmap's current-position table and **Next** instruction aligned
  with its checkboxes. Name the next actionable task by stable ID, and split
  broad work into separately verifiable steps as it becomes understood. Do not
  use "not complete" as a substitute for "not started" or "in progress".
  A completed implementation step does not complete its native verification or
  milestone acceptance; retain those as explicit unchecked gates.
- Keep each roadmap task to its outcome, completion condition and evidence link.
  Move source walkthroughs, calculations, test-case inventories and work-session
  observations to the owning evidence document. When splitting an active task,
  preserve its ID and split only when independent acceptance or a real blocker
  warrants it. Do not turn each implementation detail or work session into a
  new roadmap item. Carry the selected task through implementation and required
  verification before reporting it done. Update status and evidence together;
  an unchecked item alone does not distinguish started from unstarted work.

## Evidence and compatibility

- Reference the immutable commits in `upstream.lock.toml`. Ignored checkouts in
  `.reference/master` and `.reference/plusplus` are evidence, not product code.
- Read the original behavior before porting it. Record the originating source
  in module documentation and link acceptance evidence in `docs/compatibility.md`.
- Preserve safe behavior on valid inputs, field widths, discovery precedence,
  output paths, rendering, history boundaries, and serialization conventions.
- Fix crashes and corruption hazards immediately, recording observable changes
  in `docs/deviations.md`. Never silently convert formats or rewrite unrelated ASM.
- Initial themes are upstream default light and dark. Other themes are deferred.
- Build only `polished-map-ng` as the GUI on `main`. Keep the fixed parity
  launchers on their historical branches (`codex/master-review` and
  `codex/plusplus-port`). Application identity/settings stay
  separate from document storage. Detect context without a mode selector or
  silent conversion; preserve both formats' semantics and safe writes.
- Master/plusplus native acceptance remains open despite the authorized early
  plusplus/unified implementation. Preserve the sequencing exceptions in
  `docs/deviations.md`; do not close gates from automated evidence alone.
- Original-font matching and remaining M4 aesthetics are deferred (user direction,
  October 30). Keep the preferred rounded egui palette sliders (October 31) and
  retained functional fixes. Do not resume FLTK painting merely to close M4.
  Fix reported functional/usability issues; future features, including
  `paletteswap`, remain in the roadmap for after parity/initial release.
- Remaining native acceptance testing belongs to human testers (November 8).
  Do not run autonomous GUI/platform campaigns unless asked. Collect reports and
  add appropriate automated regressions for functional fixes. Bounded reviewed
  layout fixes do not authorize general aesthetic redesign.
- Refactor continuously when needed: simplify functions and consolidate duplicate
  code while preserving behavior. Do not defer structural cleanup to milestone 5
  or confuse it with future feature proposals. Further size/memory changes need
  measurement and must preserve compatibility.
- Do not claim pokecrystal/Polished Crystal parity from synthetic tests alone.
- The unified compatibility targets are pokered, pokeyellow, pokegold, pokecrystal
  and Polished Crystal (user direction, November 7). Pin all external fixtures in
  `upstream.lock.toml`; keep their assets out of source and release archives.
  Distinguish automated discovery/render/edit-save evidence from native acceptance.
- Specify UTF-8 explicitly in text tooling (including Python on Windows); use
  byte-preserving operations for fixtures and assets with exact-byte contracts.

## Architecture and Rust

- `core` owns validated models, edit commands, history, and CPU rendering;
  `project` owns discovery/codecs/persistence; GUI and CLI consume both.
- No egui, filesystem operations, global mutable configuration, or GPU dependency
  in core. Headless operations must not require a window or display server.
- Use private invariant-bearing fields, checked conversions, typed errors,
  `Path`/`PathBuf`, idiomatic ownership, and Rust API Guidelines naming.
- Forbid unsafe in core; platform interop must be narrowly isolated and justified.
- Malformed files must return errors, never panic. Bound decompression and image
  allocation. Validate whole commands before modifying state.
- Keep UI work responsive. Share editing operations between GUI and CLI.
- Add dependencies deliberately, minimizing features; commit Cargo.lock.
- Organize implementation by domain and storage semantics, not historical
  `master`/`plusplus` branches. Shared functionality belongs in shared modules;
  classic per-tile palettes and attributed occurrences retain distinct codecs
  and invariants. Preserve externally observed names/values and provenance when
  renaming internals. Keep the contributor source map current after moves.
- Keep crate roots navigable and feature responsibilities explicit. Split mixed
  responsibilities, not files merely because they are long. Prefer ordinary
  Rust module paths over path overrides or a second parallel source tree.
- Before fixing a repeated interaction, check other callers and put the
  behavior and shared dimensions in their common owner. Use
  `dialog_host::secondary_window` for child windows, `choice_preview::Form`
  for roof and tileset changes, and `widgets::palette` for color buttons
  and palette selectors. Keep per-format rules in the owning adapter. Exercise
  each affected layout and storage model before updating snapshots.
- New public APIs need useful rustdoc, checked links and examples where they
  teach usage; explain error conditions and units/invariants. Do not add filler
  comments solely to satisfy a lint. All library roots deny `missing_docs`;
  preserve that enforcement and strict public/private rustdoc checks. Document
  compatibility aliases as such instead of suggesting a second implementation.

## Verification

For code or build changes, run `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --locked
-- -D warnings`, `cargo test --workspace --locked`, and `cargo doc --workspace
--no-deps --locked`. CI also checks MSRV, `cargo deny --all-features check`, and `cargo about`
with all workspace features and verified supplemental notices (see
`docs/dependencies.md#continuous-license-checks`), plus the production
native-adapter graph with `python tools/native_features.py` (no dev dependencies).

For documentation-only changes, verify local links/anchors, examples against
the actual CLI/menu definitions, and status against implementation evidence;
run `git diff --check`. A full Rust rebuild is unnecessary unless the changes
also affect code, build configuration or executable documentation examples.

Test behavior, malformed inputs, independent golden vectors, reference outputs,
and real project integration. Test geometry mathematically and input through
egui_kittest. Inspect snapshot differences before accepting new baselines.
Reserve computer use for native windows, clipboard, dialogs, drag/drop, and DPI.
Report which platform checks actually ran; compilation is not native verification.

## Licensing and delivery

Derivative Rust code is LGPL-3.0-only. Preserve upstream attribution and record
adaptations in `NOTICE.md`. Audit new assets independently; do not distribute
project/game fixture graphics. The user specifically authorized the Cherrygrove
City README screenshot on November 11; preserve its attribution and the narrow
screenshot exception in `docs/assets.md`. This does not authorize bundling game
assets or relabeling their license. The user explicitly selected original upstream
UI artwork with upstream attribution on 2026-10-29, including previously
unresolved toolbar/application images. Preserve that choice and the provenance
limitations in `docs/assets.md`; do not replace those images with placeholders
or claim independently established third-party rights. On November 15 the user
replaced the application artwork choice with two supplied single-tree PNGs; use
those for application icons/About while preserving the other upstream UI assets.
Retain known asset
licenses separately from the code license. Release matching source, licenses, lockfile, and
rebuild/relink instructions with every binary. Do not label development builds
as parity releases. Update the roadmap and compatibility evidence with changes.
