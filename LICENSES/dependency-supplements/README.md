# Supplemental dependency notices

Some Cargo packages do not include the license files from their workspace.
This directory contains copies of original notices and the applicable standard license texts.
Each dependency keeps its license.

[The inventory](../../docs/dependency-notices.json) lists the package versions, original paths, URLs, source revisions and SHA-256 hashes.
Most revisions come from the `.cargo_vcs_info.json` file in the published crate.

| Project | Source of the terms |
|---|---|
| egui | The crate revisions were unavailable through the original repository API. The license files use the revision for the 0.37.0 tag. The inventory records the two revisions. |
| objc2 | Recent `LICENSE.md` files link to the terms. The project keeps those files and the MIT text from AccessKit. Earlier notices keep Steven Sheldon's original copyright. |
| dispatch 0.2.0 | The published `Cargo.toml` identifies Steven Sheldon as the author and specifies MIT. The copy includes that manifest and the standard MIT text. |
| dark-light 3.0.0 | The original README and `Cargo.toml.orig` give a choice of MIT or Apache-2.0. The project keeps those declarations and the Apache-2.0 text from the profiling supplement. |

A binary package keeps the original authors, repositories and license information in its dependency inventory.
Each shared supplement has one copy.
Supplement paths start at `LICENSES`. Other notice paths start at `LICENSES/dependencies/NAME-VERSION`.
The package check rejects a changed hash or a registry package without notices.
See [license checks](../../docs/dependencies.md#continuous-license-checks) and the separate [asset terms](../../docs/assets.md).
