client-app (Tauri v2)

Merged MVP: this single desktop app embeds the `host-agent`.

- The host-agent starts on app launch using:
  - `PORTBRIDGE_HOST_DEVICE_ID` (default `host-dev`)
  - `PORTBRIDGE_HOST_BIND_ADDR` (default `0.0.0.0:34567`)
  - `PORTBRIDGE_HOST_ENDPOINT` (default `127.0.0.1:34567`)
- The UI then lists enabled services exported by the embedded host-agent.

Dev
- `npm --prefix frontend install`
- `cargo tauri dev`

Build
- `npm --prefix frontend install`
- `cargo tauri build`
