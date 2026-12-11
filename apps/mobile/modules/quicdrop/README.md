# QuicDrop Expo module

Runs the Rust daemon (`crates/qd-mobile`) inside the app and exposes `start`/`stop` to
JavaScript. Everything else goes through the daemon's loopback HTTP API.

## Building

`scripts/mobile-native.sh` builds the Rust engine and places the generated bindings where the
platform projects expect them:

- Android: `android/src/main/jniLibs/<abi>/libqd_mobile.so` plus the uniffi Kotlin sources in
  `android/src/main/java/uniffi/qd_mobile/`. Requires the Android NDK and `cargo-ndk`.
- iOS: `libs/qd_mobile.xcframework` plus the uniffi Swift sources and module map in
  `Generated/`. Requires macOS with Xcode.

Without those artifacts the JavaScript layer falls back to the demo engine, so the screens still
run in Expo Go and on the web.
