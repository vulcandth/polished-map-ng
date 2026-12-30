#!/usr/bin/env bash
# Install and remove only on a disposable GitHub runner.
set -euo pipefail
[[ "$GITHUB_ACTIONS" == true && "$RUNNER_ENVIRONMENT" == github-hosted ]]
package=polished-map-ng
app_id=$(<crates/gui/app-id.txt)
files=("$1"/*-linux-x64.deb)
[[ ${#files[@]} == 1 && -f "${files[0]}" ]]
deb=${files[0]}
[[ "$(dpkg-deb -f "$deb" Package)" == "$package" ]]
[[ "$(dpkg-deb -f "$deb" Architecture)" == amd64 ]]
desktop="/usr/share/applications/$app_id.desktop"
docs="/usr/share/doc/$package"
for path in "/usr/bin/$package" /usr/bin/polished-map "$desktop" "$docs"; do
    test ! -e "$path"
done
sudo apt-get install --no-install-recommends -y "$deb"
test "$(dpkg-query -W -f='${Version}' "$package")" = "$(dpkg-deb -f "$deb" Version)"
expected=$(python - "$docs/BUILD-INFO.json" <<'PY'
import json
from pathlib import Path
import sys
sys.path.insert(0, "tools")
from installers.debian import version

print(version(json.loads(Path(sys.argv[1]).read_text(encoding="utf-8"))))
PY
)
test "$expected" = "$(dpkg-deb -f "$deb" Version)"
desktop-file-validate "$desktop"
test -s "/usr/share/icons/hicolor/256x256/apps/$app_id.png"
test -x "/usr/bin/$package"
/usr/bin/polished-map --help
test -s "$docs/LICENSES/dependency-inventory.json"
test -s "$docs/REBUILD.md"
test -s "$docs/NOTICE.md"
sudo apt-get purge -y "$package"
for path in "/usr/bin/$package" /usr/bin/polished-map "$desktop" "$docs"; do
    test ! -e "$path"
done
