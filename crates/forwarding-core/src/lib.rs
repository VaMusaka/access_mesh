//! forwarding-core
//!
//! Step 5: service forwarding session contracts and lifecycle boundaries.

use auth_core::DeviceId;
use shared::{Protocol, ServiceId};

use std::collections::{HashMap, HashSet};

pub type SessionId = String;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ForwardingRequest {
    pub service_id: ServiceId,
    pub remote_host_device_id: DeviceId,
    // Step 5 MVP: no arbitrary destinations; the host selects the target
    // endpoint from its service registry.
    pub requested_domain: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ForwardingSession {
    pub session_id: SessionId,
    pub service_id: ServiceId,
    pub remote_host_device_id: DeviceId,
    pub protocol: Protocol,
    pub local_port: u16,
    // Later steps fill in more routing info.
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ForwardingError {
    PortUnavailable,
    Denied(String),
    UnknownService,
    Internal(String),
}

/// Pure port allocator used to avoid local port clashes.
pub struct PortAllocator {
    preferred: Option<u16>,
    min_port: u16,
    max_port: u16,
}

impl PortAllocator {
    pub fn new(preferred: Option<u16>, min_port: u16, max_port: u16) -> Self {
        Self {
            preferred,
            min_port,
            max_port,
        }
    }

    pub fn allocate(
        &self,
        used: &HashSet<u16>,
    ) -> Result<u16, ForwardingError> {
        if let Some(p) = self.preferred {
            if p >= self.min_port && p <= self.max_port && !used.contains(&p) {
                return Ok(p);
            }
        }

        for p in self.min_port..=self.max_port {
            if !used.contains(&p) {
                return Ok(p);
            }
        }
        Err(ForwardingError::PortUnavailable)
    }
}

/// Boundary trait: the client core provides remote control-plane connectivity
/// and the forwarding engine only requires a way to start/stop authorized
/// sessions.
pub trait ForwardingControl {
    fn start_remote_session(&mut self, req: &ForwardingRequest) -> Result<(SessionId, Protocol), ForwardingError>;
    fn stop_remote_session(&mut self, session_id: &SessionId) -> Result<(), ForwardingError>;
}

pub struct ForwardingEngine {
    sessions: HashMap<SessionId, ForwardingSession>,
    used_local_ports: HashSet<u16>,
    port_min: u16,
    port_max: u16,
}

impl ForwardingEngine {
    pub fn new(port_min: u16, port_max: u16) -> Self {
        Self {
            sessions: HashMap::new(),
            used_local_ports: HashSet::new(),
            port_min,
            port_max,
        }
    }

    pub fn start_session<C: ForwardingControl>(
        &mut self,
        control: &mut C,
        req: ForwardingRequest,
        preferred_local_port: Option<u16>,
    ) -> Result<&ForwardingSession, ForwardingError> {
        let (session_id, protocol) = control.start_remote_session(&req)?;

        let allocator = PortAllocator::new(preferred_local_port, self.port_min, self.port_max);
        let local_port = allocator.allocate(&self.used_local_ports)?;

        let session = ForwardingSession {
            session_id: session_id.clone(),
            service_id: req.service_id.clone(),
            remote_host_device_id: req.remote_host_device_id.clone(),
            protocol,
            local_port,
        };

        self.used_local_ports.insert(local_port);
        self.sessions.insert(session_id.clone(), session);
        Ok(self.sessions.get(&session_id).expect("just inserted"))
    }

    pub fn stop_session<C: ForwardingControl>(
        &mut self,
        control: &mut C,
        session_id: &SessionId,
    ) -> Result<(), ForwardingError> {
        let session = self
            .sessions
            .remove(session_id)
            .ok_or_else(|| ForwardingError::Internal("missing session".into()))?;

        self.used_local_ports.remove(&session.local_port);
        control.stop_remote_session(session_id)?;
        Ok(())
    }

    pub fn get_session(&self, session_id: &SessionId) -> Option<&ForwardingSession> {
        self.sessions.get(session_id)
    }

    pub fn local_ports_in_use(&self) -> &HashSet<u16> {
        &self.used_local_ports
    }
}

// Placeholder to keep API surface discoverable.
pub fn placeholder() {}
