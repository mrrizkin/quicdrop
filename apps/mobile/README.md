# QuicDrop mobile

Expo app that runs the QuicDrop daemon (`crates/qd-mobile`, uniffi over the Rust engine) inside
the app process. The screens talk to that daemon over its loopback HTTP/SSE API, so the UI never
speaks QUIC itself. Without the native module a development build falls back to a demo backend;
a release build without it refuses to start and says so.

Package manager is bun.

## Run

```bash
bun install
bun run native        # Rust engine + bindings for the host platform
bun run android       # prebuild, Gradle, install on the attached device
```

A dev client is required: Expo Go cannot load `modules/quicdrop`. Use `bunx expo start --dev-client`
and open the installed app, or `bun run android` directly.

`just mobile-check` type-checks and bundles both platforms; that job needs no Android or Apple
toolchain.

## Android

Requirements: JDK 21, the NDK, `cargo-ndk`, and the `aarch64-linux-android` plus
`x86_64-linux-android` Rust targets. `scripts/mobile-native.sh android` (run from the repository
root) writes `libqd_mobile.so` for both ABIs into the module together with the uniffi Kotlin
sources; `bunx expo prebuild --platform android` then generates the project.

Assemble `assembleRelease` as well as `assembleDebug`: R8 shrinks and renames the uniffi bindings
that JNA looks up by name, so the module ships `consumer-rules.pro` and the release build is the
one that proves the keep rules still hold.

### Background transfers

`QuicdropService` is a `dataSync` foreground service started with the daemon. It keeps the
process alive while the screen is off, shows progress in an ongoing notification, and posts a
notification when a transfer finishes. It reads the daemon's loopback `/api/transfers`, so the
notification can never disagree with the transfer list in the app. The app asks for
`POST_NOTIFICATIONS` before the daemon starts; denying it leaves transfers working but silent.

The service ends with the daemon: `stop()` from JavaScript or the module's `OnDestroy`.

## iOS

Requirements: macOS with Xcode, a Rust toolchain with the three Apple targets, and CocoaPods.
`scripts/mobile-native.sh ios` builds `libqd_mobile.a` for device and simulator, generates the
Swift bindings and combines everything into `qd_mobile.xcframework` for the podspec.

Two platform rules matter:

- The Local Network prompt appears on the first multicast send. `NSLocalNetworkUsageDescription`
  explains it; denying it leaves discovery dead but manual addresses usable.
- Listing `_quicdrop._udp` in `NSBonjourServices` is cosmetic for `mdns-sd`, which sends and
  receives multicast itself. That path needs the `com.apple.developer.networking.multicast`
  entitlement, which Apple grants per account on request. Without it, discovery fails and users
  add peers by address.

Background time comes from `beginBackgroundTask` in `QuicdropModule`, which iOS limits to about
30 seconds. A transfer that outlives it is resumed when the app returns, because the engine
resumes per file.

## Name and received files

The device name comes from the engine: unless the user types one, `qd-core` mints a friendly pair
such as `Nimble Tiger` and stores it in `name.txt`, so a fresh install never appears as "Android"
next to a desktop called `Jolly Meadow`.

The engine writes into the app sandbox because a transfer needs a real path to resume a partial
file. Finished downloads then leave it, because a file the user cannot reach is not received:

- Android, default: `Downloads.kt` publishes each completed file to `Download/QuicDrop` through
  MediaStore, deletes the sandbox copy, and the app shares and reopens it by content uri.
- Android, chosen folder: Settings → Save folder opens the system picker. The app keeps a
  persistable storage-access-framework grant, so the choice survives a restart, and the finished
  file is moved into that tree instead.
- Android, typed path: with all-files access granted (`MANAGE_EXTERNAL_STORAGE`, the permission
  a terminal app such as Termux relies on), Settings → Save folder takes a path and the engine
  writes straight into it. The app re-applies that `out_dir` after every start, nothing is moved
  afterwards, and the sandbox stays untouched. Play requires a declaration for this permission,
  so the store listing cannot hide it; the folder picker above needs no such declaration.
- iOS: the sandbox is the app's Documents directory, and `UIFileSharingEnabled` plus
  `LSSupportsOpeningDocumentsInPlace` make it visible in the Files app under QuicDrop. A folder
  picked with the iOS picker is only readable for the session, so the app does not offer one.

In every case a second transfer with the same name replaces the first instead of piling up
`probe (1).bin` copies, and the sandbox keeps no duplicate.

## Release builds

Local release builds need the signing material the store expects; EAS Build supplies it.

```bash
bunx eas-cli login
bunx eas-cli build --platform android --profile production
bunx eas-cli build --platform ios --profile production
bunx eas-cli submit --platform android --profile production
```

`eas.json` keeps the version code and build number on EAS. `eas-build-post-install` runs
`scripts/eas-native.sh`, which installs the Rust toolchain and the platform targets on the
worker and then runs the same `scripts/mobile-native.sh` used locally — the Rust libraries are
built on the worker because they are ABI-specific and are not committed.

The first Android upload and the first iOS upload both need the store listings and screenshots
described in `packaging/store/`.

A `v*` tag also publishes `quicdrop-<version>-android.apk` from the release workflow, built on the
runner with the same steps as the native CI job. That APK is debug-signed for sideloading; Play
uploads still go through EAS.
