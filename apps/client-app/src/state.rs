use std::sync::{Arc, Mutex};

use host_agent::HostAgent;

#[derive(Clone)]
pub struct HostAppState {
    pub host_agent: Arc<Mutex<HostAgent>>,
}
