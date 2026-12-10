#!/usr/bin/env bash
# Builds the Rust engine on an EAS Build worker, where the repository root is only reachable
# through the uploaded checkout. `eas-build-post-install` runs this before Gradle or Xcode.
set -euo pipefail

platform="${EAS_BUILD_PLATFORM:-android}"
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"

if [[ ! -x "$root/scripts/mobile-native.sh" ]]; then
  echo "eas-native: $root/scripts/mobile-native.sh is missing." >&2
  echo "eas-native: upload the repository root, not only apps/mobile." >&2
  exit 1
fi

if ! command -v cargo >/dev/null; then
  echo "eas-native: installing a Rust toolchain" >&2
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs |
    sh -s -- -y --profile minimal --default-toolchain stable
  # shellcheck disable=SC1091
  source "$HOME/.cargo/env"
fi

add_targets() {
  rustup target add "$@" >/dev/null
}

case "$platform" in
  android)
    # The NDK ships with the Android image but its path is not always exported.
    if [[ -z "${ANDROID_NDK_HOME:-}" && -n "${ANDROID_HOME:-}" && -d "$ANDROID_HOME/ndk" ]]; then
      export ANDROID_NDK_HOME="$(find "$ANDROID_HOME/ndk" -maxdepth 1 -mindepth 1 -type d | sort -V | tail -1)"
    fi
    if [[ -z "${ANDROID_NDK_HOME:-}" ]]; then
      echo "eas-native: no NDK found; set ANDROID_NDK_HOME" >&2
      exit 1
    fi
    add_targets aarch64-linux-android x86_64-linux-android
    if ! command -v cargo-ndk >/dev/null; then
      cargo install cargo-ndk --locked
    fi
    ;;
  ios)
    add_targets aarch64-apple-ios aarch64-apple-ios-sim x86_64-apple-ios
    ;;
  *)
    echo "eas-native: unknown EAS_BUILD_PLATFORM '$platform'" >&2
    exit 2
    ;;
esac

"$root/scripts/mobile-native.sh" "$platform"
