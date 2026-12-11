# Manual checks

These checks need a human, real hardware, or a store account. Each item is run before a release.

## Android device

- [ ] Install the release APK on an arm64 phone and confirm it starts without a development server.
- [ ] Discover a peer on the same network from the mobile app.
- [ ] Send a file from the phone to a desktop peer.
- [ ] Receive a file from a desktop peer and open it from the saved location.
- [ ] Approve an incoming offer from an unknown device and reject a second one.
- [ ] Open a saved-address link and confirm it targets the stored device.
- [ ] Start a large transfer, turn the screen off, and confirm the ongoing notification tracks it
      and that a finished transfer posts its own notification.
- [ ] Deny the notification permission and confirm transfers still complete.
- [ ] Repeat the background check with battery saver enabled.

## iOS device

- [ ] Request and install the `com.apple.developer.networking.multicast` entitlement; discovery
      sends and receives multicast itself, so the Info.plist keys alone are not enough.
- [ ] Build with EAS Build (needs an Apple Developer Program account) and install through
      TestFlight.
- [ ] Accept the Local Network permission prompt and retry after denying it.
- [ ] Discover a peer on the same network from the mobile app.
- [ ] Send a file from the phone to a desktop peer.
- [ ] Receive a file from a desktop peer and share it from the transfer sheet.
- [ ] Approve an incoming offer from an unknown device and reject a second one.
- [ ] Leave the app during a transfer, come back, and confirm it resumed.

## Store submission

- [ ] Publish `packaging/store/privacy.md` at a public URL and put that URL in both listings.
- [ ] Replace the issue-tracker support link with a mailbox in both listings.
- [ ] Capture at least two phone screenshots; the feature graphic is already in
      `packaging/store/feature-graphic.png`.
- [ ] Fill the Play Console data safety answers and the App Store privacy answers from
      `packaging/store`.
- [ ] Upload the first Android build to internal testing and the first iOS build to TestFlight.
- [ ] Submit both for review.

## macOS and Windows desktop

- [ ] Build `quicdrop-desktop` on macOS and run a transfer to a Linux peer.
- [ ] Build `quicdrop-desktop` on Windows and run a transfer to a Linux peer.
- [ ] Confirm the window opens, discovers peers and survives a resize on both.

## Linux packaging

- [ ] Install the package built by `packaging/arch/PKGBUILD` and launch `quicdrop-desktop` from the
      installed desktop entry, then send a file.
- [ ] Install the bundle built from `packaging/flatpak/dev.quicdrop.desktop.yml` and run a transfer
      with the sandbox permissions in place.

## Release signing and notarization

- [ ] Sign the Windows desktop binary and confirm SmartScreen accepts the signed build.
- [ ] Sign and notarize the macOS desktop binary and confirm Gatekeeper launches it.
- [ ] Verify the published release artifacts and `SHA256SUMS` match a rebuild from the tag.
