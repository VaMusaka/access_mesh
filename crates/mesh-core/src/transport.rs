use super::MeshTransport;
use auth_core::DeviceId;

/// Development transport that keeps an in-memory inbox.
///
/// This is for contract verification and unit tests later; it is not
/// intended for production networking.
#[derive(Default)]
pub struct InMemoryTransport {
    inbox: std::sync::Mutex<std::collections::VecDeque<Vec<u8>>>,
}

impl InMemoryTransport {
    pub fn push_inbound(&self, msg: Vec<u8>) {
        let mut guard = self.inbox.lock().expect("mutex poisoned");
        guard.push_back(msg);
    }
}

impl MeshTransport for InMemoryTransport {
    type Error = String;

    fn send(&self, _peer_device_id: &DeviceId, _msg: &[u8]) -> Result<(), Self::Error> {
        // MVP placeholder: real transport will route over overlay.
        Ok(())
    }

    fn try_receive(&self) -> Result<Option<Vec<u8>>, Self::Error> {
        let mut guard = self.inbox.lock().map_err(|e| format!("mutex error: {e}"))?;
        Ok(guard.pop_front())
    }
}
