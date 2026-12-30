# Review a change

1. State the action, the observed result and the expected result.
2. Examine the [issue history](https://github.com/vulcandth/polished-map-ng/issues?q=is%3Aissue) for the same behavior in other features.
3. Find the shared rule in the [source map](architecture.md).
4. Correct the rule where the code has all the necessary information.
5. Test the reported case. If another feature uses the same rule, test that feature also.
6. Run the [development checks](../CONTRIBUTING.md#development-checks).
7. Record the test results and any limits in the issue or pull request.

Share code for the same rule. Test each cause of the same failure independently.
If a defect occurs again, identify the gap in the previous check.
Add a test that fails with the old code or give a reproducible manual procedure.

## Transfer a lesson between features

For example, a status field can have the correct width but cut off a letter.
A button or text field can have the same defect.
Examine the visible text with the actual font and the scale of the display.
A check of the outer rectangle alone cannot find this defect.

| Risk | Test case |
|---|---|
| Text beyond a control | Compare text pixels, padding, borders and clip limits. Include symbols, digits and letters that extend below the baseline. |
| Inconsistent commands | Compare menu marks, keyboard shortcuts, tooltips, toolbar state and Help. Change the active map and repeat the command. |
| A defect after the first frame | Examine the first frame, the steady state, a long press and the frame after release or cancellation. |
| Incorrect focus sequence | Use Tab and Shift+Tab. Enter text before and after Tab in the same frame. Test the two sequences of dialog buttons. |
| Incorrect platform key | On macOS, test Command without Control. Test Control-click independently. Release the modifier before the pointer button. |
| A style from another control | Open the actual parent menu or dialog. Examine each state (selected, inactive, focused, pressed and hover). |
| Incorrect artwork at startup | Compare the icon in the resource file, editor, child windows and installed application. |
| A redundant edit | Accept an unchanged value. Examine the file bytes, the unsaved flag and the undo history. |
| An incorrect default | Supply a value that differs from the default. Remove an optional group. Compare all other values with the expected values. |
| State from the previous map | Open a complete project, a partial project and the first project again. Repeat with a failed change. |

## Dialogs and controls

- Compare the form with an existing form that has the same type of action.
  Include the colon in the width of a field label.
  Do not use a colon on commands, captions and checkbox labels.
  Keep links with the related content and action buttons in the footer.
- Use the same font for measurement and display.
  Test Light and Dark at 100%, 150% and 200% scale.
  Include a long value, a fallback font, a narrow window and a resize.
- Measure the initial position relative to the parent.
  Move the dialog. Make sure that the next frame keeps that position.
- Test Enter on the default and secondary actions.
  Test Escape with and without an open popup.
  Do not make Discard the default.
- Try an empty result and a failed operation.
  For updates, use a long version tag, no network and a release without a compatible file.
  Make sure that each message identifies the result and the next possible action.

## Menus, lists and scrolling

1. Click the padding at each end of a row.
2. Open a submenu. Move the pointer into a child item.
3. Examine the highlight of each open parent.
4. Move back to the parent. Dismiss the menu.
5. Open a long list near the bottom of a small window.
6. Examine the shadow when the list opens above its field.
7. Go to the last item with the keyboard. Repeat with the pointer.
8. Scroll without a selection. Close and open the list again.

Compare the text, icons, arrows, check marks and radio marks in each column.
Test a color swatch with the same color as the background.
For a scrollbar, test the thumb, the two arrows, the track and a held press.
Test each end of the range. Move beyond a limit and back.

## Commands and input

- Run the same command from each available entry point.
  Include the native menu, a child window and a disabled state.
  Make sure that the toolkit does not repeat the action.
- Test a click, a drag across cells and cancellation.
  Send the full gesture first in one frame and then across multiple frames.
  Compare the result and the number of undo steps with the expected values.
- Test the pointer over the workspace while a grid has keyboard focus.
  Examine the focus, hover and selection indicators independently.
- Send two commands before one frame.
  A prompt from the first command must prevent unintended edits or writes from the second.
- Test each direction of an action. For example, assign a block shortcut. Then remove it.

## Files and history

Test shared behavior in each storage format.
For discovery problems, use a copy of the actual project.
Include missing files, values at and beyond the limits and conflicting metadata.

Examine the result after Cancel, OK without changes, an edit, Save, Undo and Redo.
Compare the bytes on disk with the expected bytes.
Make sure that the editor shows the correct save status.
Test print options independently of display settings.

## Test evidence

Get the expected values from a source other than the code under test.
For an image comparison, use the same data, font, scale and sequence of actions.
Examine the changed region before you replace a reference image.
A difference in several dialogs can come from one change to the background window.

Record automated results independently from [desktop tests](testing.md).
Embedded tests cannot show the behavior of native title bars, system menus or display changes between monitors.

## Control states and display scale

Use the shared egui colors for buttons, menu rows, fields and dropdowns.
The editor defines the colors for Standard, Cool and High Contrast.
It does not load an external theme.
Use 13 points for control text on Windows and Linux.
Use 14 points on macOS.
Measure the text with the installed font.

The following controls have additional requirements.

- Keep the menu row highlighted while a submenu is open.
  Keep a visible outline on the menu indicators and scrollbar thumbs.
- Keep round ends on the palette slider.
  The handle position uses the input range of the palette editor.
- Use the project colors on the canvas.
  Keep map labels inside the cells when the interface scale increases.
  High Contrast uses opaque event markers to keep the letters legible.
- Use the system menu behavior on macOS.

For each theme style, test both light and dark colors.
Use the same project, display scale and window size for a comparison.
Move the pointer across enabled and disabled controls.
Use Tab to move the focus between controls.
Check for clipped text and obscured action buttons at each interface scale.
