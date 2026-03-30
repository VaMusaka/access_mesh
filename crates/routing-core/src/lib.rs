//! routing-core
//!
//! Step 5: exact Host header -> service_id routing contracts.

use shared::ServiceId;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DomainPattern {
    Exact(String),
    // Represents "*.suffix" (e.g. "*.appname.local").
    Wildcard { suffix: String },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Route {
    pub domain: DomainPattern,
    pub service_id: ServiceId,
    pub preserve_host_header: bool,
    pub enabled: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RouteError {
    DuplicateExactDomain(String),
    OverlappingWildcard(String),
    DisabledRoutesOnly,
}

pub struct Router;

impl Router {
    pub fn match_host<'a>(host_header: &str, routes: &'a [Route]) -> Option<&'a Route> {
        let host = host_header.trim().trim_end_matches(':');

        // Priority: exact > wildcard > deny.
        let mut exact_matches: Vec<&Route> = routes
            .iter()
            .filter(|r| r.enabled)
            .filter(|r| matches!(&r.domain, DomainPattern::Exact(_)))
            .filter(|r| match &r.domain {
                DomainPattern::Exact(d) => d.eq_ignore_ascii_case(host),
                _ => false,
            })
            .collect();
        exact_matches.sort_by_key(|_| 0);
        exact_matches.pop()
            .or_else(|| {
                routes
                    .iter()
                    .filter(|r| r.enabled)
                    .find(|r| matches!(&r.domain, DomainPattern::Wildcard { .. }))
                    .and_then(|r| {
                        // Wildcard match: later step will tighten semantics.
                        if let DomainPattern::Wildcard { suffix } = &r.domain {
                            // suffix should include the leading dot (".appname.local")
                            // so host needs at least one extra label.
                            if host.ends_with(suffix) {
                                let stem = host[..host.len() - suffix.len()].trim_end_matches('.');
                                if !stem.is_empty() && !stem.contains('.') {
                                    return Some(r);
                                }
                            }
                        }
                        None
                    })
            })
    }

    /// Parse a user pattern into DomainPattern.
    ///
    /// Supported forms:
    /// - `example.local` -> Exact
    /// - `*.appname.local` -> Wildcard
    pub fn parse_pattern(pattern: &str) -> Result<DomainPattern, RouteError> {
        let p = pattern.trim();
        if let Some(rest) = p.strip_prefix("*.") {
            if rest.is_empty() {
                return Err(RouteError::OverlappingWildcard(pattern.to_string()));
            }
            // Ensure suffix begins with a dot so matching is unambiguous.
            let suffix = if rest.starts_with('.') {
                rest.to_string()
            } else {
                format!(".{rest}")
            };
            Ok(DomainPattern::Wildcard { suffix })
        } else {
            Ok(DomainPattern::Exact(p.to_string()))
        }
    }

    pub fn validate(routes: &[Route]) -> Result<(), RouteError> {
        let enabled: Vec<&Route> = routes.iter().filter(|r| r.enabled).collect();
        if enabled.is_empty() {
            return Err(RouteError::DisabledRoutesOnly);
        }

        // Exact duplicate detection.
        let mut seen_exact = std::collections::HashSet::new();
        for r in enabled.iter().copied() {
            if let DomainPattern::Exact(d) = &r.domain {
                let key = d.to_ascii_lowercase();
                if !seen_exact.insert(key.clone()) {
                    return Err(RouteError::DuplicateExactDomain(d.clone()));
                }
            }
        }

        // Overlapping wildcard checks can be added in Step 6.
        let mut seen_wildcards = std::collections::HashSet::new();
        for r in enabled.iter().copied() {
            if let DomainPattern::Wildcard { suffix } = &r.domain {
                let key = suffix.to_ascii_lowercase();
                if !seen_wildcards.insert(key.clone()) {
                    return Err(RouteError::OverlappingWildcard(suffix.clone()));
                }
            }
        }

        Ok(())
    }
}

// Placeholder to keep API surface discoverable.
pub fn placeholder() {}
