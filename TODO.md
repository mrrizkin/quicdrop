# Manual checks

These checks need a human and real hardware. Each item is run before a release.

## Android device

- [ ] Install a dev build that includes the `quicdrop` native module.
- [ ] Discover a peer on the same network from the mobile app.
- [ ] Send a file from the phone to a desktop peer.
- [ ] Receive a file from a desktop peer and open it from the saved location.
- [ ] Approve an incoming offer from an unknown device and reject a second one.
- [ ] Open a saved-address link and confirm it targets the stored device.
- [ ] Put the app in the background during discovery and during a transfer, then return.

## iOS device

- [ ] Request and install the `com.apple.developer.networking.multicast` entitlement; discovery
      sends and receives multicast itself, so the Info.plist keys alone are not enough.
- [ ] Install a dev build that includes the `quicdrop` native module.
- [ ] Accept the Local Network permission prompt and retry after denying it.
- [ ] Discover a peer on the same network from the mobile app.
- [ ] Send a file from the phone to a desktop peer.
- [ ] Receive a file from a desktop peer and open it from the saved location.
- [ ] Approve an incoming offer from an unknown device and reject a second one.
- [ ] Open a saved-address link and confirm it targets the stored device.
- [ ] Put the app in the background during discovery and during a transfer, then return.

## macOS and Windows desktop

- [ ] Build `quicdrop-desktop` on macOS and run a transfer to a Linux peer.
- [ ] Build `quicdrop-desktop` on Windows and run a transfer to a Linux peer.
- [ ] Confirm the window opens, discovers peers and survives a resize on both.

## Linux packaging

- [ ] Run `makepkg -f` in `packaging/arch` and install the resulting package.
- [ ] Launch `quicdrop-desktop` from the installed desktop entry and send a file.
- [ ] Run `flatpak-builder --user --force-clean` on `packaging/flatpak/dev.quicdrop.desktop.yml`.
- [ ] Install the Flatpak bundle and run a transfer with the sandbox permissions in place.

## Release signing and notarization

- [ ] Sign the Windows desktop binary and confirm SmartScreen accepts the signed build.
- [ ] Sign and notarize the macOS desktop binary and confirm Gatekeeper launches it.
- [ ] Verify the published release artifacts and `SHA256SUMS` match a rebuild from the tag.
