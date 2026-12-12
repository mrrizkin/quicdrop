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
QuicDrop moves files between your phone and the machines next to it, over the local network.
Nothing goes to a server, there is no account to create, and the only limit is the free space on
both ends.

HOW IT WORKS

Open the app and the devices on your Wi-Fi appear by name. Pick one, choose files, and the other
side approves before anything is written. Transfers run over QUIC, the transport HTTP/3 uses, so a
large file moves at the speed of your network instead of the speed of your internet connection.

WHAT IT DOES

- Finds devices on the local network, by mDNS or by broadcast
- Sends files and folders; the receiver sees names and sizes before it accepts
- Every incoming transfer is approved on the receiving device before it touches storage
- Interrupted transfers resume per file, at the byte they stopped on
- Received files land in the app's folder and can be shared or opened with any app
- A remembered device keeps working after the phone changes its name

PRIVACY

There are no servers and no analytics. Files travel between the two devices and stop there.
Local network access is what finding peers takes; the notification permission is what keeps a
transfer running with the screen off.

REQUIREMENTS

Both devices need QuicDrop, and both need to be on the same network. Networks that isolate clients
from each other, guest Wi-Fi for instance, block transfers. A phone hotspot or a home router works.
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
