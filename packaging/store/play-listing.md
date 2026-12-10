# Play Store listing

Source text for the Google Play Console. Character limits are enforced by the console; the
numbers in brackets are the current length.

## App name (30)

```text
QuicDrop
```

## Short description (80)

```text
Send files to the devices around you, straight over the local network.
```

## Full description (4000)

```text
QuicDrop moves files between your phone and the computers and phones next to you, directly over
the local network. Nothing is uploaded to a server, there is no account to create, and there is
no size limit beyond the space on both devices.

HOW IT WORKS

Open the app and the devices on your Wi-Fi appear by name. Pick a device, choose files, and the
other side approves the transfer. Transfers run over QUIC, the same transport HTTP/3 uses, so a
large file moves at the speed of your network instead of the speed of your internet connection.

WHAT YOU GET

- Devices discovered automatically on the local network
- Send files or whole folders; the receiver sees names and sizes first
- Every incoming transfer is approved on the receiving device before it touches storage
- Interrupted transfers resume where they stopped, per file
- Received files are saved to the app's own folder and can be shared or opened with any app
- Remembered devices keep working after the name of a phone changes

PRIVACY

QuicDrop has no servers and collects no analytics. Files travel between the two devices only.
The app asks for local network access because that is the only way to find peers, and for
notification permission so a transfer can keep running while the screen is off.

REQUIREMENTS

Both devices need QuicDrop, and both need to be on the same network. Networks that isolate
clients from each other, such as guest Wi-Fi, block transfers; a phone hotspot or a home router
works.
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
