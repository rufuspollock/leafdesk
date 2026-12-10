#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
cargo build --release --locked
target=$(cargo metadata --no-deps --format-version 1 | /usr/bin/python3 -c 'import json,sys; print(json.load(sys.stdin)["target_directory"])')
bundle="$PWD/dist/Leafdesk.app"
mkdir -p "$bundle/Contents/MacOS" "$bundle/Contents/Resources"
install -m 755 "$target/release/leafdesk" "$bundle/Contents/MacOS/leafdesk"
install -m 644 scripts/Info.plist "$bundle/Contents/Info.plist"
install -m 644 assets/Leafdesk.icns "$bundle/Contents/Resources/Leafdesk.icns"
install -m 644 LICENSE "$bundle/Contents/Resources/License.txt"
install -m 644 assets/fonts/OFL.txt "$bundle/Contents/Resources/Font-License.txt"
install -m 644 assets/fonts/NOTICE.md "$bundle/Contents/Resources/Font-Notice.md"
codesign --force --sign - "$bundle"
codesign --verify --strict "$bundle"
echo "$bundle"
