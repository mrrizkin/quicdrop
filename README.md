# quicdrop

File transfer over QUIC between devices on the same link. No account, no relay, no webview.

```console
$ qd receive
qd receiving as "laptop" (4d915ba1) on 192.168.1.42:53320

$ qd send photos --to laptop
  ok      photos/IMG_4021.jpg (4.20 MiB)
  ok      photos/2024/beach.jpg (3.98 MiB)
sent 2 / 2 files in 0.4s (20.4 MiB/s)
```

`qd --help` has the flags. `--to` takes a name, an id prefix, a hostname, an IP or `ip:port`;
sending by address skips discovery and pinning. State is in `~/.config/quicdrop`, or wherever
`QD_CONFIG_DIR` points.

## Install

```bash
cargo build --release
```

Rust 1.85+. Linux desktop builds need `wayland`, `libxkbcommon`, `fontconfig`,
`vulkan-icd-loader`, `libx11` and `libxcb` with development headers.

From the [releases page](https://github.com/mrrizkin/quicdrop/releases):

| Asset | Platform |
| --- | --- |
| `quicdrop_<version>_amd64.deb` | Debian, Ubuntu |
| `quicdrop-<version>-1.x86_64.rpm` | Fedora, RHEL |
| `quicdrop-<version>-1-x86_64.pkg.tar.zst` | Arch, Artix |
| `quicdrop-<version>-windows-x86_64-setup.exe` | Windows |
| `quicdrop-<version>-macos-universal.dmg` | macOS |
| `quicdrop-<version>-android.apk` | Android, sideloaded |

```bash
sudo apt install ./quicdrop_<version>_amd64.deb
sudo dnf install ./quicdrop-<version>-1.x86_64.rpm
sudo pacman -U quicdrop-<version>-1-x86_64.pkg.tar.zst
```

Built on Ubuntu 22.04, so glibc 2.35 or newer. The Arch package comes from
`packaging/arch/PKGBUILD`.

## Layout

- `crates/qd-core` — protocol, discovery, sender, receiver. Behavior lives here.
- `crates/qd` — the `qd` CLI.
- `crates/qd-daemon` — `quicdropd`, loopback HTTP/SSE on 53319.
- `crates/qd-mobile` — uniffi wrapper for the Expo app.
- `apps/desktop` — GPUI window; `cargo run -p quicdrop-desktop`.
- `apps/mobile` — Expo app; see `apps/mobile/README.md`.
- `assets/icons` — icon sources rendered by `scripts/render-icons.py`.
- `packaging` — Arch recipe, desktop entry, AppStream data, store text.

Wire format: ALPN `quicdrop/1` on UDP 53320, discovery on 53321, frames in
`crates/qd-core/src/proto.rs`.

## License

MIT. See [LICENSE-MIT](LICENSE-MIT).
