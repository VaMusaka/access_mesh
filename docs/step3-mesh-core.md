AccessMesh - Step 3 Mesh Core (MVP)

Goal
- Implement the minimum mesh-core primitives needed for secure pairing and establishment of service sessions.

Non-goals for this step
- No full routing/vpn implementation.
- No wildcard SaaS routing (Phase 2+).

Interfaces (crate responsibilities)

auth-core
- Generate and persist device identity keypairs.
- Pairing record management: pending/approved/revoked.
- Session token issuance (short-lived) and verification hooks.

mesh-core
- Control-plane message definitions.
- Replay resistance primitives used by control-plane handling.
- A transport abstraction that can later be backed by a Tailscale-lite implementation.

MVP control-plane messages (contract)
- PairingRequest
  - from: client_device_id
  - host_device_id
  - pairing_code (one-time secret/code or derived)
  - nonce
  - timestamp
- PairingApproval
  - from: host_device_id
  - client_device_id
  - pairing_id
  - session_token_hint (host issues token after policy check)
  - nonce
  - timestamp
- ServiceSessionStart
  - from: client_device_id
  - host_device_id
  - service_id
  - requested_route (service-level; domain logic later)
  - nonce
  - timestamp
- ServiceSessionStop
  - from: client_device_id
  - host_device_id
  - session_id
  - nonce
  - timestamp

Replay resistance
- Each control-plane message includes `nonce` and `timestamp`.
- auth-core stores a bounded cache of recently-seen nonces per (device_id, message_type).
- Reject messages outside an allowed clock skew window.

Transport abstraction
- Provide a `MeshTransport` trait so host-agent and client-app can connect over an underlying encrypted overlay.
- For the MVP, implement an in-memory transport (tests/development) in addition to the real transport stub.

Step exit criteria
- Pairing request/approval flow is fully specified in code.
- ServiceSessionStart/Stop messages are defined with strict service binding (no ip:port fields).
- Replay resistance primitives are available for host-agent and client-app.
