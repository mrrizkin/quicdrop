# App Store listing

Source text for App Store Connect. The numbers in brackets are character counts against the
limits App Store Connect enforces.

## Name (30)

```text
QuicDrop
```

## Subtitle (30)

```text
Local file transfer, no cloud
```

## Promotional text (170)

```text
Send files between the devices next to you over Wi-Fi. No account, no upload, no size limit.
```

## Description (4000)

```text
QuicDrop moves files between your iPhone and the computers and phones next to you, directly over
the local network. Nothing is uploaded to a server, there is no account to create, and the only
size limit is the free space on both devices.

HOW IT WORKS

Open the app and the devices on your Wi-Fi appear by name. Pick a device, choose files, and the
other side approves the transfer. Transfers run over QUIC, the same transport HTTP/3 uses, so a
large file moves at the speed of your network instead of the speed of your internet connection.

WHAT YOU GET

- Devices discovered automatically on the local network
- Send files or whole folders; the receiver sees names and sizes first
- Every incoming transfer is approved on the receiving device before it touches storage
- Interrupted transfers resume where they stopped, per file
- Received files are saved in the app and can be shared or opened with any app
- Remembered devices keep working after a phone is renamed

PRIVACY

QuicDrop has no servers and collects no analytics. Files travel between the two devices only.
The app asks for local network access because that is the only way to find peers, and for
notification permission so a transfer can keep running while the screen is off.

REQUIREMENTS

Both devices need QuicDrop and must be on the same network. Networks that isolate clients from
each other, such as guest Wi-Fi, block transfers; a phone hotspot or a home router works.
```

## Keywords (100, comma separated)

```text
file transfer,share,airdrop,local,offline,lan,wifi,direct,quic,nearby,no cloud,send files
```

## Support and marketing

- Category: Utilities
- Support URL, privacy policy URL: see `README.md` in this directory.
- Copyright: the holder named in `LICENSE-MIT`.

## App privacy

- Data not collected from this app: no analytics, no crash reporting, no identifiers.
- Data linked to the user: none.
- Tracking: none, so no App Tracking Transparency prompt.
- Local network usage is described in `NSLocalNetworkUsageDescription` and is required to find
  peers.

## Review notes

Add this to the "Notes for review" field:

```text
The app talks only to devices on the same local network, over QUIC on UDP port 53320. It
publishes and browses a mDNS service on UDP port 53321 to find peers. NSLocalNetworkUsageDescription
covers the prompt. The account also requests the com.apple.developer.networking.multicast
entitlement; without it discovery is unavailable but manual addresses still work.
```
