//! auth-core
//!
//! Step 3 contracts: device identity, pairing records, and session-token hooks.

pub type DeviceId = String;
pub type PairingId = String;
pub type Nonce = [u8; 16];
pub type TimestampMs = u64;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PairingState {
    Pending,
    Approved,
    Revoked,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeviceIdentity {
    pub device_id: DeviceId,
    // Public key bytes (storage/encoding handled by a later step).
    pub public_key: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PairingRecord {
    pub host_device_id: DeviceId,
    pub client_device_id: DeviceId,
    pub pairing_id: PairingId,
    pub state: PairingState,
    pub approved_at_ms: Option<TimestampMs>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SessionToken {
    // Token bytes (format/encoding handled later).
    pub token: Vec<u8>,
    pub expires_at_ms: TimestampMs,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReplayContext {
    // Logical cache key for replay detection.
    pub message_type: &'static str,
    pub device_id: DeviceId,
}

pub trait IdentityStore {
    fn load_device_identity(&self) -> Result<DeviceIdentity, String>;
    fn store_pairing_record(&self, record: &PairingRecord) -> Result<(), String>;
    fn get_pairing_record(&self, host_device_id: &DeviceId, client_device_id: &DeviceId) -> Result<Option<PairingRecord>, String>;
}

pub trait TokenSigner {
    fn issue_session_token(&self, pairing_id: &PairingId, expires_at_ms: TimestampMs) -> Result<SessionToken, String>;
    fn verify_session_token(&self, token: &SessionToken) -> Result<(), String>;
}

/// Replay protection primitives used by message handlers.
pub trait ReplayCache {
    fn check_and_insert(&self, ctx: &ReplayContext, nonce: &Nonce, timestamp_ms: TimestampMs) -> Result<(), String>;
}

pub fn placeholder() {
    // Keep crate buildable while interfaces are fleshed out.
}
