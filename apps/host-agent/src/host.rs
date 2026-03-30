use auth_core::{DeviceId, PairingId, PairingRecord, PairingState};
use mesh_core::control_plane::ControlPlaneMessage;
use policy_core::{PolicyDecision, PolicyError, PolicyEngine, PolicyRequest};
use shared::{AuditLevel, Protocol, ServiceClass, ServiceDefinition};

use std::collections::HashMap;

pub struct HostAgent {
    host_device_id: DeviceId,
    host_endpoint: String,
    services: HashMap<String, ServiceDefinition>,
    pairings: HashMap<(String, String), PairingRecord>, // (host_device_id, client_device_id)
    // MVP session tracking for stop acknowledgements.
    sessions: HashMap<(String, String, Vec<u8>), String>, // (host_device_id, client_device_id, client_session_id) -> service_id
    #[allow(dead_code)]
    audit_log: Vec<shared::AuditEvent>,
}

impl HostAgent {
    pub fn new(host_device_id: DeviceId, host_endpoint: String) -> Self {
        let default_service = ServiceDefinition {
            id: "example".to_string(),
            name: "Example".to_string(),
            target_host: "127.0.0.1".to_string(),
            target_port: 0,
            protocol: Protocol::Http,
            enabled: false,
            service_class: ServiceClass::Dev,
            allowed_devices: Vec::new(),
            allowed_domains: Vec::new(),
            preserve_host_header: true,
            max_concurrent_streams: 0,
            bandwidth_limit: 0,
            audit_level: AuditLevel::Minimal,
        };

        let mut services = HashMap::new();
        services.insert(default_service.id.clone(), default_service);

        Self {
            host_device_id,
            host_endpoint,
            services,
            pairings: HashMap::new(),
            sessions: HashMap::new(),
            audit_log: Vec::new(),
        }
    }

    pub fn handle_message(
        &mut self,
        msg: ControlPlaneMessage,
    ) -> Result<Option<ControlPlaneMessage>, PolicyError> {
        match msg {
            ControlPlaneMessage::PairingRequest(req) => {
                let pairing_id = format!("pair-{}", uuid_stub());
                let host_device_id = req.host_device_id.clone();
                let client_device_id = req.from.clone();
                let nonce = req.nonce;
                let timestamp_ms = req.timestamp_ms;
                let record = PairingRecord {
                    host_device_id: host_device_id.clone(),
                    client_device_id: client_device_id.clone(),
                    pairing_id: pairing_id.clone(),
                    state: PairingState::Pending,
                    approved_at_ms: None,
                };
                self.pairings
                    .insert((record.host_device_id.clone(), record.client_device_id.clone()), record);

                // MVP: auto-approve based on presence; production will require
                // explicit host approval UI.
                if let Some(r) = self.pairings.get_mut(&(host_device_id, client_device_id.clone())) {
                    r.state = PairingState::Approved;
                }

                Ok(Some(ControlPlaneMessage::PairingApproval(
                    mesh_core::control_plane::PairingApproval {
                        from: self.host_device_id.clone(),
                        client_device_id,
                        pairing_id,
                        session_token_hint: Vec::new(),
                        nonce,
                        timestamp_ms,
                        host_endpoint: self.host_endpoint.clone(),
                        outcome: true,
                    },
                )))
            }
            ControlPlaneMessage::PairingApproval(approval) => {
                // In a real broker, this message is sent host->client.
                // For MVP wiring, allow updating internal state when received.
                if let Some(r) = self
                    .pairings
                    .get_mut(&(approval.from.clone(), approval.client_device_id.clone()))
                {
                    r.state = PairingState::Approved;
                    r.approved_at_ms = None;
                }

                Ok(None)
            }
            ControlPlaneMessage::ServiceSessionStart(req) => {
                // Enforce pairing + per-service authorization.
                let host_device_id = req.host_device_id.clone();
                let client_device_id = req.from.clone();
                let service_id = req.service_id.clone();
                let requested_route_domain = req.requested_route.clone();
                let client_session_id = req.client_session_id.clone();
                let nonce = req.nonce;
                let timestamp_ms = req.timestamp_ms;

                let record = self
                    .pairings
                    .get(&(host_device_id.clone(), client_device_id.clone()));

                let _ = policy_core::pairing_must_be_approved(record)?;
                let policy_req = PolicyRequest {
                    host_device_id,
                    client_device_id,
                    service_id,
                    requested_route_domain,
                };

                let decide_res = self.decide(&policy_req);

                match decide_res {
                    Ok(_decision) => {
                        // Track the session so stop can acknowledge it.
                        let key = (
                            self.host_device_id.clone(),
                            policy_req.client_device_id.clone(),
                            client_session_id.clone(),
                        );
                        self.sessions
                            .insert(key, policy_req.service_id.clone());

                        Ok(Some(ControlPlaneMessage::ServiceSessionStartResponse(
                            mesh_core::control_plane::ServiceSessionStartResponse {
                                from: self.host_device_id.clone(),
                                client_device_id: policy_req.client_device_id,
                                service_id: policy_req.service_id,
                                client_session_id,
                                outcome: true,
                                error: None,
                                nonce,
                                timestamp_ms,
                            },
                        )))
                    }
                    Err(e) => Ok(Some(ControlPlaneMessage::ServiceSessionStartResponse(
                        mesh_core::control_plane::ServiceSessionStartResponse {
                            from: self.host_device_id.clone(),
                            client_device_id: policy_req.client_device_id,
                            service_id: policy_req.service_id,
                            client_session_id,
                            outcome: false,
                            error: Some(format!("{e:?}")),
                            nonce,
                            timestamp_ms,
                        },
                    ))),
                }
            }
            ControlPlaneMessage::ServiceSessionStop(_stop) => {
                // TODO: verify later steps; MVP checks only pairing existence
                // and whether the session exists.
                let client_device_id = _stop.from.clone();
                let client_session_id = _stop.session_id.clone();
                let host_device_id = _stop.host_device_id.clone();

                let key = (host_device_id, client_device_id.clone(), client_session_id.clone());
                let existed = self.sessions.contains_key(&key);
                if existed {
                    self.sessions.remove(&key);
                }

                Ok(Some(ControlPlaneMessage::ServiceSessionStopResponse(
                    mesh_core::control_plane::ServiceSessionStopResponse {
                        from: self.host_device_id.clone(),
                        client_device_id,
                        session_id: client_session_id,
                        outcome: existed,
                        error: if existed { None } else { Some("unknown session".to_string()) },
                        nonce: _stop.nonce,
                        timestamp_ms: _stop.timestamp_ms,
                    },
                )))
            }
            ControlPlaneMessage::ServiceSessionStartResponse(_resp) => Ok(None),
            ControlPlaneMessage::ServiceSessionStopResponse(_resp) => Ok(None),
        }
    }

    pub fn enable_service(&mut self, svc: ServiceDefinition) {
        self.services.insert(svc.id.clone(), svc);
    }

    pub fn host_device_id(&self) -> DeviceId {
        self.host_device_id.clone()
    }

    pub fn host_endpoint(&self) -> String {
        self.host_endpoint.clone()
    }

    pub fn set_host_endpoint(&mut self, endpoint: String) {
        self.host_endpoint = endpoint;
    }

    pub fn enabled_service_ids(&self) -> Vec<String> {
        self.services
            .iter()
            .filter_map(|(id, svc)| (svc.enabled).then_some(id.clone()))
            .collect()
    }

    pub fn approve_pairing(&mut self, host_device_id: DeviceId, client_device_id: DeviceId, pairing_id: PairingId) {
        let record = PairingRecord {
            host_device_id: host_device_id.clone(),
            client_device_id: client_device_id.clone(),
            pairing_id,
            state: PairingState::Approved,
            approved_at_ms: None,
        };
        self.pairings.insert((host_device_id, client_device_id), record);
    }
}

fn uuid_stub() -> u64 {
    // No UUID crate in the scaffold.
    // Step 4 production will replace this with a real randomness source.
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

impl PolicyEngine for HostAgent {
    fn decide(&self, req: &PolicyRequest) -> Result<PolicyDecision, PolicyError> {
        let svc = self
            .services
            .get(&req.service_id)
            .ok_or_else(|| PolicyError::UnknownService(req.service_id.clone()))?;

        if !svc.enabled {
            return Err(PolicyError::ServiceDisabled(req.service_id.clone()));
        }
        if !svc.allowed_devices.is_empty() && !svc.allowed_devices.contains(&req.client_device_id) {
            return Err(PolicyError::DeviceNotAllowed(req.client_device_id.clone()));
        }

        // No wildcard routing support in Step 4 MVP.
        // requested_route is either None or represents a future exact Host header.
        Ok(PolicyDecision {
            service_id: svc.id.clone(),
            allowed: true,
            preserve_host_header: svc.preserve_host_header,
            target_host: svc.target_host.clone(),
            target_port: svc.target_port,
        })
    }
}
