use forwarding_core::{ForwardingEngine, ForwardingRequest};
use routing_core::{DomainPattern, Route, Router};
use shared::Protocol;

use std::collections::{HashMap, HashSet};

/// Scaffold implementation of ForwardingControl for development/testing.
///
/// Real networking and control-plane message IO is introduced in later
/// completion steps.
#[allow(dead_code)]
pub struct ScaffoldForwardingControl {
    next_session: u64,
}

#[allow(dead_code)]
impl ScaffoldForwardingControl {
    pub fn new() -> Self {
        Self { next_session: 1 }
    }
}

impl forwarding_core::ForwardingControl for ScaffoldForwardingControl {
    fn start_remote_session(
        &mut self,
        req: &ForwardingRequest,
    ) -> Result<(String, Protocol), forwarding_core::ForwardingError> {
        let id = format!("sess-{}", self.next_session);
        self.next_session += 1;
        // Step 5 MVP returns a fixed protocol until service definitions
        // are wired in.
        let _ = req;
        Ok((id, Protocol::Http))
    }

    fn stop_remote_session(
        &mut self,
        _session_id: &String,
    ) -> Result<(), forwarding_core::ForwardingError> {
        Ok(())
    }
}

/// Client-side orchestration layer.
///
/// MVP scaffold: this does not implement actual networking, but defines
/// how routing decisions and forwarding sessions connect.
#[allow(dead_code)]
pub struct ClientCore {
    // Domain routes (exact match in Step 5).
    routes: Vec<Route>,

    // Forwarding session lifecycle (local ports and session metadata).
    forwarding: ForwardingEngine,

    // Service->session mapping for local reverse proxy resolution.
    service_to_session: HashMap<String, String>,
}

#[allow(dead_code)]
impl ClientCore {
    pub fn new(port_min: u16, port_max: u16) -> Self {
        Self {
            routes: Vec::new(),
            forwarding: ForwardingEngine::new(port_min, port_max),
            service_to_session: HashMap::new(),
        }
    }

    pub fn set_routes(&mut self, routes: Vec<Route>) -> Result<(), String> {
        routing_core::Router::validate(&routes).map_err(|e| format!("route validation: {e:?}"))?;
        self.routes = routes;
        Ok(())
    }

    /// Resolve an incoming Host header to a local port (if an active forwarding session exists).
    pub fn resolve_host_to_local_port(&self, host_header: &str) -> Option<u16> {
        let route = Router::match_host(host_header, &self.routes)?;
        let session_id = self.service_to_session.get(&route.service_id)?;
        let session = self.forwarding.get_session(session_id)?;
        Some(session.local_port)
    }

    /// Start a forwarding session for an explicitly approved service.
    ///
    /// Networking is provided by a ForwardingControl implementation later (Step 5 completion / Step 6).
    pub fn start_service_session<C: forwarding_core::ForwardingControl>(
        &mut self,
        control: &mut C,
        req: ForwardingRequest,
        preferred_local_port: Option<u16>,
    ) -> Result<String, forwarding_core::ForwardingError> {
        let session = self
            .forwarding
            .start_session(control, req, preferred_local_port)?;
        self.service_to_session
            .insert(session.service_id.clone(), session.session_id.clone());
        Ok(session.session_id.clone())
    }

    /// Example route builder for Step 5 exact match.
    pub fn build_exact_route(domain: &str, service_id: &str, preserve_host_header: bool) -> Route {
        Route {
            domain: DomainPattern::Exact(domain.to_string()),
            service_id: service_id.to_string(),
            preserve_host_header,
            enabled: true,
        }
    }

    pub fn active_local_ports(&self) -> &HashSet<u16> {
        self.forwarding.local_ports_in_use()
    }
}
