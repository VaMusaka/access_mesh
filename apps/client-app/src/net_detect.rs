use std::process::Command;

fn first_nonempty_line(s: &str) -> Option<&str> {
    s.lines()
        .map(|l| l.trim())
        .find(|l| !l.is_empty())
}

pub fn detect_tailscale_ipv4() -> Option<String> {
    // Best-effort: requires `tailscale` binary.
    let output = Command::new("tailscale")
        .args(["ip", "-4"])
        .output()
        .ok()?;

    if !output.status.success() {
        return None;
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let ip = first_nonempty_line(&stdout)?;
    Some(ip.to_string())
}
