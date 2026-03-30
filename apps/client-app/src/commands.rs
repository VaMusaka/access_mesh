use crate::client::ClientCore;
use crate::net_detect::detect_tailscale_ipv4;
use crate::state::HostAppState;

use bincode;
use tauri::State;
use mesh_core::control_plane::{
    ControlPlaneMessage, PairingApproval, PairingRequest, ServiceSessionStart,
    ServiceSessionStartResponse, ServiceSessionStop,
    ServiceSessionStopResponse,
};
use mesh_core::udp_message_loop::{make_nonce16, now_ms};

use std::net::UdpSocket;

fn hex_encode(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{:02x}", b)).collect::<Vec<_>>().join("")
}

fn hex_decode(s: &str) -> Result<Vec<u8>, String> {
    if s.len() % 2 != 0 {
        return Err("hex length must be even".into());
    }
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).map_err(|e| format!("{e}")))
        .collect()
}

#[tauri::command]
pub fn accessmesh_hosts(state: State<'_, HostAppState>) -> Result<Vec<String>, String> {
    let ha = state.host_agent.lock().map_err(|e| e.to_string())?;
    Ok(vec![ha.host_device_id()])
}

#[tauri::command]
pub fn accessmesh_services(state: State<'_, HostAppState>) -> Result<Vec<String>, String> {
    let ha = state.host_agent.lock().map_err(|e| e.to_string())?;
    Ok(ha.enabled_service_ids())
}

#[tauri::command]
pub fn accessmesh_start(
    state: State<'_, HostAppState>,
    service_id: String,
) -> Result<String, String> {
    // MVP: direct UDP control-plane message loop to a host-agent.
    let ha = state.host_agent.lock().map_err(|e| e.to_string())?;

    let client_device_id = std::env::var("ACCESSMESH_CLIENT_DEVICE_ID")
        .unwrap_or_else(|_| "client-dev".to_string());
    let host_device_id = ha.host_device_id();
    let host_endpoint = ha.host_endpoint();

    let service_id = service_id;

    // Create UDP socket for request/response.
    let socket = UdpSocket::bind("0.0.0.0:0").map_err(|e| format!("bind: {e}"))?;
    socket
        .set_read_timeout(Some(std::time::Duration::from_secs(2)))
        .map_err(|e| format!("timeout: {e}"))?;

    let local_endpoint = socket
        .local_addr()
        .map_err(|e| format!("local addr: {e}"))?
        .to_string();

    // 1) Pair (MVP: always send pairing request).
    let pairing_code = std::env::var("ACCESSMESH_PAIRING_CODE")
        .unwrap_or_else(|_| "000000".to_string());
    let seed = now_ms();
    let pairing_nonce = make_nonce16(seed);

    let pairing_req = PairingRequest {
        from: client_device_id.clone(),
        host_device_id: host_device_id.clone(),
        pairing_code: pairing_code.into_bytes(),
        nonce: pairing_nonce,
        timestamp_ms: now_ms(),
        sender_endpoint: local_endpoint.clone(),
    };

    let msg = ControlPlaneMessage::PairingRequest(pairing_req);
    let encoded = bincode::serialize(&msg).map_err(|e| format!("encode pairing: {e}"))?;
    socket
        .send_to(&encoded, &host_endpoint)
        .map_err(|e| format!("send pairing: {e}"))?;

    // Wait for pairing approval.
    let mut buf = vec![0u8; 64 * 1024];
    let got_pairing = loop {
        let (len, _) = match socket.recv_from(&mut buf) {
            Ok(v) => v,
            Err(e) => return Err(format!("pairing recv: {e}")),
        };
        let decoded: ControlPlaneMessage = match bincode::deserialize(&buf[..len]) {
            Ok(m) => m,
            Err(_) => continue,
        };
        if let ControlPlaneMessage::PairingApproval(PairingApproval { outcome, .. }) = decoded {
            break outcome;
        }
    };
    if !got_pairing {
        return Err("pairing denied".to_string());
    }

    // 2) Start forwarding session.
    let client_session_id = make_nonce16(now_ms()).to_vec();
    let session_nonce = make_nonce16(now_ms() ^ 0xabc);

    let start_req = ServiceSessionStart {
        from: client_device_id.clone(),
        host_device_id: host_device_id.clone(),
        service_id: service_id.clone(),
        requested_route: None,
        nonce: session_nonce,
        timestamp_ms: now_ms(),
        client_session_id: client_session_id.clone(),
    };

    let start_msg = ControlPlaneMessage::ServiceSessionStart(start_req);
    let encoded = bincode::serialize(&start_msg).map_err(|e| format!("encode start: {e}"))?;
    socket
        .send_to(&encoded, &host_endpoint)
        .map_err(|e| format!("send start: {e}"))?;

    // Wait for response.
    loop {
        let (len, _) = socket.recv_from(&mut buf).map_err(|e| format!("start recv: {e}"))?;
        let decoded: ControlPlaneMessage = bincode::deserialize(&buf[..len])
            .map_err(|e| format!("decode: {e}"))?;
        if let ControlPlaneMessage::ServiceSessionStartResponse(ServiceSessionStartResponse { outcome, client_session_id: resp_id, error, .. }) = decoded {
            if resp_id != client_session_id {
                continue;
            }
            if !outcome {
                return Err(error.unwrap_or_else(|| "session denied".to_string()));
            }
            return Ok(hex_encode(&client_session_id));
        }
    }
}

#[tauri::command]
pub fn accessmesh_stop(state: State<'_, HostAppState>, _session_id: String) -> Result<(), String> {
    // MVP: stop acknowledgements via direct UDP control-plane.
    let session_id_hex = _session_id;
    let session_id = hex_decode(&session_id_hex)?;

    let ha = state.host_agent.lock().map_err(|e| e.to_string())?;

    let client_device_id = std::env::var("ACCESSMESH_CLIENT_DEVICE_ID")
        .unwrap_or_else(|_| "client-dev".to_string());
    let host_device_id = ha.host_device_id();
    let host_endpoint = ha.host_endpoint();

    let socket = UdpSocket::bind("0.0.0.0:0").map_err(|e| format!("bind: {e}"))?;
    socket
        .set_read_timeout(Some(std::time::Duration::from_secs(2)))
        .map_err(|e| format!("timeout: {e}"))?;

    let stop_req = ServiceSessionStop {
        from: client_device_id.clone(),
        host_device_id: host_device_id.clone(),
        session_id: session_id.clone(),
        nonce: make_nonce16(now_ms()),
        timestamp_ms: now_ms(),
    };

    let stop_msg = ControlPlaneMessage::ServiceSessionStop(stop_req);
    let encoded = bincode::serialize(&stop_msg).map_err(|e| format!("encode stop: {e}"))?;
    socket
        .send_to(&encoded, &host_endpoint)
        .map_err(|e| format!("send stop: {e}"))?;

    let mut buf = vec![0u8; 64 * 1024];
    loop {
        let (len, _) = socket.recv_from(&mut buf).map_err(|e| format!("stop recv: {e}"))?;
        let decoded: ControlPlaneMessage = match bincode::deserialize(&buf[..len]) {
            Ok(m) => m,
            Err(_) => continue,
        };

        if let ControlPlaneMessage::ServiceSessionStopResponse(ServiceSessionStopResponse { outcome, session_id: resp_id, error, .. }) = decoded {
            if resp_id != session_id {
                continue;
            }
            if outcome {
                return Ok(());
            }
            return Err(error.unwrap_or_else(|| "stop denied".to_string()));
        }
    }
}

#[tauri::command]
pub fn accessmesh_state_snapshot() -> Result<String, String> {
    // Placeholder until Step 7 state model is connected to real core.
    let _core = ClientCore::new(10000, 11000);
    Ok("offline".to_string())
}

#[tauri::command]
pub fn accessmesh_get_host_endpoint(state: State<'_, HostAppState>) -> Result<String, String> {
    let ha = state.host_agent.lock().map_err(|e| e.to_string())?;
    Ok(ha.host_endpoint())
}

#[tauri::command]
pub fn accessmesh_set_host_endpoint(state: State<'_, HostAppState>, endpoint: String) -> Result<(), String> {
    let mut ha = state.host_agent.lock().map_err(|e| e.to_string())?;
    ha.set_host_endpoint(endpoint);
    Ok(())
}

#[tauri::command]
pub fn accessmesh_pair(state: State<'_, HostAppState>) -> Result<String, String> {
    let ha = state.host_agent.lock().map_err(|e| e.to_string())?;

    // Best-effort pairing handshake over the same UDP control-plane.
    // MVP host-agent auto-approves pairings.
    let client_device_id = std::env::var("ACCESSMESH_CLIENT_DEVICE_ID")
        .unwrap_or_else(|_| "client-dev".to_string());
    let host_device_id = ha.host_device_id();
    let host_endpoint = ha.host_endpoint();

    let socket = UdpSocket::bind("0.0.0.0:0").map_err(|e| format!("bind: {e}"))?;
    socket
        .set_read_timeout(Some(std::time::Duration::from_secs(2)))
        .map_err(|e| format!("timeout: {e}"))?;

    let local_endpoint = socket
        .local_addr()
        .map_err(|e| format!("local addr: {e}"))?
        .to_string();

    let pairing_code = std::env::var("ACCESSMESH_PAIRING_CODE")
        .unwrap_or_else(|_| "000000".to_string());
    let seed = now_ms();
    let pairing_nonce = make_nonce16(seed);

    let pairing_req = PairingRequest {
        from: client_device_id.clone(),
        host_device_id: host_device_id.clone(),
        pairing_code: pairing_code.into_bytes(),
        nonce: pairing_nonce,
        timestamp_ms: now_ms(),
        sender_endpoint: local_endpoint,
    };

    let msg = ControlPlaneMessage::PairingRequest(pairing_req);
    let encoded = bincode::serialize(&msg).map_err(|e| format!("encode pairing: {e}"))?;
    socket
        .send_to(&encoded, &host_endpoint)
        .map_err(|e| format!("send pairing: {e}"))?;

    let mut buf = vec![0u8; 64 * 1024];
    loop {
        let (len, _) = socket.recv_from(&mut buf).map_err(|e| format!("pairing recv: {e}"))?;
        let decoded: ControlPlaneMessage = match bincode::deserialize(&buf[..len]) {
            Ok(m) => m,
            Err(_) => continue,
        };

        if let ControlPlaneMessage::PairingApproval(PairingApproval { outcome, .. }) = decoded {
            if outcome {
                return Ok("paired".to_string());
            }
            return Err("pairing denied".to_string());
        }
    }
}

#[tauri::command]
pub fn accessmesh_auto_detect_endpoint(state: State<'_, HostAppState>) -> Result<String, String> {
    let mut ha = state.host_agent.lock().map_err(|e| e.to_string())?;

    let tailscale_ip = detect_tailscale_ipv4().ok_or_else(|| {
        "Could not detect Tailscale IP. Is `tailscale` installed and connected?".to_string()
    })?;

    let port = ha
        .host_endpoint()
        .rsplit(':')
        .next()
        .and_then(|p| p.parse::<u16>().ok())
        .unwrap_or(34567);

    let endpoint = format!("{tailscale_ip}:{port}");
    ha.set_host_endpoint(endpoint.clone());
    Ok(endpoint)
}

#[tauri::command]
pub fn accessmesh_routes() -> Result<Vec<String>, String> {
    // Placeholder until Step 6+ wildcard routing is wired.
    Ok(vec![])
}
