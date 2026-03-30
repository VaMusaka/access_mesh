mod client;

mod commands;

mod state;

mod net_detect;

use host_agent::HostAgent;
use mesh_core::udp_message_loop::{run_udp_control_plane, UdpLoopConfig};
use state::HostAppState;
use net_detect::detect_tailscale_ipv4;
use std::sync::{Arc, Mutex};

fn main() {
    // Merged MVP: embed host-agent inside the desktop app.
    // This allows a single build to both export services (host) and
    // connect/start forwarding sessions (client).
    let host_device_id = std::env::var("ACCESSMESH_HOST_DEVICE_ID")
        .unwrap_or_else(|_| "host-dev".to_string());
    let bind_addr = std::env::var("ACCESSMESH_HOST_BIND_ADDR")
        .unwrap_or_else(|_| "0.0.0.0:34567".to_string());

    let port = bind_addr
        .rsplit(':')
        .next()
        .and_then(|p| p.parse::<u16>().ok())
        .unwrap_or(34567);

    // If the user didn't explicitly set endpoint, try to auto-detect via Tailscale.
    let host_endpoint = match std::env::var("ACCESSMESH_HOST_ENDPOINT") {
        Ok(v) => v,
        Err(_) => detect_tailscale_ipv4()
            .map(|ip| format!("{ip}:{port}"))
            .unwrap_or_else(|| format!("127.0.0.1:{port}")),
    };

    let mut host_agent = HostAgent::new(host_device_id.clone(), host_endpoint.clone());

    // Enable the example service so the UI has something to start.
    let example = shared::ServiceDefinition {
        id: "example".to_string(),
        name: "Example".to_string(),
        target_host: "127.0.0.1".to_string(),
        target_port: 3000,
        protocol: shared::Protocol::Http,
        enabled: true,
        service_class: shared::ServiceClass::Dev,
        allowed_devices: Vec::new(),
        allowed_domains: Vec::new(),
        preserve_host_header: true,
        max_concurrent_streams: 20,
        bandwidth_limit: 0,
        audit_level: shared::AuditLevel::Normal,
    };
    host_agent.enable_service(example);

    let host_agent = Arc::new(Mutex::new(host_agent));
    let cfg = UdpLoopConfig {
        bind_addr,
        socket_read_timeout_ms: 500,
    };

    let host_agent_for_loop = host_agent.clone();
    std::thread::spawn(move || {
        let res = run_udp_control_plane(cfg, move |msg, _peer| {
            let mut ha = host_agent_for_loop.lock().expect("host-agent lock");
            ha.handle_message(msg).ok().flatten()
        });
        eprintln!("embedded host-agent stopped: {res:?}");
    });

    let host_state = HostAppState { host_agent };

    tauri::Builder::default()
        .manage(host_state)
        .invoke_handler(tauri::generate_handler![
            commands::accessmesh_hosts,
            commands::accessmesh_services,
            commands::accessmesh_start,
            commands::accessmesh_stop,
            commands::accessmesh_state_snapshot,
            commands::accessmesh_get_host_endpoint,
            commands::accessmesh_set_host_endpoint,
            commands::accessmesh_auto_detect_endpoint,
            commands::accessmesh_pair,
            commands::accessmesh_routes
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
