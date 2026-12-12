# quicdrop

Peer-to-peer file transfer over QUIC. Devices on the same link discover each other; elsewhere,
send by hostname or address.

```console
$ qd receive
qd receiving as "laptop" (4d915ba1) on 192.168.1.42:53320

$ qd send photos --to laptop
  ok      photos/IMG_4021.jpg (4.20 MiB)
  ok      photos/2024/beach.jpg (3.98 MiB)
sent 2 / 2 files in 0.4s (20.4 MiB/s)
```

## Install

```bash
cargo build --release
./target/release/qd --help
```

Rust 1.85+. Linux, macOS, Windows. Linux desktop builds need `wayland`,
`libxkbcommon`, `fontconfig`, `vulkan-icd-loader`, `libx11` and `libxcb` with their
development headers.

Prebuilt assets from the [releases page](https://github.com/mrrizkin/quicdrop/releases):

| Asset | Platform | Contains |
| --- | --- | --- |
| `quicdrop_<version>_amd64.deb` | Debian, Ubuntu | `quicdrop-desktop`, `qd`, `quicdropd` |
| `quicdrop-<version>-1.x86_64.rpm` | Fedora, RHEL | `quicdrop-desktop`, `qd`, `quicdropd` |
| `quicdrop-<version>-1-x86_64.pkg.tar.zst` | Arch, Artix | `quicdrop-desktop`, `qd`, `quicdropd` |
| `quicdrop-<version>-windows-x86_64-setup.exe` | Windows | installer with all three binaries |
| `quicdrop-<version>-macos-universal.dmg` | macOS | `QuicDrop.app`; `qd` and `quicdropd` live in `Contents/MacOS` |
| `quicdrop-<version>-android.apk` | Android | app, sideloaded |

```bash
sudo apt install ./quicdrop_<version>_amd64.deb    # Debian, Ubuntu
sudo dnf install ./quicdrop-<version>-1.x86_64.rpm # Fedora, RHEL
sudo pacman -U quicdrop-<version>-1-x86_64.pkg.tar.zst
```

Packages built on Ubuntu 22.04, so they need glibc 2.35 or newer. The Arch package is
rebuilt from `packaging/arch/PKGBUILD`.

## Usage

```bash
qd receive [--out DIR] [--policy ask|auto|deny]
qd peers [--timeout 4s]
qd send <PATHS...> --to <PEER> [-j 4]
qd trust [add <ID> | rm <ID> | list]
qd id
```

`--to` takes a device name, device id prefix, hostname, IP, or `ip:port`:

```bash
qd send report.pdf --to "Brave Otter"
qd send report.pdf --to 4d915ba1
qd send report.pdf --to laptop.tailnet.ts.net
qd send report.pdf --to 192.168.1.42:53320
```

Hostnames resolve through DNS, including Tailscale MagicDNS names and `100.x` addresses,
when UDP 53320 is reachable between nodes. Sending by address skips discovery and
certificate pinning.

Folders are walked recursively, symlinks skipped, and relative paths recreated on the
receiver. An existing unrelated file becomes `name (1).ext`; a leftover QuicDrop partial
resumes.

Names can repeat; the 8-character id shown next to a name is unique. When a name matches
several devices, `qd` lists the candidates instead of guessing. Send to one of their short
ids to pick exactly.

State is in `~/.config/quicdrop` (override `QD_CONFIG_DIR`):

| Path | Contents |
| --- | --- |
| `identity.key`, `identity.crt` | device certificate and key |
| `name.txt` | display name |
| `trusted.json` | approved device ids |
| `daemon.json` | loopback API address and bearer token |

Incoming offers from unknown devices prompt on the terminal, or are rejected when there is
no terminal. Deleting the directory creates a new device.

## Desktop app

```bash
cargo run -p quicdrop-desktop
```

The app is a GPUI window around an in-process `quicdropd` (loopback API on 53319); there is
no webview. Theme tokens live in `apps/desktop/src/theme.rs` and the window icons in
`apps/desktop/assets/icons`, which also holds the mark the sidebar draws. Every raster icon ships
from `scripts/render-icons.py`, which renders `assets/icons/quicdrop.svg` and
`assets/icons/quicdrop-mark.svg` into the desktop, mobile and store icons.

Peer rows show their id, and sends target the device id so the certificate is pinned. The
Add device dialog accepts a hostname or address with an optional label and port. Tailscale
peers are not discovered automatically, so add them by address. Settings → General renames
this device without changing its id or trust; Network lists the local addresses, including a
Tailscale `100.x` interface, click to copy.

## Mobile app

`apps/mobile` is an Expo app built with [bun](https://bun.sh); `crates/qd-mobile` exposes the
Rust engine over uniffi.

```bash
just mobile-check   # type-check and bundle Android and iOS
just mobile-native  # build the native libraries and bindings
```

The Android build needs a JDK 21, the Android NDK (`ANDROID_NDK_HOME`), `cargo-ndk` and the two
Android Rust targets. `just mobile-native` writes the engine and the uniffi bindings into the
local module, then `bunx expo prebuild --platform android` and Gradle produce the app; assemble
`assembleRelease`, not only `assembleDebug`, because R8 shrinks the uniffi bindings and the
module carries the keep rules for it.

A `dataSync` foreground service keeps the process alive while the screen is off: it reads the
daemon's loopback `/api/transfers` and reports progress in an ongoing notification, plus one
notification per finished transfer. On iOS the daemon takes a `beginBackgroundTask`, which iOS
limits to about 30 seconds; transfers resume when the app returns.

iOS builds the same module on macOS with Xcode, and needs the
`com.apple.developer.networking.multicast` entitlement from Apple for mDNS discovery; without it
users add peers by address. Release builds go through EAS Build, whose post-install hook runs
`scripts/mobile-native.sh` on the worker. `apps/mobile/README.md` has the commands, and
`packaging/store` holds the listing text and privacy policy.

## Repository layout

- `crates/qd-core` — protocol, discovery, sender, receiver.
- `crates/qd` — the `qd` CLI.
- `crates/qd-daemon` — `quicdropd`, the loopback HTTP/SSE API.
- `crates/qd-mobile` — uniffi wrapper around the engine for the mobile app.
- `apps/desktop` — GPUI desktop window.
- `apps/mobile` — Expo app built with bun.
- `assets/icons` — app icon sources and the rendered packaging icons.
- `packaging` — Arch recipe, desktop entry, AppStream data and the store listings.

## Protocol

QUIC on UDP 53320, discovery on 53321, ALPN `quicdrop/1`. One connection per transfer,
length-prefixed postcard frames on the control stream:

| Frame | Direction | Purpose |
| --- | --- | --- |
| `Hello` | sender → receiver → sender | version, device id, name, platform |
| `Offer` | sender → receiver | session id, `FileMeta{id,name,size,hash?}` |
| `Accept` / `Reject` | receiver → sender | per-file resume offset, or reason |
| `Complete` | receiver → sender | bytes written |
| `Error` / `Bye` | either | terminal |

Each file is cut into 8 MiB chunks that a pool of up to 4 workers sends over its own
bidirectional stream:

```text
FileHeader{session,id,offset,size,index,count}
payload
FileTrailer{id,hash}
FileAck{ok,hash,message}
```

A chunk is acked as soon as it is written; the last ack settles the whole-file digest. Peer
discovery uses mDNS and a UDP beacon in parallel.

## Security

- ECDSA P-256 identity, stored once; `device_id` is the blake3 fingerprint of the cert.
- Senders pin the receiver's fingerprint, so a spoofed device id fails the handshake.
- The receiver approves or rejects every offer before touching the disk.
- Sender-supplied names are relative paths: `..` is stripped, existing files are not
  overwritten.

The receiver does not authenticate the sender's certificate, so a trusted device id is
scoped to the channel the user approved, not to a signed long-term identity.

## License

MIT. See [LICENSE-MIT](LICENSE-MIT).
