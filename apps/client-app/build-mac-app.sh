#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
APP_DIR="$ROOT_DIR/apps/client-app"

cd "$APP_DIR"

if ! cargo tauri --version >/dev/null 2>&1; then
  echo "Missing Tauri CLI. Install with: cargo install tauri-cli" >&2
  exit 1
fi

# Build a macOS .app bundle (and optionally .dmg) using Tauri.
# Requires: Rust target for macOS + Tauri CLI + Xcode/CLT.

echo "Building macOS app bundle..."

cargo tauri build --bundles app

echo "Done. Output is in: $APP_DIR/../target/release/bundle/"
