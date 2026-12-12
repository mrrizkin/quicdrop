# Agent Instructions

## Commands

```bash
just verify       # fmt check, clippy, workspace tests
just build        # release build of the workspace (qd, quicdropd, quicdrop-desktop)
just desktop      # run the GPUI desktop app
just mobile       # Expo dev server for the mobile app
just mobile-check # type-check and bundle the mobile app
```

## Layout

- `crates/qd-core` — engine: protocol, discovery, sender, receiver. No CLI or daemon concerns.
- `crates/qd` — `qd` CLI.
- `crates/qd-daemon` — `quicdropd`: loopback HTTP/SSE API, history, approval plumbing.
- `crates/qd-mobile` — uniffi wrapper around the engine for the mobile app.
- `apps/desktop` — GPUI window, a workspace member; no webview.
- `apps/mobile` — Expo app built with bun.
- `assets/icons/` — canonical packaging icons (`128x128.png`, `128x128@2x.png`, `icon.png`,
  `icon.ico`, `icon.icns`), rendered from `quicdrop.svg` and `quicdrop-mark.svg` by
  `scripts/render-icons.py`.
- `packaging/` — PKGBUILD under `arch/`, the `nfpm` definition for the Debian and RPM
  packages under `linux/`, the macOS `Info.plist`, the Windows Inno Setup script, and the
  Play/App Store listings under `store/`.
- `.github/workflows/` — `ci` gates, `release` artifacts on `v*` tags.

## Rules

- Behavior belongs in `qd-core`; hosts only wire it up.
- Comments carry what the code cannot say. A stale one goes away rather than being
  reworded, and code that needs a comment to be read is rewritten.
- Changing a frame shape or its meaning bumps `PROTO_VERSION`.
- Everything a peer sends is untrusted input; new limits get a constant and a check.
- The desktop window is GPUI Rust with no webview. Theme tokens live in `apps/desktop/src/theme.rs`.
- Mobile JavaScript lives in `apps/mobile` and stays type-clean (`bunx tsc --noEmit`). UI changes leave the loopback API untouched.
- Docs and comments state what is true now: no status, roadmap, or change history.
- Commit no build output, keys, `.env`, or local state.
- Never `pkill -f` a pattern that matches the invoking shell.
- Version tags are `v<YEAR>.<ISO week>.<patch>` in UTC, cut with `just tag`.

## Verification

Run `just verify` before finishing a change. Report checks that could not run and why.
