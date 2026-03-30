//! shared
//!
//! Cross-cutting types shared between host-agent, client-app, and core crates.

pub type ServiceId = String;
pub type RouteDomain = String;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Protocol {
    Http,
    Tcp,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ServiceClass {
    Dev,
    Sensitive,
    Restricted,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AuditLevel {
    Minimal,
    Normal,
    Verbose,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ServiceDefinition {
    pub id: ServiceId,
    pub name: String,
    pub target_host: String,
    pub target_port: u16,
    pub protocol: Protocol,
    pub enabled: bool,
    pub service_class: ServiceClass,
    pub allowed_devices: Vec<String>,
    pub allowed_domains: Vec<RouteDomain>,
    pub preserve_host_header: bool,
    pub max_concurrent_streams: u32,
    pub bandwidth_limit: u64,
    pub audit_level: AuditLevel,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AuditEventType {
    Pairing,
    ServiceChange,
    ForwardStart,
    ForwardStop,
    RoutingChange,
    PolicyDenied,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AuditOutcome {
    Allowed,
    Denied,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AuditEvent {
    pub event_type: AuditEventType,
    pub actor_device_id: Option<String>,
    pub service_id: Option<ServiceId>,
    pub domain: Option<RouteDomain>,
    pub outcome: Option<AuditOutcome>,
    pub timestamp_ms: u64,
    pub metadata: String,
}

pub fn placeholder() {}
