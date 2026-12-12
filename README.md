# quicdrop

Direct file transfer over QUIC. Devices on the same link find each other and swap bytes peer to
peer; anything out of reach you address by hostname or IP.

No accounts, no relay, no copy parked on somebody else's disk. The sender opens a QUIC connection
to the receiver, the receiver accepts or refuses, the files go to disk there.

```console
$ qd receive
qd receiving as "laptop" (4d915ba1) on 192.168.1.42:53320

$ qd send photos --to laptop
  ok      photos/IMG_4021.jpg (4.20 MiB)
  ok      photos/2024/beach.jpg (3.98 MiB)
sent 2 / 2 files in 0.4s (20.4 MiB/s)
```

## Scope

- Not a sync client. Sending is a command you run, not a folder watcher.
- Not a share link. The other end has to be a QuicDrop device you can reach over UDP 53320.
- Not encrypted at rest. Files land as they are, where the receiver allowed them.
- Not magic over the internet. That case needs a working hostname and an open port.

## Install

```bash
cargo build --release
./target/release/qd --help
```

Rust 1.85+. Linux, macOS, Windows. Linux desktop builds need `wayland`, `libxkbcommon`,
`fontconfig`, `vulkan-icd-loader`, `libx11` and `libxcb` with their development headers.

Prebuilt assets from the [releases page](https://github.com/mrrizkin/quicdrop/releases):

| Asset | Platform | Contains |
| --- | --- | --- |
| `quicdrop_<version>_amd64.deb` | Debian, Ubuntu | `quicdrop-desktop`, `qd`, `quicdropd` |
| `quicdrop-<version>-1.x86_64.rpm` | Fedora, RHEL | `quicdrop-desktop`, `qd`, `quicdropd` |
| `quicdrop-<version>-1-x86_64.pkg.tar.zst` | Arch, Artix | `quicdrop-desktop`, `qd`, `quicdropd` |
| `quicdrop-<version>-windows-x86_64-setup.exe` | Windows | installer with all three binaries |
| `quicdrop-<version>-macos-universal.dmg` | macOS | `QuicDrop.app`; `qd` and `quicdropd` live in `Contents/MacOS` |
| `quicdrop-<version>-android.apk` | Android | app, sideloaded; no store listing |

```bash
sudo apt install ./quicdrop_<version>_amd64.deb    # Debian, Ubuntu
sudo dnf install ./quicdrop-<version>-1.x86_64.rpm # Fedora, RHEL
sudo pacman -U quicdrop-<version>-1-x86_64.pkg.tar.zst
```

Packages are built on Ubuntu 22.04 and want glibc 2.35 or newer. The Arch package is rebuilt from
`packaging/arch/PKGBUILD`.

## Usage

```bash
qd receive [--out DIR] [--policy ask|auto|deny]
qd peers [--timeout 4s]
qd send <PATHS...> --to <PEER> [-j 4]
qd trust [add <ID> | rm <ID> | list]
qd id
```

`--to` takes a device name, a device id prefix, a hostname, an IP, or `ip:port`:

```bash
qd send report.pdf --to "Brave Otter"
qd send report.pdf --to 4d915ba1
qd send report.pdf --to laptop.tailnet.ts.net
qd send report.pdf --to 192.168.1.42:53320
```

Hostnames resolve through DNS, Tailscale MagicDNS names and `100.x` addresses included, as long as
UDP 53320 is reachable both ways. Sending by address skips discovery and certificate pinning.

Folders are walked recursively, symlinks are skipped, relative paths are recreated on the
receiver. An unrelated file that already exists becomes `name (1).ext`; a leftover QuicDrop partial
resumes where it stopped.

Names repeat; the 8-character id next to a name does not. When a name matches several devices, `qd`
lists them and refuses to guess — send to one of their short ids.

State is in `~/.config/quicdrop` (override `QD_CONFIG_DIR`):

| Path | Contents |
| --- | --- |
| `identity.key`, `identity.crt` | device certificate and key |
| `name.txt` | display name |
| `trusted.json` | approved device ids |
| `daemon.json` | loopback API address and bearer token |

Offers from unknown devices prompt on the terminal, and are refused when there is no terminal to
prompt on. Delete the directory and you are a new device.

## Desktop app

```bash
cargo run -p quicdrop-desktop
```

A GPUI window around an in-process `quicdropd` (loopback API on 53319). No webview. Theme tokens
live in `apps/desktop/src/theme.rs`; the window icons, and the mark the sidebar draws, live in
`apps/desktop/assets/icons`. Every raster icon is rendered by `scripts/render-icons.py` from
`assets/icons/quicdrop.svg` and `assets/icons/quicdrop-mark.svg`, which is also where the mobile
and store icons come from.

Peer rows show their id, and a send targets that id, so the certificate is pinned. The Add device
dialog takes a hostname or address with an optional label and port; Tailscale peers are not
discovered, so add them by address. Settings → General renames this device without touching its id
or its trust, and Network lists the local addresses, Tailscale `100.x` included, for copying.

## Mobile app

`apps/mobile` is an Expo app built with [bun](https://bun.sh); `crates/qd-mobile` puts the Rust
engine behind uniffi.

```bash
just mobile-check   # type-check and bundle Android and iOS
just mobile-native  # build the native libraries and bindings
```

The Android build needs a JDK 21 or newer, the Android NDK (`ANDROID_NDK_HOME`), `cargo-ndk` and
the two Android Rust targets. `just mobile-native` writes the engine and the uniffi bindings into
the local module, then `bunx expo prebuild --platform android` and Gradle produce the app. Assemble
`assembleRelease`, not only `assembleDebug`: R8 shrinks the uniffi bindings, and the module carries
the keep rules for that.

A `dataSync` foreground service keeps the process alive with the screen off. It reads the daemon's
loopback `/api/transfers` and reports progress in an ongoing notification, plus one notification per
finished transfer. On iOS the daemon takes a `beginBackgroundTask`, which iOS caps at about 30
seconds; a transfer resumes when the app comes back.

iOS builds the same module on macOS with Xcode and needs the
`com.apple.developer.networking.multicast` entitlement from Apple for mDNS discovery. Without it,
users add peers by address. Release builds go through EAS Build, whose post-install hook runs
`scripts/mobile-native.sh` on the worker. `apps/mobile/README.md` has the commands; `packaging/store`
has the listing text and the privacy policy.

## Repository layout

- `crates/qd-core` — protocol, discovery, sender, receiver.
- `crates/qd` — the `qd` CLI.
- `crates/qd-daemon` — `quicdropd`, the loopback HTTP/SSE API.
- `crates/qd-mobile` — uniffi wrapper around the engine for the mobile app.
- `apps/desktop` — GPUI desktop window.
- `apps/mobile` — Expo app built with bun.
- `assets/icons` — icon sources, and the rendered packaging icons.
- `packaging` — Arch recipe, desktop entry, AppStream data and the store listings.

Behavior lives in `qd-core`. Everything else is a host that wires it up.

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

Each file is cut into 8 MiB chunks that a pool of up to 4 workers sends over its own bidirectional
stream:

```text
FileHeader{session,id,offset,size,index,count}
payload
FileTrailer{id,hash}
FileAck{ok,hash,message}
```

A chunk is acked once it is written; the last ack settles the whole-file digest. Discovery runs
mDNS and a UDP beacon in parallel, because either one alone is unreliable on some networks.

## Security

- ECDSA P-256 identity, stored once; `device_id` is the blake3 fingerprint of the cert.
- Senders pin the receiver's fingerprint, so a spoofed device id fails the handshake.
- The receiver approves or rejects every offer before touching the disk.
- Sender-supplied names are relative paths: `..` is stripped, existing files are not overwritten.

The receiver does not authenticate the sender's certificate. A trusted device id is therefore scoped
to the channel the user approved, not to a signed long-term identity.

## License

MIT. See [LICENSE-MIT](LICENSE-MIT).
