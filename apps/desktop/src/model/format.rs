use super::*;

use qd_daemon::ApprovalView;
use std::net::IpAddr;

// ---------------------------------------------------------------- formatting

pub fn fmt_bytes(n: u64) -> String {
    if n < 1024 {
        return format!("{n} B");
    }
    let units = ["KiB", "MiB", "GiB", "TiB"];
    let mut value = n as f64;
    let mut index = 0usize;
    loop {
        value /= 1024.0;
        if value < 1024.0 || index + 1 >= units.len() {
            break;
        }
        index += 1;
    }
    if value >= 100.0 {
        format!("{value:.0} {}", units[index])
    } else {
        format!("{value:.1} {}", units[index])
    }
}

pub fn fmt_rate(bytes_per_sec: f64) -> Option<String> {
    if !bytes_per_sec.is_finite() || bytes_per_sec <= 0.0 {
        return None;
    }
    Some(format!("{}/s", fmt_bytes(bytes_per_sec as u64)))
}

pub fn fmt_eta(seconds: f64) -> Option<String> {
    if !seconds.is_finite() || seconds <= 0.0 {
        return None;
    }
    if seconds < 60.0 {
        Some(format!("{}s left", seconds.ceil() as u64))
    } else if seconds < 3600.0 {
        Some(format!("{}m left", (seconds / 60.0).ceil() as u64))
    } else {
        Some(format!("{}h left", (seconds / 3600.0).ceil() as u64))
    }
}

pub fn fmt_duration(ms: u64) -> String {
    let sec = ms as f64 / 1000.0;
    if sec < 59.95 {
        return format!("{sec:.1} s");
    }
    let total = sec.round() as u64;
    let (minutes, seconds) = (total / 60, total % 60);
    if minutes < 60 {
        return if seconds > 0 {
            format!("{minutes}m {seconds}s")
        } else {
            format!("{minutes}m")
        };
    }
    let (hours, rem) = (minutes / 60, minutes % 60);
    if rem > 0 {
        format!("{hours}h {rem}m")
    } else {
        format!("{hours}h")
    }
}

pub fn time_ago(unix_secs: u64) -> String {
    if unix_secs == 0 {
        return "just now".into();
    }
    let secs = now_secs().saturating_sub(unix_secs);
    if secs < 60 {
        "just now".into()
    } else if secs < 3600 {
        format!("{}m ago", secs / 60)
    } else if secs < 86_400 {
        format!("{}h ago", secs / 3600)
    } else {
        format!("{}d ago", secs / 86_400)
    }
}

pub fn short_id(id: &str) -> String {
    id.chars().take(8).collect()
}

pub fn initial(name: &str) -> String {
    name.trim()
        .chars()
        .next()
        .map(|c| c.to_uppercase().to_string())
        .unwrap_or_else(|| "?".into())
}

pub fn is_tailscale(ip: &IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => {
            let octets = v4.octets();
            octets[0] == 100 && (64..=127).contains(&octets[1])
        }
        IpAddr::V6(_) => false,
    }
}

pub fn device_label(row: &Row) -> String {
    if row.label.is_empty() {
        row.name.clone()
    } else {
        row.label.clone()
    }
}

pub fn identity_mismatch(error: &str) -> Option<(String, String)> {
    let tail = error.split("device id mismatch:").nth(1)?;
    let ids: Vec<&str> = tail
        .split_whitespace()
        .filter(|word| word.len() >= 8 && word.chars().all(|c| c.is_ascii_hexdigit()))
        .collect();
    match ids.as_slice() {
        [actual, expected, ..] => Some((actual.to_string(), expected.to_string())),
        _ => Some(("unknown".into(), "pinned".into())),
    }
}

pub fn approval_peer(approval: &ApprovalView) -> String {
    if approval.peer_name.is_empty() {
        short_id(&approval.peer_id)
    } else {
        approval.peer_name.clone()
    }
}
