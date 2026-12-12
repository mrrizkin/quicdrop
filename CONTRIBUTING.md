# Contributing

QuicDrop is a Rust workspace with a GPUI desktop window, an Expo mobile app and a uniffi
wrapper for the engine. Behaviour lives in `qd-core`; the hosts only wire it up.

## Setup

- Rust 1.82 or newer, with the `rustfmt` and `clippy` components.
- [just](https://github.com/casey/just) for the repository recipes.
- Linux desktop builds need the `wayland`, `libxkbcommon`, `fontconfig`, `vulkan`
  (`vulkan-icd-loader`), `libx11` and `libxcb` development packages.
- [bun](https://bun.sh) for the mobile app.

```bash
just verify       # fmt check, clippy with -D warnings, workspace tests
just build        # release build of the workspace (qd, quicdropd, quicdrop-desktop)
just desktop      # run the GPUI desktop app
just mobile       # Expo dev server for the mobile app
just mobile-check # type-check and bundle the mobile app
just package-linux # build the .deb and .rpm (needs nfpm on PATH)
```

`just bench` runs a loopback transfer end to end; `just bench-core` covers hashing, the
folder walk and offer framing.

## Layout

- `crates/qd-core` — protocol, discovery, sender, receiver.
- `crates/qd` — the `qd` CLI.
- `crates/qd-daemon` — `quicdropd`: loopback HTTP/SSE API, history, approval plumbing.
- `crates/qd-mobile` — uniffi wrapper around the engine for the mobile app.
- `apps/desktop` — GPUI desktop window, a workspace member.
- `apps/mobile` — Expo app built with bun.
- `assets/icons` — canonical packaging icons, rendered from the SVGs there by
  `scripts/render-icons.py`.
- `packaging` — Arch recipe, the `nfpm` definition for the Debian and RPM packages, the
  macOS bundle metadata, the Windows installer script, the desktop entry and AppStream data.

## Rules

- Run `just verify` before sending a change. CI additionally runs a fmt check, clippy and
  a `--locked` build for the desktop crate, plus a type-check and bundle of the mobile app.
- Changing a frame shape or its meaning bumps `PROTO_VERSION` in
  `crates/qd-core/src/proto.rs`.
- Everything a peer sends is untrusted input. A new limit gets a constant and a check.
- The desktop window is GPUI Rust with no webview; theme tokens are in `apps/desktop/src/theme.rs`.
- Mobile JavaScript lives in `apps/mobile` and must stay type-clean (`bunx tsc --noEmit`).
- Docs and comments describe what is true now, not status, roadmap or history.
- Commit no build output, keys, `.env`, or local state.

## Pull requests

- Use the prefixes the history already follows: `feat`, `fix`, `build`, `chore`, `docs`,
  `refactor`, `packaging`, with a scope such as `fix(desktop):`.
- Keep a pull request to one topic and say what changed and why.
- Update the README when user-visible behaviour changes.
- Releases are cut from `main` by maintainers with `just tag`; tags are
  `v<YEAR>.<ISO week>.<patch>` in UTC.

## Conduct

Participation is covered by the [Code of Conduct](CODE_OF_CONDUCT.md).
