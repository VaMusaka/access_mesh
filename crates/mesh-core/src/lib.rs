//! mesh-core
//!
//! Step 3 contracts: control-plane message types and MVP transports.

use auth_core::{DeviceId, Nonce, PairingId, TimestampMs};

use serde::{Deserialize, Serialize};

pub mod control_plane {
    use super::*;

    pub type HostDeviceId = DeviceId;
    pub type ClientDeviceId = DeviceId;
    pub type ServiceId = String;

    #[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
    pub struct PairingRequest {
        pub from: ClientDeviceId,
        pub host_device_id: HostDeviceId,
        pub pairing_code: Vec<u8>,
        pub nonce: Nonce,
        pub timestamp_ms: TimestampMs,
        // MVP: overlay endpoint for direct transport (Tailscale IP:port).
        pub sender_endpoint: String,
    }

    #[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
    pub struct PairingApproval {
        pub from: HostDeviceId,
        pub client_device_id: ClientDeviceId,
        pub pairing_id: PairingId,
        pub session_token_hint: Vec<u8>,
        pub nonce: Nonce,
        pub timestamp_ms: TimestampMs,
        pub host_endpoint: String,
        pub outcome: bool,
    }

    #[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
    pub struct ServiceSessionStart {
        pub from: ClientDeviceId,
        pub host_device_id: HostDeviceId,
        pub service_id: ServiceId,
        pub requested_route: Option<String>,
        pub nonce: Nonce,
        pub timestamp_ms: TimestampMs,
        pub client_session_id: Vec<u8>,
    }

    #[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
    pub struct ServiceSessionStop {
        pub from: ClientDeviceId,
        pub host_device_id: HostDeviceId,
        pub session_id: Vec<u8>,
        pub nonce: Nonce,
        pub timestamp_ms: TimestampMs,
    }

    #[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
    pub struct ServiceSessionStopResponse {
        pub from: HostDeviceId,
        pub client_device_id: ClientDeviceId,
        pub session_id: Vec<u8>,
        pub outcome: bool,
        pub error: Option<String>,
        pub nonce: Nonce,
        pub timestamp_ms: TimestampMs,
    }

    #[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
    pub struct ServiceSessionStartResponse {
        pub from: HostDeviceId,
        pub client_device_id: ClientDeviceId,
        pub service_id: ServiceId,
        pub client_session_id: Vec<u8>,
        pub outcome: bool,
        pub error: Option<String>,
        pub nonce: Nonce,
        pub timestamp_ms: TimestampMs,
    }

    #[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
    pub enum ControlPlaneMessage {
        PairingRequest(PairingRequest),
        PairingApproval(PairingApproval),
        ServiceSessionStart(ServiceSessionStart),
        ServiceSessionStop(ServiceSessionStop),
        ServiceSessionStartResponse(ServiceSessionStartResponse),
        ServiceSessionStopResponse(ServiceSessionStopResponse),
    }
}

/// MVP transport abstraction.
///
/// For now this is intentionally synchronous and minimal; later steps will
/// replace it with async I/O tied to the real overlay.
pub trait MeshTransport {
    type Error;

    fn send(&self, peer_device_id: &DeviceId, msg: &[u8]) -> Result<(), Self::Error>;
    fn try_receive(&self) -> Result<Option<Vec<u8>>, Self::Error>;
}

pub mod transport;

pub mod udp_message_loop;

// Keep a placeholder function so we retain an obvious migration target.
pub fn placeholder() {
    // Step 3 scaffold: message contracts + transport trait.
}
