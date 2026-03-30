AccessMesh - Security Threat Model (Step 1)

Scope
- Secure service access broker over a private mesh overlay.
- No arbitrary destination forwarding; no remote command execution.

Assets
- Device identities (keypairs) and pairing records.
- Service definitions and their policy constraints.
- Session tokens (short-lived) and control-plane message integrity.
- Forwarded data streams for explicitly authorized services.
- Audit log events (for user verification).

Trust boundaries
- host-agent is authoritative for service registry and policy enforcement.
- client-app can request sessions but must not be able to bypass policy checks.
- routing-core and local DNS are advisory for client-side UX; host policy is final.

Attacker model
- malicious client that is paired but unauthorized for specific services.
- compromised client that tries to request arbitrary ip:port.
- malicious/misconfigured host that attempts to expose unintended targets.
- replay attacker re-sending old control-plane messages.
- confused-deputy attempts using domain routing ambiguity.

Security goals
1) Identity-first access
- Every control-plane action is tied to a validated device identity.

2) Explicit pairing
- No service access without host-approved pairing.

3) Per-service authorization
- Authorization is evaluated per `service_id` and per requested route.

4) No arbitrary destination
- Client requests only known service IDs/names.
- Host resolves `target_host:target_port` only from its own service registry.
- Any attempt to specify custom destination parameters is rejected.

5) Replay resistance
- Sessions use short-lived tokens and nonce/timestamp checking.

6) Fail closed routing
- Exact routes are preferred; wildcard routing (later) must not introduce ambiguity.
- Overlapping/ambiguous routes deny requests.

7) Audit guarantees
- Host emits audit events for pairing, service changes, forwarding start/stop, routing changes, and policy denials.
- Never log secrets, keys, or tokens.

Key mitigations to implement in later steps
- policy-core: hard validation of requested service_id and route request parameters.
- auth-core: session token issuance and replay protection.
- forwarding-core: strict binding of stream lifecycle to authorized service sessions.
