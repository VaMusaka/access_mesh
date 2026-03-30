AccessMesh - Step 5 Client Core (MVP scaffold)

Goal
- Implement the client-side orchestration for secure service access.

In MVP scope for this step (no wildcard SaaS routing yet)
1) Device identity storage (auth-core)
2) Pairing workflow orchestration (no generic tunnel)
3) Service forwarding session lifecycle for explicit services
4) Local reverse proxy routing by `Host` header with exact-match routes only
5) Port-clash avoidance helpers (auto-assign local ports) as pure logic

Key safety rule
- The client must never accept arbitrary destinations (no custom ip:port).
- Local reverse proxy only forwards to forwarding sessions created from approved services.

Deliverables
- `apps/client-app` crate scaffold
- `forwarding-core`: service forwarding session contracts + lifecycle interfaces
- `routing-core`: exact host->service route matching + conflict checking

Exit criteria
- Forwarding-core exposes a clean API boundary so Step 6 can add wildcard routing.
- Routing-core deterministically selects the right service for an exact host.
