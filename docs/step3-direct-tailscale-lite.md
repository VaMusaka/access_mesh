AccessMesh - Direct Tailscale-lite Integration (MVP)

What this adds
- A direct UDP control-plane message loop (`mesh-core`), so a Linux host-agent and a macOS client-app can exchange:
  - pairing (PairingRequest -> PairingApproval)
  - service session start (ServiceSessionStart -> ServiceSessionStartResponse)
  - service session stop (ServiceSessionStop -> ServiceSessionStopResponse)

How it behaves
- The client sends messages to `PORTBRIDGE_HOST_ENDPOINT` (must be reachable over the private mesh/Tailscale-lite network).
- The host-agent listens on `PORTBRIDGE_HOST_BIND_ADDR`.
- The example service (`service_id = "example"`) is enabled by default in the host-agent for MVP.

Run configuration (env vars)
Host (Linux)
- `PORTBRIDGE_HOST_DEVICE_ID` (default `host-dev`)
- `PORTBRIDGE_HOST_BIND_ADDR` (default `0.0.0.0:34567`)
- `PORTBRIDGE_HOST_ENDPOINT` (default `127.0.0.1:34567`)

Client (macOS)
- `PORTBRIDGE_CLIENT_DEVICE_ID` (default `client-dev`)
- `PORTBRIDGE_HOST_DEVICE_ID` (default `host-dev`)
- `PORTBRIDGE_HOST_ENDPOINT` (set to host's Tailscale IP, e.g. `100.x.y.z:34567`)
- `PORTBRIDGE_PAIRING_CODE` (default `000000`)

Verification checklist
- Start `host-agent` on Linux.
- Start `client-app` on macOS.
- In the UI: Services -> click `Start` on `example`.
- The UI should display a `Session: <hex>` if the control-plane handshake succeeded.
- Then click `Stop` to verify the stop acknowledgement.
