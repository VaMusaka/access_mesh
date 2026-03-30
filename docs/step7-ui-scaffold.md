AccessMesh - Step 7 UI Scaffold (Tauri + React)

Goal
- Provide a user-visible developer broker UI with explicit state and audit placeholders.

Implemented scaffolding
- Tauri backend commands (stubs): `list_hosts`, `list_services`, `start_forwarding`, `stop_forwarding`, `get_state_snapshot`.
- React UI with tabs:
  - Hosts / Devices
  - Services
  - Routing (domains)
  - Logs / Audit

Key behavior
- No stealth/background-only operation.
- UI reflects an explicit `state` string (offline/error placeholder).

Next completion steps
1) Wire commands to real core state (pairings, services, sessions).
2) Add onboarding/pair-host screen and service tables with start/stop.
3) Integrate audit event stream into `AuditScreen`.
