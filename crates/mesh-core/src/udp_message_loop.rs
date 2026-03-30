use std::net::UdpSocket;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use bincode;

use crate::control_plane::ControlPlaneMessage;

pub struct UdpLoopConfig {
    pub bind_addr: String,
    pub socket_read_timeout_ms: u64,
}

pub fn run_udp_control_plane<F>(cfg: UdpLoopConfig, mut on_message: F) -> Result<(), String>
where
    F: FnMut(ControlPlaneMessage, std::net::SocketAddr) -> Option<ControlPlaneMessage>,
{
    let socket = UdpSocket::bind(&cfg.bind_addr).map_err(|e| format!("bind failed: {e}"))?;
    socket
        .set_read_timeout(Some(Duration::from_millis(cfg.socket_read_timeout_ms)))
        .map_err(|e| format!("timeout set failed: {e}"))?;

    // Simple fixed-size buffer for MVP.
    let mut buf = vec![0u8; 64 * 1024];
    loop {
        let (len, peer) = match socket.recv_from(&mut buf) {
            Ok(v) => v,
            Err(e) => {
                // Keep looping on timeout.
                if e.kind() == std::io::ErrorKind::WouldBlock
                    || e.kind() == std::io::ErrorKind::TimedOut
                {
                    continue;
                }
                return Err(format!("recv error: {e}"));
            }
        };
        let msg_bytes = &buf[..len];
        let decoded: ControlPlaneMessage = match bincode::deserialize(msg_bytes) {
            Ok(m) => m,
            Err(_) => continue,
        };

        if let Some(response) = on_message(decoded, peer) {
            let encoded = bincode::serialize(&response).map_err(|e| format!("encode: {e}"))?;
            let _ = socket.send_to(&encoded, peer);
        }
    }
}

pub fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

pub fn make_nonce16(seed: u64) -> [u8; 16] {
    let mut out = [0u8; 16];
    for i in 0..16 {
        out[i] = ((seed >> ((i % 8) * 8)) & 0xff) as u8;
    }
    out
}
