# Polished Map NG contributor instructions

## Start here

Maintain one Polished Map NG editor. The current editor is the functional
baseline. Preserve file semantics, shortcuts, workflows and licensed artwork.
Upstream is evidence for compatibility questions. Do not reproduce toolkit
quirks, legacy launchers or duplicate implementations to match their source.
Native acceptance remains with human testers. Use the issue or proposed change
to define scope and [the roadmap](docs/roadmap.md) to check release priorities.

## Reviewing a change

Read [the review guide](docs/review.md) before changing behavior or UI.

1. Describe the action, observed behavior and expected result. Check open and
   closed issues for related work. Keep each issue focused on one change.
2. State the rule independently of the reported screen. Look for the same
   failure in other features, including those with different terminology or
   implementations. Compare [examples across features](docs/review.md#transfer-a-lesson-between-features).
3. Identify where the rule belongs. Consolidate shared behavior, remove
   duplicate paths and preserve intentional platform and format differences.
   Similar constants alone do not justify a shared abstraction.
4. Test the reported case and a second affected feature when one exists.
   For UI changes, include keyboard input, painted bounds and transitions
   between states. Inspect snapshot differences before accepting new baselines.
5. When a problem recurs, explain why the previous check missed it. Add a
   regression test or document a reproducible manual check in the guide.
   Report what was verified and which platforms still need testing.

## Documentation ownership and hygiene

- Keep `README.md` a short, user-facing landing page. Follow the structure of
  [upstream's pinned README](https://github.com/Rangi42/polished-map/blob/8b9bdc2b8aac8c865809516c2123af69c498da0b/README.md):
  purpose, availability/install link, basic controls, further help and credits.
  Describe only support this port actually provides. Do not copy upstream's
  release claims, project support promises, screenshots or assets unverified.
- Never append implementation progress, test counts, internal type names,
  work logs, detailed CLI examples or outstanding-task lists to README.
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
- Preserve the sequencing exceptions in [intentional differences](docs/deviations.md).
  Both storage formats still require human native acceptance. Automated
  results alone cannot close those gates.
- Original-font matching and remaining M4 aesthetics are deferred. Preserve
  rounded palette sliders and their input behavior. Keep usability fixes
  focused and follow the roadmap for future features.
- Refactor continuously when needed: simplify functions and consolidate duplicate
  code while preserving behavior. Do not defer structural cleanup to milestone 5
  or confuse it with future feature proposals. Further size/memory changes need
  measurement and must preserve compatibility.
- Do not claim pokecrystal/Polished Crystal parity from synthetic tests alone.
- Compatibility targets are pokered, pokeyellow, pokegold, pokecrystal
  and Polished Crystal. Pin all external fixtures in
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
- Share child window placement, dialog actions, form layout and control
  styling across editors. Keep format-specific rules in the relevant adapter.
  Consult the [source map](docs/architecture.md#crate-and-module-layout-review)
  for current implementations. Describe responsibilities in contributor
  guidance and update the source map when code moves.
- New public APIs need useful rustdoc, checked links and examples where they
  teach usage; explain error conditions and units/invariants. Do not add filler
  comments solely to satisfy a lint. All library roots deny `missing_docs`;
  preserve that enforcement and strict public/private rustdoc checks. Document
  compatibility aliases as such instead of suggesting a second implementation.

## Verification

For editor changes, run `python tools/ui_conventions.py`. This is a narrow
check for known duplicate constructors and dimensions. Keep behavioral tests.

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
Reserve manual checks for platform behavior such as native windows, clipboard,
dialogs, drag/drop and DPI. Report separately which targets compiled and which
were tested on the host.

## Licensing and delivery

Derivative Rust code is LGPL-3.0-only. Preserve upstream attribution and record
adaptations in [NOTICE.md](NOTICE.md). Keep asset licenses separate from the
code license. Audit new assets independently. Preserve the existing UI artwork,
single-tree application icon and About artwork, including the attribution and
unresolved rights documented in [asset provenance](docs/assets.md).

Exclude game fixtures and graphics from distributions. The attributed
[Cherrygrove City README screenshot](docs/assets.md#readme-screenshot) is the
sole documentation exception. It grants no rights to bundle game assets.

Release matching source, licenses, lockfile and rebuild/relink instructions
with every binary. Keep development builds clearly labeled. Update the
roadmap and compatibility evidence when behavior or verification changes.
