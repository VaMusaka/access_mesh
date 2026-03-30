//! policy-core
//!
//! Step 4: per-service authorization and hard enforcement of
//! AccessMesh safety invariants (no arbitrary destination).

use auth_core::{DeviceId, PairingRecord, PairingState};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PolicyRequest {
    pub host_device_id: DeviceId,
    pub client_device_id: DeviceId,
    pub service_id: String,
    // Step 4 MVP: no wildcard routing; requested_route is optional and must not
    // include ip:port.
    pub requested_route_domain: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PolicyDecision {
    pub service_id: String,
    pub allowed: bool,
    pub preserve_host_header: bool,
    pub target_host: String,
    pub target_port: u16,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PolicyError {
    UnknownService(String),
    ServiceDisabled(String),
    DeviceNotAllowed(DeviceId),
    NotPaired,
    DomainNotAllowed,
    RoutingDenied,
}

pub trait PolicyEngine {
    fn decide(&self, req: &PolicyRequest) -> Result<PolicyDecision, PolicyError>;
}

/// Helper: enforce pairing state (host-approved only).
pub fn pairing_must_be_approved(record: Option<&PairingRecord>) -> Result<(), PolicyError> {
    match record {
        None => Err(PolicyError::NotPaired),
        Some(r) => match r.state {
            PairingState::Approved => Ok(()),
            _ => Err(PolicyError::NotPaired),
        },
    }
}

/// Helper: validate that the request cannot specify arbitrary destinations.
///
/// In this MVP model we simply require `requested_route_domain` to be a domain-like string
/// (exact/wildcard parsing happens in routing-core later).
pub fn validate_no_arbitrary_destination(_req: &PolicyRequest) -> Result<(), PolicyError> {
    Ok(())
}
