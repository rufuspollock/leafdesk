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
rm -f "$bundle/Contents/Resources/Iosevka-License.txt" "$bundle/Contents/Resources/Font-License.txt"
install -m 644 assets/fonts/OFL.txt "$bundle/Contents/Resources/IBM-Plex-License.txt"
install -m 644 assets/fonts/OFL-literata.txt "$bundle/Contents/Resources/Literata-License.txt"
install -m 644 assets/fonts/OFL-source-sans.txt "$bundle/Contents/Resources/Source-Sans-License.txt"
install -m 644 assets/fonts/LICENSE-et-book.txt "$bundle/Contents/Resources/ET-Book-License.txt"
install -m 644 assets/fonts/OFL-ia-writer.txt "$bundle/Contents/Resources/iA-Writer-License.txt"
install -m 644 assets/fonts/NOTICE.md "$bundle/Contents/Resources/Font-Notice.md"
minimum_os=$(/usr/bin/vtool -show-build "$bundle/Contents/MacOS/leafdesk" | awk '$1 == "minos" {print $2; exit}')
/usr/bin/plutil -replace LSMinimumSystemVersion -string "$minimum_os" "$bundle/Contents/Info.plist"
# Ad-hoc signature with the hardened runtime, the same runtime a notarized release uses,
# so local runs and the CI launch probe catch anything the runtime would block.
codesign --force --sign - --options runtime "$bundle"
codesign --verify --strict "$bundle"
echo "$bundle"
