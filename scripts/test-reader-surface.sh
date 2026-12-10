#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
runner=$(mktemp -d)
trap 'rm -rf "$runner"' EXIT
clang -fobjc-arc -framework AppKit -framework WebKit src/reader/webview.m tests/reader-surface.m -o "$runner/reader-surface"
"$runner/reader-surface" src/reader/page.html src/reader/page.js src/reader/page.css
