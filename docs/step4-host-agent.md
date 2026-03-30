AccessMesh - Step 4 Host Agent (MVP scaffold)

Goal
- Implement the host-agent core responsibilities: service registry ownership and per-service policy enforcement.

Scope for this step
- Provide a host-agent state object that owns:
  - service registry (service definitions, enabled/disabled)
  - pairing approvals (approved/denied)
  - audit event sink (placeholder)
- Provide a policy decision engine that:
  - allows access only to enabled, registered services
  - checks device allowlists (when configured)
  - rejects requests for unknown/disabled services
- Keep networking and transport binding out of scope (next sub-steps).

Key safety rule enforced here
- No arbitrary destination: requests are evaluated only by `service_id`.

Deliverables (current scaffold)
- `apps/host-agent` crate with `HostAgent` skeleton
- `policy-core` with `PolicyRequest`, `PolicyDecision`, `PolicyEngine` interface
- `shared` models for `ServiceDefinition` and audit types

Next step completion
- Wire Step 3 `ControlPlaneMessage` handling:
  - PairingRequest -> create pending pairing
  - Host approval -> PairingRecord state -> PairingApproval message
  - ServiceSessionStart -> policy decision -> forward session start
