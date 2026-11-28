#!/usr/bin/env bash
set -euo pipefail

if ! command -v rustup >/dev/null 2>&1; then
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal --target wasm32-unknown-unknown
fi
if [ -f "$HOME/.cargo/env" ]; then
  source "$HOME/.cargo/env"
fi
rustup target add wasm32-unknown-unknown

TRUNK_VERSION="0.22.2"
TRUNK_TMP="${TMPDIR:-/tmp}"
BIN_DIR="$HOME/.local/bin"
mkdir -p "$TRUNK_TMP" "$BIN_DIR"
export PATH="$BIN_DIR:$PATH"

TRUNK_ARCHIVE="$TRUNK_TMP/trunk-${TRUNK_VERSION}.tar.gz"
TRUNK_URL="https://github.com/trunk-rs/trunk/releases/download/v${TRUNK_VERSION}/trunk-x86_64-unknown-linux-musl.tar.gz"
if curl --proto '=https' --tlsv1.2 -fsSL "$TRUNK_URL" -o "$TRUNK_ARCHIVE" \
  && curl --proto '=https' --tlsv1.2 -fsSL "${TRUNK_URL}.sha256" -o "${TRUNK_ARCHIVE}.sha256"; then
  EXPECTED_SHA="$(tr -d '[:space:]' < "${TRUNK_ARCHIVE}.sha256")"
  echo "${EXPECTED_SHA}  ${TRUNK_ARCHIVE}" | sha256sum -c -
  tar -xzf "$TRUNK_ARCHIVE" -C "$BIN_DIR"
else
  cargo install --locked trunk --version "$TRUNK_VERSION" --root "$HOME/.local"
fi

trunk build --release
