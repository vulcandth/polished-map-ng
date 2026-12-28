# Reviewing a change to Polished Map NG

Start with the task someone wants to finish. For an update check, they want to
know which version is installed, whether a newer one exists, and what they can
do next. Compare the same data in the new and existing layouts. Include a long
tag, no network, and no matching download. An empty result and a failed request
need different messages.

## Transfer a lesson between features

Start with the assumption that made the mistake possible. Find a second place
where that assumption could fail even if the code, widget and symptom differ.
Use a shared implementation when the rule has one owner. When two different
mechanisms can break the same promise, give them independent tests.

| Faulty assumption | Where it surfaced | Make the next check catch the whole class |
| --- | --- | --- |
| A rectangle that fits means its contents fit. | Clipped Resize help (#57), baseline drift in mixed fonts (#79, #125), crowded exit actions (#130, #134). | Compare painted text, border and clip bounds at fractional scale. Include a long value and the installed font. Inspect the glyphs when alignment matters. |
| A correct value in one representation means all representations agree. | Priority on a monochrome map (#81, #86), shortcut hints vs dispatch (#75, #89), status vs hover (#121, #126). | Derive enablement, labels and execution from the same active state. Change that state while the app remains open, invoke through a second route and check the effect. |
| One successful frame proves a transition works. | A held arrow stopped repeating (#83), Help alternated widths (#96), a menu flashed transparent (#106), one drag made many undo steps (#129). | Check opening, sustained interaction past any timer, release/cancel, and the next settled frame. Count committed edits and check history. |
| Reaching a widget proves the keyboard workflow works. | Grid traversal (#139), collision replacement (#160) and spinner arrows (#165). | Check the exact forward and reverse stops, including a reversed footer. Type into populated fields on both sides of Tab in one frame. Click an arrow and resume with the keyboard. |
| A physical key stands for the same action on every platform. | Mac block brushes, pixel replacement, map replacement and drag-copy (#149–151). | Prior tests sent Control on every OS. Send Command with Control up and test physical Control-click separately. Release keys before the button and batch a whole gesture. Verify the hint, output and undo. Preserve deliberate physical bindings. |
| The default environment represents the real host. | Windows captions (#120, #123), flat popup marks (#132, #137), Mac shortcut placement (#92), background dithering hidden by a test renderer (#141). | Run inside the actual parent style or host. Include nested overrides, inactive and focused states. Distinguish OS-owned pixels from app-painted ones. |
| A correct resource guarantees correct output. | The packaged Mac icon had margins but startup supplied a different image (#93). | Trace the selected resource through startup and child window creation. Compare the installed app with a standalone run on the intended desktop. |
| A successful operation must have changed data. | Accepting unchanged drafts (#71), returning to a save point (#72), dragging within one cell (#85). | Compare semantic content after normalization. Assert bytes, dirty flags and undo history independently for a no-op, an edit and its inverse. |
| A common input shape proves the whole format works. | Explicit Day inside a building (#88), a four-group evening file replacing Indoor (#152), shared files (#153). | Cross explicit values with conflicting defaults. Omit an optional group and check the untouched slots. Assert the arrival and return independently. |
| A fallback that works on one input is safe on the next. | Missing metadata (#42–44), switching tilesets (#80), leaving a special palette (#88). | Test complete → partial → complete and failure mid-switch. Define which state belongs to the user, project, document or temporary draft before reusing it. |

For example, when adding a status value, check what happens during hover,
whether the longest value clips at 150%, and what remains after opening a map
without that metadata. These checks come from three different areas above.
Use the relevant risks for the change. A long list of past issue numbers is
only an index into the evidence.

## What kept getting missed

Ports of individual upstream windows preserved local measurements. Later fixes
often changed only the window in a screenshot. Some controls also have two
owners in practice. For example a popup inherits a menu style before painting
its own marks. A test using the default style can pass even when opening the
real menu removes the outline. A second pattern was checking that something
fit its allocation without checking its ink, focus, or behavior on the next
frame. Use the following cases to select a regression for the *family*.

| Recurring reports | Check before submitting |
| --- | --- |
| Warnings, palette exit, updates and long actions (#47, #62, #65, #78, #130, #131, #134–136) | Compare the closest form. Center dialogs on their owner once. Keep links in content and actions in the footer. Align values under one another and include the colon in measured field labels. Keep captions, commands and checkbox labels unpunctuated. Measure long labels with their actual face, add clear padding inside the border, and test both platform orders. Never make discard the implicit default. |
| Menus, dropdowns and swatches (#20–22, #54–56, #76–77, #95, #106, #118–119, #124, #132, #137, #140) | Exercise a real menu, toolbar and dialog with the same state. Compare check/radio, text, arrow and icon columns. Hit the padded edges. Move through a submenu, back to the parent, then dismiss. Keep the open chain highlighted. Flip a list above its field and inspect the shadow. Try a list longer than the host and a swatch identical to its background. At minimum height, reach the last command with the keyboard and pointer, scroll without dismissing and reopen at the start (#155). |
| Keyboard and pointer behavior (#50, #66, #83–84, #87, #129, #138–139, #142) | Tab and reverse Tab through enabled controls. Check visible focus independently of hover, selection and press. Check Enter on a secondary action, Escape in a popup, typing, repeat, Shift-click, and press–drag–release across cells. Distinguish a scrollbar track from its three controls. Compare the fill and border during elastic scrolling and rebound. Check pointer routing separately from keyboard ownership in the workspace and focused grids (#154). Verify one undo per gesture. |
| Fonts, contrast, geometry and native hosts (#53, #63, #79, #92–94, #96, #116–117, #120, #123, #125, #141, #143) | Use a text role for measurement and painting. Check digits, symbols, inline code, descenders and fallback. Compare Light and Dark at 1×, 1.5× and 2× for changed geometry. Check the first and settled frame, resizing, margins and clipping. Compare actual glyphs and contrast separately from bounding boxes. Never infer native title bars, Mac font weight or Windows DPI from embedded tests. |
| Commands, naming and Help (#23–25, #57, #75, #89–91, #97–99, #107, #109, #144–147) | Invoke the command by pointer and keyboard. Check native and in-window menus, toolbar, tooltip and Help against dispatch, including disabled states and OS-reserved keys. Try the same shortcut in a child window and check for an automatic toolkit action after dispatch. Keep hints brief. Preserve the manual's examples and structure. Check actual native menu additions separately. |
| Loading, history and active document (#41–46, #51, #58, #71–72, #80–81, #85–86, #88) | Test A → B → A, partial metadata, unavailable assets, negative and exact boundaries, cancel, unchanged OK, edit, save, undo and redo. Verify serialized bytes and the dirty flag separately. Send two competing commands before a single frame as well as across frames. An intervening prompt must stop later edits and writes (#156). Check classic and attributed data. Use the real fixture when the report depends on discovery. |
| Artwork, export and settings (#19, #26, #59, #99–105, #110–115, #121–122) | Compare a recognizable input at normal and high scale, then inspect the actual output or packaged resource. Keep print and screen options separate. Distinguish an intentional user preference from data belonging to the previous map. Preserve provenance and human shell checks. |

See [the issue history](https://github.com/vulcandth/polished-map-ng/issues?q=is%3Aissue)
and [source map](architecture.md). Early reviews also caught assignment vs
unassignment, selectable labels, rounded slider preferences and dropdowns
clipped by small native windows. Check inverse actions, long inputs and narrow
windows before enlarging a host. Preserve intentional differences such as
editable fields vs selectable Help text, and keyboard navigation vs map zoom.

## How to repeat the review

1. Write a concrete failure example and name a second surface that should
   behave the same. Search by behavior as well as widget name. Check custom
   painters, style overrides, layout calculations and event routing.
2. Find the smallest owner that knows the rule. Share that rule and its
   dimensions. Keep file codecs, draft validation and side effects local.
   Remove superseded code. If two values differ, show the constraint or test
   that requires the difference.
3. Choose the font metrics and footer order explicitly for shared screenshots.
   Cover the host variants separately. A repeated two-pixel difference across
   many dialogs can be one change in the toolbar behind them. Inspect the
   changed region on both hosts before deciding which baseline to keep.
4. Run the relevant interaction and geometry checks, then the workspace gates
   in [AGENTS.md](../AGENTS.md). Inspect before/after snapshot differences
   with the same input. Keep expected values independent of the implementation.
   Do not replace a baseline just because the code changed.
5. Record which paths ran, which were inspected and which still need a person.
   If the same issue returns, improve the guard that missed it. Link the bug
   to the prior example. Keep future feature proposals separate.

## Reference material

- [Teaching Claude to Write Pony](https://www.ponylang.io/blog/2026/02/teaching-claude-to-write-pony/)
  and the [RGBDS review example](https://github.com/gbdev/rgbds/pull/2242)
  illustrate teaching a reusable principle and retaining a failing example
  while simplifying a change. [DRY](https://en.wikipedia.org/wiki/Don't_repeat_yourself)
  applies to knowledge that must change together.
- [No Slop UI](https://github.com/LeoStehlik/no-slop-ui) suggests comparing a
  concrete task with the same data and constraints. It is reading material.
  No skill installation or design framework is required.
- [egui_native_look](https://docs.rs/egui_native_look/latest/egui_native_look/),
  [egui-macview](https://docs.rs/egui-macview/latest/egui_macview/),
  [native-theme widgets](https://docs.rs/native-theme-egui-widgets/latest/native_theme_egui_widgets/)
  and [egui-pop](https://github.com/quazardous/egui-pop) show ways to group
  form rows, state styles and commands. Check the pinned egui API, access
  semantics, license and platform support before adopting any library.
- [Menu icon comparisons](https://tonsky.me/blog/tahoe-icons/),
  [Fugue 2×](https://github.com/chrisjbillington/fugue-2x-icons),
  [Mac shortcuts](https://support.apple.com/en-us/102650),
  [scrollbar behavior](https://devblogs.microsoft.com/oldnewthing/20260922-00/?p=112719)
  and [native menu integration](https://github.com/emilk/egui/issues/3411)
  are useful comparisons. Check the resulting running app. A framework example,
  a merged [winit popup change](https://github.com/rust-windowing/winit/pull/4543)
  or a design mockup alone cannot prove support in our pinned build.
