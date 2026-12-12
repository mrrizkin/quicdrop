# Play Store listing

Source text for the Google Play Console. Character limits are enforced by the console; the
numbers in brackets are the current length.

## App name (30)

```text
QuicDrop
```

## Short description (80)

```text
Send files to the devices on your network. No account, no relay.
```

## Full description (4000)

```text
QuicDrop sends files between your phone and the devices on the same network, over QUIC. No
account, no server in the middle, and no size limit beyond the free space on both ends.

Open the app and the devices on your Wi-Fi appear by name. Pick one, choose files, and the other
side approves before anything is written. An interrupted transfer resumes where it stopped, per
file. Received files land in the app's folder and can be shared or opened with any app.

There are no servers and no analytics. Local network access is what finding peers takes; the
notification permission is what keeps a transfer running with the screen off.

Both devices need QuicDrop and must be on the same network. Guest Wi-Fi that isolates clients
blocks transfers; a hotspot or a home router works.
```

## Categorisation

- Category: Tools
- Tags: file transfer, share, local network, offline
- Contact email, privacy policy URL: see `README.md` in this directory.

## Graphics

- App icon: `icon-512.png` (512×512 PNG).
- Feature graphic: `feature-graphic.png` (1024×500 PNG).
- Phone screenshots: at least two, captured from a device, not yet produced.

## Data safety

Every answer is "no collection, no sharing":

- No data collected: nothing leaves the device, and there is no telemetry endpoint.
- No data shared with third parties.
- Data in transit: encrypted in transit (TLS 1.3 inside QUIC).
- Files and settings are stored only on the device and are removed by uninstalling the app.
- No account, so no deletion request flow is needed.
