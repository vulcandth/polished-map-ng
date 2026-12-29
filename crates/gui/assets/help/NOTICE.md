# Help and reference manuals

Copyright © 2021 Rangi and Polished Map contributors.

The reference documentation comes from the following revisions of Polished Map.

- [Polished Map manual](https://github.com/Rangi42/polished-map/blob/8b9bdc2b8aac8c865809516c2123af69c498da0b/res/help.html)
- [Polished Map++ manual](https://github.com/Rangi42/polished-map/blob/27c1f8479107c7495ac0c1818900190a137da6e1/res/help.html)

The manuals and adaptations use LGPL-3.0-only.
Keep this notice and the LGPL and GPL texts with the distribution.
Keep the C++ literals in `master-help.html.inc` and `plusplus-help.html.inc` in the source archive.
Keep the associated `provenance.json` and `plusplus-provenance.json` records.
`.gitattributes` protects the CRLF bytes.

Copyright © 2026 Polished Map NG contributors for the four platform reference documents.
The converter expands the Windows and Unix constants.
It decodes HTML entities and spacing.
The JSON output keeps the paragraphs, list items, styles and links.
This folder contains no images, font files or copies of external pages.

Copyright © 2026 vulcandth and Polished Map NG contributors for the current manual.
`ng-help.html` adapts the section sequence, examples and lists for Polished Map NG.
It includes the attribute controls from the second manual.
The editor embeds `ng.json`. Only the source archive contains the four reference documents.

The editor uses `data-platform` to select paragraphs.
It expands `{{app}}`, `{{cmd}}`, `{{alt}}` and the shortcut variables for the current host.
Literal Control labels refer to physical keys.

Run `python tools/help_assets.py` to test the source hashes and generated documents.
Use `--write` to regenerate the JSON files without a network connection.
