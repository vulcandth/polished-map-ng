# Polished Map NG contributor instructions

## Scope of a change

1. Read the request and the applicable [GitHub issue](https://github.com/vulcandth/polished-map-ng/issues).
2. Search open and closed issues for related work.
3. Read the [review guide](docs/review.md) before a change to behavior or the user interface.
4. Identify the action, the actual result and the necessary result.
5. Examine other features that use the same rule. Include features with different controls or names.
6. Correct the problem in the shared code where possible.
7. Test the reported case. If a second feature uses the rule, test that feature also.

Use GitHub Issues for defects, proposals, acceptance tests and unfinished work.
Use one issue for each change that you can test independently.
If an issue exists, put new evidence in that issue.
Keep private data and confidential reports out of public issues.

The [release criteria](docs/releases.md#release-criteria) apply to the current editor.
Record implementation and desktop test results independently.
Only human tests on the applicable desktop can complete native acceptance.
Do not change the scope of a release to close an incomplete check.

## Documentation

Use [ASD-STE100, Issue 9](https://www.asd-ste100.org/assets/files/ASD-STE100_ISSUE9.pdf)
for all project documentation. This requirement includes Help, Rust API documentation, code comments and contributor instructions.

- Use approved words with their specified meanings and parts of speech.
- Use consistent technical nouns and verbs for software operations.
- Use American English and the active voice.
- Put a condition before its instruction.
- Give one instruction in each sentence. Use a maximum of 20 words for an instruction.
- Use a maximum of 25 words for a descriptive sentence.
- Give each paragraph one subject. Use a maximum of six sentences.
- Do not change product labels, commands, identifiers or file formats to simplify the text.
- Do not change license text, copyright notices or quotations.

Keep [README.md](README.md) short. Follow the [Polished Map README](https://github.com/Rangi42/polished-map/blob/8b9bdc2b8aac8c865809516c2123af69c498da0b/README.md)
for the introduction, downloads, controls, Help and credits.
Compare each product claim with the behavior of Polished Map NG.
Keep development notes and test results out of the README.

Keep the section sequence, examples, lists and meaning of the Help manual.
Make local corrections to the text.
Use the [documentation index](docs/README.md) to find the correct guide.
Update the applicable section and its links when behavior changes.
Keep the [source map](docs/architecture.md) current after a move.

Use Git history for past changes. Keep temporary notes in the ignored `.scratch/` folder.

## Compatibility

- Maintain one GUI executable, `polished-map-ng`. Store the application settings independently of map data.
- Identify the format from the map and the project. Do not convert files automatically.
- Keep the differences between classic tile palettes and attributed blocks.
- Keep file widths, search sequence, output paths, rendering, shortcuts and history limits on valid inputs.
- Protect unrelated assembly text. Correct crashes and risks of data loss immediately.
- Record intentional differences in [compatibility](docs/compatibility.md).
- For a port, examine the reference source at the revision in [upstream.lock.toml](upstream.lock.toml).
  Identify the source in the module documentation.
- Pin external test projects in the same file. Test real projects when compatibility depends on their data.
- Specify UTF-8 in text tools. Copy files byte for byte when the data must stay the same.

## Rust and the user interface

- Keep models, commands, map history and CPU rendering in `core`.
  Keep file access, egui, GPU code and global mutable settings out of `core`.
- Put project discovery, codecs and file operations in `project`.
  Share operations between the GUI and CLI. Make sure that the CLI works without a display server.
- Use private fields to protect invariants. Use checked conversions, typed errors and `Path` or `PathBuf` for paths.
  Follow the Rust API Guidelines.
- Keep `unsafe` out of `core`. Isolate necessary platform calls. Explain their safety conditions.
- Validate a complete command before a state change. Return errors for incorrect files.
  Limit image allocation and decompression.
- Organize modules by responsibility. Remove duplicate logic as you work.
  Keep a common implementation for window placement, form layout, input and dialog actions.
  Keep intentional platform differences.
- Keep the editor responsive. Measure performance and memory changes under equivalent conditions.
- Enable only necessary dependency features. Commit `Cargo.lock` with dependency changes.
- Document public APIs, errors, units and invariants. Include examples where they help.
  Keep `missing_docs` and the public and private rustdoc checks.

## Verification

For changes to code or builds, run these commands.

```text
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo doc --workspace --no-deps --locked
```

For editor changes, also run `python tools/ui_conventions.py`.
Test keyboard input, pointer input, visible bounds and changes of state.
Use geometry checks and `egui_kittest` before a manual test.
Examine image differences before you accept new reference images.
For a repeated defect, explain why the earlier test missed it.
Add a regression test or a reproducible manual check.

For documentation changes, test local links, headings, commands and examples.
Run `git diff --check`. A change to prose alone does not require a Rust build.
See [CONTRIBUTING.md](CONTRIBUTING.md) for the other CI checks.
Give a result for each build, automated test group and desktop test.

## Distribution

Keep the LGPL-3.0-only license and the credits in [NOTICE.md](NOTICE.md).
Also examine the [asset terms](docs/assets.md).
Keep the application icon, editor artwork and About artwork with their notices.
Exclude game files from the repository and packages.
The Cherrygrove City image in the README is the only exception for source documentation.

Identify development builds clearly.
Supply matching source, licenses, the lockfile and rebuild instructions with each binary release.
Follow the [release procedure](docs/releases.md).
