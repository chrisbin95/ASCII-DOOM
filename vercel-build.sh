#!/usr/bin/env bash
set -euo pipefail

if ! command -v rustup >/dev/null 2>&1; then
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal --target wasm32-unknown-unknown
fi
source "$HOME/.cargo/env"
rustup target add wasm32-unknown-unknown
TRUNK_VERSION="0.22.2"
TRUNK_TMP="${TMPDIR:-/tmp}"
mkdir -p "$TRUNK_TMP"
TRUNK_ARCHIVE="$TRUNK_TMP/trunk-${TRUNK_VERSION}.tar.gz"
TRUNK_URL="https://github.com/trunk-rs/trunk/releases/download/v${TRUNK_VERSION}/trunk-x86_64-unknown-linux-gnu.tar.gz"
curl --proto '=https' --tlsv1.2 -fsSL "$TRUNK_URL" -o "$TRUNK_ARCHIVE"
curl --proto '=https' --tlsv1.2 -fsSL "${TRUNK_URL}.sha256" -o "${TRUNK_ARCHIVE}.sha256"
(cd "$(dirname "$TRUNK_ARCHIVE")" && sha256sum -c "$(basename "$TRUNK_ARCHIVE").sha256")
tar -xzf "$TRUNK_ARCHIVE" -C "$HOME/.cargo/bin"
trunk build --release
