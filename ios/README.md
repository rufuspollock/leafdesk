# Leafdesk for iPhone and iPad

The first step of the phone app (Beads leaf-42u.9): it lists the library, searches it and shows each work's highlights and comments, all through the same Rust engine as the Mac (`crates/leafdesk-core`, reached through `crates/leafdesk-ffi`). It only reads. Plan and reasons: [docs/research/iphone-app.md](../docs/research/iphone-app.md).

## Build

1. `./scripts/build-ios-core.sh` from the repository root. It builds the engine for the iPhone and its simulator and writes `ios/Generated/` (the `LeafdeskCore.xcframework` and the Swift bindings). Run it again after changing anything in `crates/`. `ios/Generated/` is not committed.
2. Open `ios/Leafdesk.xcodeproj` in Xcode 16 or later. Files added to `ios/Leafdesk/` join the app on their own.
3. To put it on your phone: Xcode ▸ Settings ▸ Accounts, sign in with your Apple ID; pick your team under the target's Signing & Capabilities; connect the phone and press Run. A free Apple ID install lasts 7 days.

Checking it compiles without signing: `xcodebuild -project ios/Leafdesk.xcodeproj -scheme Leafdesk -destination generic/platform=iOS CODE_SIGNING_ALLOWED=NO build`.

## The library on the phone

Until the app fetches the library itself (leaf-42u.5), copy the library folder (with its `sources/` and `files/`) into the app with the Files app: On My iPhone ▸ Leafdesk ▸ `library`. Pull down on the home screen to read it again.
