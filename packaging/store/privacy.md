# Privacy policy

The text both stores ask for. It has to be reachable at a public URL before submission; the file
in this directory is the source, not the published page.

QuicDrop is a local network file transfer tool. It does not collect personal data.

## What the app stores on the device

- **Identity key and certificate** — generated on first launch in the app's private storage, used
  to identify this device to peers.
- **Settings and trust list** — the device name, the approval policy, and the ids of devices you
  chose to remember.
- **Received files** — saved in the app's own folder until you delete them or uninstall the app.

All of it stays in the app sandbox and is removed when the app is uninstalled. On Android the
system backup may copy app data if you enabled backup for the device.

## Network traffic

- Discovery sends and listens for mDNS and UDP beacons on the local network.
- Transfers connect to the other device directly, over QUIC on UDP 53320, encrypted with TLS 1.3.
- The app talks to its own daemon on `127.0.0.1`; that traffic never leaves the device.

There is no QuicDrop server. No telemetry, crash reporting, advertising, or analytics SDK is
included, and no data is shared with third parties.

## Permissions

- **Local network (iOS)** — required to find and reach peers.
- **Multicast (iOS, when granted)** — required for mDNS discovery.
- **Wi-Fi multicast lock (Android)** — required to receive discovery packets.
- **Notifications (Android)** — required for the foreground service that keeps a transfer alive
  while the screen is off. Denying it leaves transfers working without progress notifications.
- **File access** — only the files you pick in the system document picker, and the app's own
  download folder.

## Children

The app is not directed at children and collects no data about anyone.

## Changes

A change to this policy ships with the release that makes it necessary; the published page keeps
the current text only.

## Contact

Open an issue at <https://github.com/mrrizkin/quicdrop/issues>.
