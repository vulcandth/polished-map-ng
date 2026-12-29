# Contribute to Polished Map NG

Use [GitHub Issues](https://github.com/vulcandth/polished-map-ng/issues) to report problems and propose changes.
Search open and closed issues first.
For a defect, include the steps, the result and the expected result.
See [Report a problem](docs/testing.md#report-a-problem) for test details.

## Make a change

1. Start from `main`. Follow the [build instructions](INSTALL.md#build-from-source).
2. Read the [project instructions](AGENTS.md) and the [review guide](docs/review.md).
3. Find the applicable code and tests in the [source map](docs/architecture.md#crate-and-module-layout-review).
4. For compatibility work, examine the revisions in [upstream.lock.toml](upstream.lock.toml).
5. Make the change in the module that controls the behavior.
6. Add tests for the change and other features that use the same rule.
7. Run the [checks](#development-checks). Examine image differences before you accept new reference images.
8. Update the applicable [guide](docs/README.md) and code comments.
9. In the pull request, link the issue. Describe the change, the tests and any limits.

Use [GitHub Issues for the release](docs/roadmap.md) to record work that remains.
Keep temporary results in `.scratch/` and external test projects in `.reference/`.
Do not commit game files, personal settings, credentials or build output.

## Where to make a change

Follow the command from the editor or CLI to the project document and the core operation.
The user interface manages drafts and confirmation. The libraries check the data.
The [architecture guide](docs/architecture.md) identifies the files for each feature.
Unit tests usually have the same module as the code. Each crate can also have a `tests/` folder.

## Development checks

Run the following commands from the repository root for code changes.

```text
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo doc --workspace --no-deps --locked
cargo doc --workspace --no-deps --locked --document-private-items
```

For the same documentation checks as CI, set `RUSTDOCFLAGS` to `-D warnings`.
For editor changes, run `python tools/ui_conventions.py`.
For changes to the tools, run the Python tests with Python 3.12.

```text
python -m unittest discover -s tools -p "test_*.py"
```

The [CI workflow](.github/workflows/ci.yml) specifies the platforms, Rust 1.95 checks, reference tests and native tests.
See [dependencies](docs/dependencies.md) for feature checks, `cargo deny` and `cargo about`.
Use the [tool guide](tools/README.md) for project tests and the [desktop guide](docs/testing.md) for manual tests.

For changes to prose only, examine links, commands, examples and menu names.
Run `git diff --check`.
If a change affects a code example or generated Help, run the applicable tests also.

## Documentation

Use [ASD-STE100, Issue 9](https://www.asd-ste100.org/assets/files/ASD-STE100_ISSUE9.pdf) for all project documentation.
See [the writing rules](AGENTS.md#documentation).
Keep the user guides current. Use the issue for plans and test results.

### Rust API documentation

Use `cargo doc --workspace --no-deps --locked --open` to read the API documentation.
Add `--document-private-items` to include internal modules.
The four libraries deny `missing_docs` on public items, fields and variants.
The workspace tests include documentation examples.

Describe the purpose of a public item, its units and the conditions that must stay true.
Use checked links. Give a short example when it helps the reader.
Include `# Errors`, `# Panics` and `# Safety` sections where applicable.
See the [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/documentation.html).
The Rust and JSON interfaces are experimental.

## Credits and distribution

Keep the [LGPL-3.0-only license](LICENSE.md) and all [source credits](NOTICE.md).
Before you add artwork, examine the [asset terms](docs/assets.md).
Before you supply a binary, follow the [release procedure](docs/releases.md).
