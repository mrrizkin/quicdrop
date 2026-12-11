#!/usr/bin/env bash
# Builds the Rust engine for the mobile targets and drops the bindings where the platform
# projects read them. Run from the repository root.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
module="$root/apps/mobile/modules/quicdrop"
crate="qd-mobile"
lib_name="libqd_mobile"

cd "$root"

# The host build is a dylib on macOS and a shared object elsewhere; uniffi reads either.
host_library() {
  case "$(uname -s)" in
    Darwin) echo "target/debug/${lib_name}.dylib" ;;
    *) echo "target/debug/${lib_name}.so" ;;
  esac
}

bindgen() {
  if [[ ! -x target/debug/uniffi-bindgen ]]; then
    cargo build -p "$crate" --features cli --bin uniffi-bindgen
  fi
  target/debug/uniffi-bindgen "$@"
}

# The JNA-free path would need a JNI layer; uniffi's Kotlin bindings are generated from the
# library metadata, so one host build is enough to emit them for every ABI.
build_host_library() {
  cargo build -p "$crate" --features cli --lib
}

android() {
  if ! command -v cargo-ndk >/dev/null; then
    echo "android: cargo-ndk is required (cargo install cargo-ndk)" >&2
    return 1
  fi
  if [[ -z "${ANDROID_NDK_HOME:-}" && -z "${NDK_HOME:-}" ]]; then
    echo "android: set ANDROID_NDK_HOME to the NDK that should be used" >&2
    return 1
  fi

  build_host_library
  bindgen generate --library "$(host_library)" \
    --language kotlin --out-dir "$module/android/src/main/java" --no-format

  local jni="$module/android/src/main/jniLibs"
  rm -rf "$jni"
  mkdir -p "$jni"
  cargo ndk -t arm64-v8a -t x86_64 -o "$jni" build --release -p "$crate"
  echo "android: engine and bindings written to $jni"
}

ios() {
  if [[ "$(uname -s)" != "Darwin" ]]; then
    echo "ios: building the xcframework needs macOS with Xcode" >&2
    return 1
  fi

  build_host_library
  mkdir -p "$module/ios/Generated"
  bindgen generate --library "$(host_library)" \
    --language swift --out-dir "$module/ios/Generated" --no-format

  local out="$module/ios/libs"
  rm -rf "$out" "$module/.build-ios"
  mkdir -p "$out"

  local targets=(aarch64-apple-ios aarch64-apple-ios-sim x86_64-apple-ios)
  for target in "${targets[@]}"; do
    cargo build --release -p "$crate" --target "$target"
    mkdir -p "$module/.build-ios/$target"
    cp "target/$target/release/${lib_name}.a" "$module/.build-ios/$target/"
  done

  # xcodebuild rejects two simulator architectures as separate libraries, so the Apple
  # Silicon and Intel simulator archives become one universal slice first.
  lipo -create \
    "$module/.build-ios/aarch64-apple-ios-sim/${lib_name}.a" \
    "$module/.build-ios/x86_64-apple-ios/${lib_name}.a" \
    -output "$module/.build-ios/${lib_name}-simulator.a"

  xcodebuild -create-xcframework \
    -library "$module/.build-ios/aarch64-apple-ios/${lib_name}.a" \
    -library "$module/.build-ios/${lib_name}-simulator.a" \
    -output "$out/qd_mobile.xcframework"
  rm -rf "$module/.build-ios"
  echo "ios: engine and bindings written to $module/ios"
}

case "${1:-all}" in
  android) android ;;
  ios) ios ;;
  all)
    status=0
    android || status=$?
    ios || status=$?
    exit "$status"
    ;;
  *)
    echo "usage: $0 [android|ios|all]" >&2
    exit 2
    ;;
esac
