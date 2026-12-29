# Release scope and issues

[GitHub Issues](https://github.com/vulcandth/polished-map-ng/issues) contains the work, test results and decisions for each change.
[Releases](https://github.com/vulcandth/polished-map-ng/releases) lists the available packages and their changes.
Use this index to find the issues for each release decision.

## Version 1.0.0

Polished Map NG has one editor for classic and attributed projects.
Start with the [five-project desktop test](testing.md#project-tests).
A successful automated test does not replace a desktop test.

| Acceptance area | Issues |
|---|---|
| Classic and attributed files | Project tests [#168](https://github.com/vulcandth/polished-map-ng/issues/168) and file compatibility [#169](https://github.com/vulcandth/polished-map-ng/issues/169) |
| Desktop input | File drops [#170](https://github.com/vulcandth/polished-map-ng/issues/170), clipboard [#171](https://github.com/vulcandth/polished-map-ng/issues/171) and dialogs [#184](https://github.com/vulcandth/polished-map-ng/issues/184) |
| Preferences and windows | Restart and opacity [#172](https://github.com/vulcandth/polished-map-ng/issues/172), display scale [#27](https://github.com/vulcandth/polished-map-ng/issues/27) |
| Desktop integration | Icons [#26](https://github.com/vulcandth/polished-map-ng/issues/26), Flatpak [#17](https://github.com/vulcandth/polished-map-ng/issues/17), Mac hardware [#28](https://github.com/vulcandth/polished-map-ng/issues/28) and system menus [#38](https://github.com/vulcandth/polished-map-ng/issues/38) |
| Distribution | Installation [#173](https://github.com/vulcandth/polished-map-ng/issues/173), packages and rebuilds [#174](https://github.com/vulcandth/polished-map-ng/issues/174), artwork and notices [#175](https://github.com/vulcandth/polished-map-ng/issues/175) and Linux dependencies [#186](https://github.com/vulcandth/polished-map-ng/issues/186) |
| Publication | Initial announcement [#70](https://github.com/vulcandth/polished-map-ng/issues/70) |

The [release criteria](releases.md#release-criteria) apply to each supported target.
Use the [compatibility guide](compatibility.md) for file rules and automated coverage.
Report each defect in its own issue. If the issue exists, add the test result there.

## Development objectives

The Rust libraries and the [CLI](cli.md) have an experimental interface.
The interface work follows the desktop tests.

| Area | Issues |
|---|---|
| Rust and JSON | Versioned contracts [#177](https://github.com/vulcandth/polished-map-ng/issues/177) |
| File operations | Preview and conflict checks [#178](https://github.com/vulcandth/polished-map-ng/issues/178), recovery [#179](https://github.com/vulcandth/polished-map-ng/issues/179) |
| Headless use | Executable examples for the two formats [#180](https://github.com/vulcandth/polished-map-ng/issues/180) |
| Measured improvements | Memory and executable size [#181](https://github.com/vulcandth/polished-map-ng/issues/181) |

Use the [post-release list](https://github.com/vulcandth/polished-map-ng/issues?q=is%3Aissue+is%3Aopen+label%3Apost-release) for proposals.
The list includes interface consistency [#167](https://github.com/vulcandth/polished-map-ng/issues/167), font tests [#183](https://github.com/vulcandth/polished-map-ng/issues/183) and a graphical color selector [#182](https://github.com/vulcandth/polished-map-ng/issues/182).
Other proposals cover compound tileset export [#185](https://github.com/vulcandth/polished-map-ng/issues/185) and package signatures [#176](https://github.com/vulcandth/polished-map-ng/issues/176).
Classify functional defects independently of optional changes to appearance.
The [contributor guide](../CONTRIBUTING.md) applies to structural improvements at any stage.
