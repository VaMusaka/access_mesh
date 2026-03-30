#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
APP_DIR="$ROOT_DIR/apps/client-app"

cd "$APP_DIR"

linux_build() {
  echo "== Building Linux .deb =="
  ./build-linux-deb.sh
}

mac_build() {
  echo "== Building macOS .app =="
  ./build-mac-app.sh
}

uname_s="$(uname -s)"
if [[ "$uname_s" == "Linux" ]]; then
  linux_build &
  pid=$!

  echo "macOS build requires a macOS runner; skipping in this environment."
  wait $pid
  exit 0
fi

if [[ "$uname_s" == "Darwin" ]]; then
  mac_build &
  pid=$!

  echo "Linux build requires a Linux runner; skipping in this environment."
  wait $pid
  exit 0
fi

echo "Unsupported OS: $uname_s"
exit 1
