#!/usr/bin/env bash
# Builds leafdesk-core for the iPhone and its simulator and writes what the Xcode project
# needs into ios/Generated: LeafdeskCore.xcframework and the Swift bindings, LeafdeskCore.swift.
# Run it after changing anything in crates/, before building the app in Xcode.
set -euo pipefail
cd "$(dirname "$0")/.."
out=ios/Generated
work=target/ios-bindings
export IPHONEOS_DEPLOYMENT_TARGET=17.0
rustup target add aarch64-apple-ios aarch64-apple-ios-sim >/dev/null
cargo build -q -p leafdesk-ffi --release --target aarch64-apple-ios
cargo build -q -p leafdesk-ffi --release --target aarch64-apple-ios-sim
# The bindings are read from a (debug, quicker) build for this Mac.
cargo build -q -p leafdesk-ffi
rm -rf "$work" && mkdir -p "$work/headers" "$out"
cargo run -q -p leafdesk-ffi --features bindgen --bin uniffi-bindgen -- \
  generate --library target/debug/libleafdesk_ffi.dylib --language swift --out-dir "$work"
cp "$work/leafdesk_ffiFFI.h" "$work/headers/"
cp "$work/leafdesk_ffiFFI.modulemap" "$work/headers/module.modulemap"
# The XCFramework is written by hand rather than with xcodebuild -create-xcframework, which
# refuses to run on a Mac whose simulator support is not installed.
fw="$out/LeafdeskCore.xcframework"
rm -rf "$fw"
for slice in ios-arm64:aarch64-apple-ios ios-arm64-simulator:aarch64-apple-ios-sim; do
  dir="$fw/${slice%%:*}"
  mkdir -p "$dir"
  cp "target/${slice#*:}/release/libleafdesk_ffi.a" "$dir/"
  cp -R "$work/headers" "$dir/Headers"
done
cat > "$fw/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
	<key>AvailableLibraries</key>
	<array>
		<dict>
			<key>HeadersPath</key><string>Headers</string>
			<key>LibraryIdentifier</key><string>ios-arm64</string>
			<key>LibraryPath</key><string>libleafdesk_ffi.a</string>
			<key>SupportedArchitectures</key><array><string>arm64</string></array>
			<key>SupportedPlatform</key><string>ios</string>
		</dict>
		<dict>
			<key>HeadersPath</key><string>Headers</string>
			<key>LibraryIdentifier</key><string>ios-arm64-simulator</string>
			<key>LibraryPath</key><string>libleafdesk_ffi.a</string>
			<key>SupportedArchitectures</key><array><string>arm64</string></array>
			<key>SupportedPlatform</key><string>ios</string>
			<key>SupportedPlatformVariant</key><string>simulator</string>
		</dict>
	</array>
	<key>CFBundlePackageType</key><string>XFWK</string>
	<key>XCFrameworkFormatVersion</key><string>1.0</string>
</dict>
</plist>
PLIST
cp "$work/leafdesk_ffi.swift" "$out/LeafdeskCore.swift"
echo "Wrote $out/LeafdeskCore.xcframework and $out/LeafdeskCore.swift"
