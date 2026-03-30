AccessMesh - Step 6 Routing Layer (Wildcard SaaS MVP)

Goal
- Add SaaS-style wildcard subdomain routing to the local reverse-proxy router.

In scope for this step
- Represent route patterns: exact domains and `*.suffix` wildcard patterns.
- Deterministic routing priority:
  1) exact match
  2) wildcard match
  3) deny
- Conflict handling:
  - reject duplicate wildcards (same suffix)
  - preserve exact-match semantics

Domain semantics for MVP
- `*.appname.local` matches hosts like `foo.appname.local` and `bar.appname.local`.
- It does NOT match `appname.local` itself.

Deliverables (implemented scaffolding)
- `routing-core` updates:
  - `DomainPattern::Wildcard { suffix }`
  - `Router::parse_pattern()`
  - wildcard match and validation
- Client local resolution now automatically benefits from wildcard patterns.
