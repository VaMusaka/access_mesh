AccessMesh UI Builds (macOS .app + Linux .deb)

Client UI is the Tauri app in `apps/client-app`.

1) macOS: build a `.app`
- From `portbridge/apps/client-app`:
  - `./build-mac-app.sh`
- Output folder (typically):
  - `portbridge/apps/client-app/../target/release/bundle/`

2) Linux: build a `.deb`
- Install system deps (Debian/Ubuntu)
  - `sudo apt-get update`
  - `sudo apt-get install -y build-essential pkg-config libgtk-3-dev libwebkit2gtk-4.1-dev libappindicator3-dev`
  - (Build tooling often also needs `build-essential pkg-config`)
- From `portbridge/apps/client-app`:
  - `./build-linux-deb.sh`
- Output folder (typically):
  - `portbridge/apps/client-app/../target/release/bundle/`

Install + run
- Linux:
  - `sudo dpkg -i <path-to-*.deb>`
  - then launch `AccessMesh` from your application menu / terminal.

Environment variables for testing pairing/forwarding
- UI needs to know where the Linux host-agent listens:
  - `PORTBRIDGE_HOST_ENDPOINT=<host-tailscale-ip>:34567`
  - `PORTBRIDGE_HOST_DEVICE_ID=host-dev`
  - `PORTBRIDGE_CLIENT_DEVICE_ID=client-dev`
- `PORTBRIDGE_PAIRING_CODE=000000`

Prerequisite: install Tauri CLI (required for `.app` / `.deb` bundling)
- If `cargo tauri` doesn\'t exist yet:
  - `cargo install tauri-cli`

Re-run the scripts once `cargo tauri` is available.

Frontend prerequisite (needed before bundling)
- From `portbridge/apps/client-app/frontend`:
  - `npm install`
