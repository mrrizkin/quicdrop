#!/usr/bin/env bash
set -euo pipefail

# Builds the .deb and .rpm from the binaries already built into target/release.
# Needs nfpm on PATH: go install github.com/goreleaser/nfpm/v2/cmd/nfpm@v2.41.3
#
# Usage: scripts/package-linux.sh <version> <outdir>

version="${1:?usage: package-linux.sh <version> <outdir>}"
out="${2:?usage: package-linux.sh <version> <outdir>}"

cd "$(dirname "${BASH_SOURCE[0]}")/.."
mkdir -p "$out"

export QUICDROP_VERSION="$version"

nfpm package --config packaging/linux/nfpm.yaml --packager deb \
	--target "$out/quicdrop_${version}_amd64.deb"
nfpm package --config packaging/linux/nfpm.yaml --packager rpm \
	--target "$out/quicdrop-${version}-1.x86_64.rpm"

ls -l "$out"
