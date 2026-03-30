AccessMesh - Step 1 Architecture Plan

This document defines the architecture decisions and interface contracts for the first production-grade iteration of AccessMesh.

1) Product constraints (hard requirements)
- Secure Service Access Broker (NOT a generic proxy / tunnel)
- macOS + Linux only
- No arbitrary destination forwarding (clients can only access host-defined services)
- No remote command execution
- No generic SOCKS/TCP tunneling modes
- Explicit pairing approved by the host
- Non-stealth (user-visible state, sessions, audit)

2) System components (high level)
2.1 host-agent (Rust daemon)
- Owns the service registry and policy enforcement.
- Handles pairing approvals.
- Streams service traffic for explicitly defined services only.

2.2 client-app (Tauri v2 + React + Rust core)
- Stores device identity.
- Pairs with hosts.
- Manages forwarding sessions for explicitly authorized services.
- Runs local reverse proxy and DNS helper (wildcard later).
- Shows audit/state to the user.

2.3 mesh-core (Rust)
- Private overlay (Tailscale-lite abstraction): identity, pairing, encrypted connections, relay fallback abstraction.
- Control-plane connectivity used by client and host to establish service sessions.

2.4 forwarding-core (Rust)
- Service-level forwarding only.
- Connection lifecycle management and limits.
- No arbitrary ip:port endpoints.

2.5 routing-core (Rust)
- Local reverse proxy routing based on Host header and route rules.
- Wildcard SaaS routing implemented after the MVP slice.

2.6 auth-core (Rust)
- Device identity (keypairs), pairing model, session tokens.

2.7 policy-core (Rust)
- Per-service authorization and limits enforcement.
- Validation of routing requests to ensure safety invariants.

3) Monorepo layout (planned)
- portbridge/apps/client-app
- portbridge/apps/host-agent
- portbridge/crates/mesh-core
- portbridge/crates/forwarding-core
- portbridge/crates/routing-core
- portbridge/crates/auth-core
- portbridge/crates/policy-core
- portbridge/crates/config-core
- portbridge/crates/shared
- portbridge/docs

4) Trust boundaries and safety invariants
Invariant A (identity-first):
- Every control-plane action is bound to a validated device identity.

Invariant B (explicit pairing):
- Host must approve pairing before the client can request any service session.

Invariant C (service broker model):
- Host defines: service name -> (target_host, target_port, protocol, limits, allowed devices/domains).

Invariant D (no arbitrary destinations):
- Client never supplies a destination ip:port.
- Client requests by service id/name only.
- Host resolves target endpoints strictly from registry.

Invariant E (deny by default):
- No services enabled by default.
- No trusted devices by default.
- No wildcard domains by default.

5) Protocol overview
5.1 Control plane
- Mutual authentication (identity-based).
- Session token issuance (short-lived), with policy checks.
- Messages: pairing request/approval, host service registry sync, session start/stop.

5.2 Data plane
- Per-service encrypted streams.
- Host receives a request referencing an approved service definition and streams data to the configured target endpoint.

6) Core data models (contracts)
6.1 DeviceIdentity
- device_id (public key fingerprint)
- public_key
- created_at

6.2 PairingRecord
- host_device_id
- client_device_id
- state: pending|approved|revoked
- approved_at
- (optional) audit correlation id

6.3 ServiceDefinition
- id
- name
- target_host (default 127.0.0.1)
- target_port
- protocol: http|tcp (phase-appropriate; http routing later)
- enabled
- service_class: dev|sensitive|restricted
- allowed_devices (exact device allowlist)
- allowed_domains (exact/wildcard later)
- preserve_host_header
- max_concurrent_streams
- bandwidth_limit
- audit_level

6.4 RouteModel (routing-core)
- domain: exact|wildcard
- service_id
- preserve_host_header
- enabled

6.5 AuditEvent
- event_type: pairing|service_change|forward_start|forward_stop|routing_change|policy_denied
- actor: host|client_device_id
- service_id (if applicable)
- domain (if applicable)
- timestamp
- outcome: allowed|denied
- metadata: non-secret (no tokens/keys)

7) Authorization flow (per-service)
- Client initiates request to start forwarding for `service_id`.
- policy-core checks:
  - pairing state approved
  - client identity is in allowed_devices
  - requested domain (if any) matches service allowed_domains and routing constraints
  - concurrency and bandwidth limits
- Host forwards only after passing all checks.

8) Routing model constraints
- Routing priority: exact match > wildcard match > deny.
- Overlapping or ambiguous routes are rejected and fail closed.

9) Failure modes and user-visible state
- offline: mesh not connected
- pairing: pending approval
- connected: control-plane established
- forwarding: active streams started
- error: policy denies, invalid config, or transport errors

10) MVP slicing (to keep production-grade)
- Phase 1 will implement:
  - identity + pairing + host service registry + explicit forwarding sessions
  - local reverse proxy routing without wildcard (exact host names only)
- Phase 2+ adds wildcard SaaS routing and richer domain management.

Verification checklist (Step 1 deliverables)
- [ ] Documented crate boundaries and interfaces
- [ ] Documented invariants for no arbitrary destination
- [ ] Documented authorization + audit event schema
- [ ] MVP slicing aligned with later wildcard work
