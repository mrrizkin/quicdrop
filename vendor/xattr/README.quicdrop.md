# Vendored `xattr` 0.2.3

Upstream 0.2.3 maps `ENOATTR` to `libc::ENOATTR`, which current `libc` releases no
longer define on Linux. `gpui_http_client` depends on `zed-async-tar`, which in
turn depends on this version, so the crate is vendored and patched to use
`ENODATA` (the Linux spelling) and keep `ENOATTR` on the BSD-family targets.

Patch applied to `src/sys/mod.rs` only; everything else is the crates.io release.
