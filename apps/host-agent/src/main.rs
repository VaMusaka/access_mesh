mod host;

use mesh_core::udp_message_loop::{run_udp_control_plane, UdpLoopConfig};

fn main() {
    // Step 4+5 MVP: direct Tailscale-lite UDP control-plane loop.
    //
    // Configure via environment variables:
    // - PORTBRIDGE_HOST_DEVICE_ID (default: host-dev)
    // - PORTBRIDGE_HOST_BIND_ADDR (default: 0.0.0.0:34567)
    // - PORTBRIDGE_HOST_ENDPOINT (default: 127.0.0.1:34567)
    let host_device_id = std::env::var("PORTBRIDGE_HOST_DEVICE_ID").unwrap_or_else(|_| "host-dev".to_string());
    let bind_addr = std::env::var("PORTBRIDGE_HOST_BIND_ADDR").unwrap_or_else(|_| "0.0.0.0:34567".to_string());
    let host_endpoint = std::env::var("PORTBRIDGE_HOST_ENDPOINT").unwrap_or_else(|_| "127.0.0.1:34567".to_string());

    let mut host_agent = host::HostAgent::new(host_device_id, host_endpoint);

    // Enable the example service so a client can start a session (MVP).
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

    eprintln!("host-agent listening on {bind_addr}");
    let cfg = UdpLoopConfig { bind_addr, socket_read_timeout_ms: 500 };
    let res = run_udp_control_plane(cfg, move |msg, _peer| {
        host_agent.handle_message(msg).ok().flatten()
    });

    eprintln!("host-agent stopped: {res:?}");
}
