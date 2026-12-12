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
Files go between the devices next to you over Wi-Fi. No account, no upload, no size limit.
```

## Description (4000)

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
