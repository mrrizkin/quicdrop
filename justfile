set shell := ["bash", "-eu", "-o", "pipefail", "-c"]

default:
    @just --list

fmt:
    cargo fmt --all

fmt-check:
    cargo fmt --all -- --check

lint:
    cargo clippy --workspace --all-targets -- -D warnings

test:
    cargo test --workspace

verify: fmt-check lint test

# Build the .deb and .rpm from a release build. Needs nfpm on PATH.
package-linux:
    ./scripts/package-linux.sh "$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml)" dist

# Next release tag for the current UTC ISO week.
next-version:
    ./scripts/next-version.sh

# Stamp that version, commit it and tag it.
tag:
    ./scripts/next-version.sh --create

build:
    cargo build --release

# Loopback end-to-end transfer benchmark (RUNS=5, PERF=1 to add perf counters).
bench:
    ./scripts/bench-transfer.sh

# Core-path micro-benchmarks: hashing, folder walk, offer framing.
bench-core:
    cargo run --release -p qd-core --example bench_core

desktop:
    cargo run -p quicdrop-desktop

# Expo dev server for the mobile app.
mobile:
    cd apps/mobile && bun install && bun run start

# Type-check the mobile app and bundle both platforms.
mobile-check:
    cd apps/mobile && bunx tsc --noEmit && bunx expo export --platform android --platform ios --output-dir dist

# Build the uniffi bindings and native libraries for Android and iOS.
mobile-native:
    ./scripts/mobile-native.sh

# Assemble the Android debug APK (needs ANDROID_NDK_HOME, cargo-ndk and a JDK 21).
mobile-apk:
    ./scripts/mobile-native.sh android
    cd apps/mobile && bun install && bunx expo prebuild --platform android --no-install
    cd apps/mobile/android && ./gradlew assembleDebug
