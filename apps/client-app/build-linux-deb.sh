#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
APP_DIR="$ROOT_DIR/apps/client-app"

cd "$APP_DIR"

if ! cargo tauri --version >/dev/null 2>&1; then
  echo "Missing Tauri CLI. Install with: cargo install tauri-cli" >&2
  exit 1
fi

# Build a Linux .deb using Tauri.
# Requires Debian-based deps (Gtk/WebKit): libgtk-3-0, libwebkit2gtk-4.1-0, etc.

echo "Building Linux .deb..."

cargo tauri build --bundles deb

echo "Done. Output is in: $APP_DIR/../target/release/bundle/"
