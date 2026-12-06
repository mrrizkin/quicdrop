//! Local view model: preferences, the device/route model, and transfer presentation helpers.
//!
//! Wire types come straight from `qd-daemon` so a change there fails to compile here. The
//! view model keeps the full shape of each record even where the window renders only part of it.

#![allow(dead_code)]

use qd_daemon::{ApprovalView, Direction, FileView, PeerView, TransferStatus, TransferView};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::net::IpAddr;
use std::path::PathBuf;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

pub use qd_core::trust::TrustedPeer;

pub fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

// ---------------------------------------------------------------- wire shapes

#[derive(Debug, Clone, Deserialize, Default)]
pub struct Status {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub device_id: String,
    #[serde(default)]
    pub short_id: String,
    #[serde(default)]
    pub platform: String,
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub api: String,
    #[serde(default)]
    pub quic_port: u16,
    #[serde(default)]
    pub discovery_port: u16,
    #[serde(default)]
    pub local_addrs: Vec<IpAddr>,
    #[serde(default)]
    pub config_dir: String,
    #[serde(default)]
    pub out_dir: String,
    #[serde(default)]
    pub policy: PolicyView,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum PolicyView {
    #[default]
    Ask,
    Auto,
    Deny,
}

impl PolicyView {
    pub const ALL: [Self; 3] = [Self::Ask, Self::Auto, Self::Deny];

    pub fn label(self) -> &'static str {
        match self {
            Self::Ask => "Ask",
            Self::Auto => "Accept",
            Self::Deny => "Reject",
        }
    }

    pub fn detail(self) -> &'static str {
        match self {
            Self::Ask => "Ask before every transfer from an unknown device",
            Self::Auto => "Accept files from any device on the network",
            Self::Deny => "Refuse files from any device that is not trusted",
        }
    }

    pub fn wire(self) -> &'static str {
        match self {
            Self::Ask => "ask",
            Self::Auto => "auto",
            Self::Deny => "deny",
        }
    }

    pub fn from_wire(value: &str) -> Self {
        match value {
            "auto" => Self::Auto,
            "deny" => Self::Deny,
            _ => Self::Ask,
        }
    }
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct ConfigView {
    #[serde(default)]
    pub out_dir: String,
    #[serde(default)]
    pub policy: String,
    #[serde(default = "default_concurrency")]
    pub concurrency: usize,
}

fn default_concurrency() -> usize {
    8
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct ConfigPatchReply {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub short_id: String,
}

// ---------------------------------------------------------------- preferences

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SavedAddress {
    pub addr: String,
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub device_id: String,
    #[serde(default)]
    pub platform: String,
    #[serde(default)]
    pub decline_link: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Prefs {
    pub theme: crate::theme::ThemePref,
    pub compact: bool,
    pub motion: bool,
    pub open_after: bool,
    pub probe_enabled: bool,
    pub probe_interval_secs: u64,
    pub probe_concurrency: usize,
    pub addresses: Vec<SavedAddress>,
}

impl Default for Prefs {
    fn default() -> Self {
        Self {
            theme: crate::theme::ThemePref::System,
            compact: false,
            motion: true,
            open_after: false,
            probe_enabled: false,
            probe_interval_secs: 60,
            probe_concurrency: 2,
            addresses: Vec::new(),
        }
    }
}

impl Prefs {
    pub fn path() -> PathBuf {
        qd_core::Identity::config_dir().join("desktop.json")
    }

    pub fn load() -> Self {
        let path = Self::path();
        let Ok(text) = std::fs::read_to_string(&path) else {
            return Self::default();
        };
        // A corrupt file must not keep the window from opening.
        serde_json::from_str(&text).unwrap_or_default()
    }

    pub fn save(&self) {
        let path = Self::path();
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let Ok(text) = serde_json::to_string_pretty(self) else {
            return;
        };
        let tmp = path.with_extension("json.tmp");
        if std::fs::write(&tmp, text).is_ok() {
            let _ = std::fs::rename(&tmp, &path);
        }
    }
}

// ---------------------------------------------------------------- device model

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Origin {
    Discovered,
    Saved,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RouteState {
    Live,
    Lost,
    Unknown,
}

impl RouteState {
    pub fn label(self) -> &'static str {
        match self {
            Self::Live => "live",
            Self::Lost => "unreachable",
            Self::Unknown => "not checked",
        }
    }
}

#[derive(Debug, Clone)]
pub struct Route {
    pub addr: String,
    pub origin: Origin,
    pub state: RouteState,
    pub last_seen: u64,
    pub label: String,
    pub device_id: String,
    pub platform: String,
    pub decline_link: bool,
}

#[derive(Debug, Clone)]
pub struct Device {
    pub id: String,
    pub device_id: String,
    pub name: String,
    pub platform: String,
    pub label: String,
    pub trusted: bool,
    pub routes: Vec<Route>,
    pub decline_link: bool,
}

/// One selectable row: a device reached over one route.
#[derive(Debug, Clone)]
pub struct Row {
    pub key: String,
    pub device_id: String,
    pub name: String,
    pub label: String,
    pub platform: String,
    pub trusted: bool,
    pub addr: String,
    pub origin: Origin,
    pub state: RouteState,
    pub manual: bool,
    pub decline_link: bool,
}

impl Row {
    pub fn manual_key(addr: &str) -> String {
        format!("saved:{addr}")
    }

    /// What `/api/send` should address: the pinned device id when known, else the saved address.
    pub fn send_target(&self) -> String {
        if self.origin == Origin::Saved {
            self.addr.clone()
        } else if !self.device_id.is_empty() {
            self.device_id.clone()
        } else {
            self.addr.clone()
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct Sections {
    pub lan: Vec<Row>,
    pub mesh: Vec<Row>,
    pub saved: Vec<Row>,
}

impl Sections {
    pub fn flatten(&self) -> Vec<Row> {
        self.lan
            .iter()
            .chain(self.mesh.iter())
            .chain(self.saved.iter())
            .cloned()
            .collect()
    }

    pub fn count(&self) -> usize {
        self.lan.len() + self.mesh.len() + self.saved.len()
    }

    pub fn find(&self, key: &str) -> Option<Row> {
        self.flatten().into_iter().find(|row| {
            row.key == key || (!row.device_id.is_empty() && row.device_id == key) || row.addr == key
        })
    }

    pub fn is_empty(&self) -> bool {
        self.count() == 0
    }
}

pub fn build_devices(
    peers: &[PeerView],
    saved: &[SavedAddress],
    states: &HashMap<String, RouteState>,
) -> Vec<Device> {
    let mut devices: Vec<Device> = Vec::new();

    for peer in peers {
        if peer.addr.is_empty() {
            continue;
        }
        let key = if peer.device_id.is_empty() {
            peer.addr.clone()
        } else {
            peer.device_id.clone()
        };
        let slot = match devices.iter_mut().position(|d| d.id == key) {
            Some(index) => &mut devices[index],
            None => {
                devices.push(Device {
                    id: key.clone(),
                    device_id: peer.device_id.clone(),
                    name: if peer.name.is_empty() {
                        peer.addr.clone()
                    } else {
                        peer.name.clone()
                    },
                    platform: peer.platform.clone(),
                    label: String::new(),
                    trusted: peer.trusted,
                    routes: Vec::new(),
                    decline_link: false,
                });
                devices.last_mut().expect("just pushed")
            }
        };
        if !peer.name.is_empty() {
            slot.name = peer.name.clone();
        }
        if !peer.platform.is_empty() {
            slot.platform = peer.platform.clone();
        }
        slot.trusted = slot.trusted || peer.trusted;
        slot.routes.push(Route {
            addr: peer.addr.clone(),
            origin: Origin::Discovered,
            state: RouteState::Live,
            last_seen: peer.last_seen,
            label: String::new(),
            device_id: peer.device_id.clone(),
            platform: peer.platform.clone(),
            decline_link: false,
        });
    }

    for entry in saved {
        if entry.addr.is_empty() {
            continue;
        }
        let key = if entry.device_id.is_empty() {
            format!("saved:{}", entry.addr)
        } else {
            entry.device_id.clone()
        };
        let state = states
            .get(&entry.addr)
            .copied()
            .unwrap_or(RouteState::Unknown);
        let slot = match devices.iter_mut().position(|d| d.id == key) {
            Some(index) => &mut devices[index],
            None => {
                devices.push(Device {
                    id: if entry.device_id.is_empty() {
                        entry.addr.clone()
                    } else {
                        entry.device_id.clone()
                    },
                    device_id: entry.device_id.clone(),
                    name: if entry.label.is_empty() {
                        entry.addr.clone()
                    } else {
                        entry.label.clone()
                    },
                    platform: entry.platform.clone(),
                    label: entry.label.clone(),
                    trusted: false,
                    routes: Vec::new(),
                    decline_link: entry.decline_link,
                });
                devices.last_mut().expect("just pushed")
            }
        };
        if slot.platform.is_empty() {
            slot.platform = entry.platform.clone();
        }
        if slot.label.is_empty() {
            slot.label = entry.label.clone();
        }
        slot.decline_link = slot.decline_link || entry.decline_link;
        slot.routes.push(Route {
            addr: entry.addr.clone(),
            origin: Origin::Saved,
            state,
            last_seen: 0,
            label: entry.label.clone(),
            device_id: entry.device_id.clone(),
            platform: entry.platform.clone(),
            decline_link: entry.decline_link,
        });
    }

    devices
}

pub fn assign_sections(devices: &[Device]) -> Sections {
    let mut sections = Sections::default();
    for device in devices {
        for route in &device.routes {
            let row = Row {
                key: match route.origin {
                    Origin::Discovered => {
                        if device.device_id.is_empty() {
                            format!("lan:{}", route.addr)
                        } else {
                            format!("lan:{}", device.device_id)
                        }
                    }
                    Origin::Saved => format!("saved:{}", route.addr),
                },
                device_id: if device.device_id.is_empty() {
                    route.device_id.clone()
                } else {
                    device.device_id.clone()
                },
                name: device.name.clone(),
                label: if route.label.is_empty() {
                    device.label.clone()
                } else {
                    route.label.clone()
                },
                platform: if device.platform.is_empty() {
                    route.platform.clone()
                } else {
                    device.platform.clone()
                },
                trusted: device.trusted,
                addr: route.addr.clone(),
                origin: route.origin,
                state: route.state,
                manual: route.origin == Origin::Saved,
                decline_link: route.decline_link || device.decline_link,
            };

            match (route.origin, route.state) {
                (Origin::Discovered, _) => sections.lan.push(row),
                (Origin::Saved, RouteState::Live) => sections.mesh.push(row),
                (Origin::Saved, _) => sections.saved.push(row),
            }
        }
    }
    for list in [&mut sections.lan, &mut sections.mesh, &mut sections.saved] {
        list.sort_by(|a, b| {
            a.name
                .to_lowercase()
                .cmp(&b.name.to_lowercase())
                .then_with(|| a.addr.cmp(&b.addr))
        });
    }
    sections
}

/// `host` -> `host:port`, leaving an explicit port and IPv6 literals alone.
pub fn with_default_port(target: &str, port: u16) -> String {
    if port == 0 {
        return target.to_string();
    }
    if target.starts_with('[') {
        return if target.contains("]:") {
            target.to_string()
        } else {
            format!("{}:{}", target.trim_end_matches(']'), port)
        };
    }
    match target.matches(':').count() {
        0 => format!("{target}:{port}"),
        1 => {
            let tail = target.rsplit(':').next().unwrap_or_default();
            if !tail.is_empty() && tail.chars().all(|c| c.is_ascii_digit()) {
                target.to_string()
            } else {
                format!("{target}:{port}")
            }
        }
        _ => format!("[{target}]:{port}"),
    }
}

// ---------------------------------------------------------------- transfers

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Active,
    Verifying,
    Waiting,
    Done,
    Failed,
    Declined,
    Cancelled,
}

impl Phase {
    pub fn label(self) -> &'static str {
        match self {
            Self::Active => "Transferring",
            Self::Verifying => "Verifying",
            Self::Waiting => "Finishing",
            Self::Done => "Done",
            Self::Failed => "Failed",
            Self::Declined => "Declined",
            Self::Cancelled => "Cancelled",
        }
    }

    pub fn is_terminal(self) -> bool {
        matches!(
            self,
            Self::Done | Self::Failed | Self::Declined | Self::Cancelled
        )
    }

    pub fn is_running(self) -> bool {
        matches!(self, Self::Active | Self::Verifying | Self::Waiting)
    }

    /// Lower sorts first: work in flight, then finished transfers.
    pub fn rank(self) -> u8 {
        match self {
            Self::Active => 0,
            Self::Verifying | Self::Waiting => 1,
            _ => 2,
        }
    }
}

pub fn transfer_phase(transfer: &TransferView) -> Phase {
    match transfer.status {
        TransferStatus::Active => {
            if transfer.total_bytes > 0 && transfer.transferred >= transfer.total_bytes {
                match transfer.direction {
                    Direction::In => Phase::Verifying,
                    Direction::Out => Phase::Waiting,
                }
            } else {
                Phase::Active
            }
        }
        TransferStatus::Done => Phase::Done,
        TransferStatus::Failed => Phase::Failed,
        TransferStatus::Declined => Phase::Declined,
        TransferStatus::Cancelled => Phase::Cancelled,
    }
}

pub fn compare_transfers(a: &TransferView, b: &TransferView) -> std::cmp::Ordering {
    transfer_phase(a)
        .rank()
        .cmp(&transfer_phase(b).rank())
        .then_with(|| b.started_at.cmp(&a.started_at))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FilePhase {
    Active,
    Queue,
    Done,
    Failed,
}

impl FilePhase {
    pub fn label(self) -> &'static str {
        match self {
            Self::Active => "In progress",
            Self::Queue => "Queued",
            Self::Done => "Done",
            Self::Failed => "Failed",
        }
    }
}

pub fn file_phase(file: &FileView) -> FilePhase {
    match file.ok {
        Some(true) => FilePhase::Done,
        Some(false) => FilePhase::Failed,
        None if file.done > 0 => FilePhase::Active,
        None => FilePhase::Queue,
    }
}

fn file_rank(file: &FileView) -> u8 {
    match file.ok {
        Some(_) => 2,
        None if file.size > 0 && file.done >= file.size => 1,
        None => 0,
    }
}

/// Files that are still moving come first; byte-complete files awaiting verdict come last.
pub fn sorted_file_indices(files: &[FileView]) -> Vec<usize> {
    let mut indices: Vec<usize> = (0..files.len()).collect();
    indices.sort_by_key(|&index| (file_rank(&files[index]), index));
    indices
}

/// A shared folder keeps its top-level directory as the first path segment of every file.
pub fn folder_root(transfer: &TransferView) -> Option<String> {
    if transfer.files.is_empty() {
        return None;
    }
    let mut roots: Vec<&str> = Vec::new();
    for file in &transfer.files {
        let (root, _) = file.name.split_once('/')?;
        if root.is_empty() {
            return None;
        }
        if !roots.contains(&root) {
            roots.push(root);
        }
    }
    Some(if roots.len() == 1 {
        roots[0].to_string()
    } else {
        format!("{} folders", roots.len())
    })
}

/// Keep the furthest progress and the terminal status from a late snapshot.
pub fn merge_transfer_view(
    current: Option<&TransferView>,
    incoming: &TransferView,
) -> TransferView {
    let Some(current) = current else {
        return incoming.clone();
    };
    let files = incoming
        .files
        .iter()
        .enumerate()
        .map(|(index, file)| {
            let Some(old) = current.files.get(index) else {
                return file.clone();
            };
            FileView {
                name: file.name.clone(),
                size: file.size,
                done: old.done.max(file.done),
                ok: file.ok.or(old.ok),
            }
        })
        .collect();
    let settled = transfer_phase(current).is_terminal();
    let total_bytes = if current.transferred > 0 && current.total_bytes > 0 {
        current.total_bytes
    } else if incoming.total_bytes > 0 {
        incoming.total_bytes
    } else {
        current.total_bytes
    };
    TransferView {
        status: if settled {
            current.status
        } else {
            incoming.status
        },
        transferred: current.transferred.max(incoming.transferred),
        total_bytes,
        files,
        error: incoming.error.clone().or_else(|| current.error.clone()),
        finished_at: incoming.finished_at.or(current.finished_at),
        duration_ms: if settled {
            current.duration_ms
        } else {
            incoming.duration_ms.or(current.duration_ms)
        },
        avg_bps: if settled {
            current.avg_bps
        } else {
            incoming.avg_bps.or(current.avg_bps)
        },
        ..incoming.clone()
    }
}

pub fn merge_transfers(current: &[TransferView], incoming: Vec<TransferView>) -> Vec<TransferView> {
    let mut merged: Vec<TransferView> = incoming
        .iter()
        .map(|transfer| {
            let old = current.iter().find(|t| t.id == transfer.id);
            merge_transfer_view(old, transfer)
        })
        .collect();
    merged.sort_by(compare_transfers);
    merged.truncate(50);
    merged
}

// ---------------------------------------------------------------- throughput

#[derive(Debug, Clone, Copy)]
struct Sample {
    bytes: u64,
    at: Instant,
    rate: f64,
}

const RATE_WINDOW: Duration = Duration::from_millis(250);
const RATE_IDLE: Duration = Duration::from_secs(3);

/// Throughput is sampled only when bytes move, so a redraw never decays the rate.
#[derive(Debug, Default)]
pub struct SpeedTracker {
    samples: HashMap<String, Sample>,
}

impl SpeedTracker {
    pub fn rate(&mut self, transfer: &TransferView) -> f64 {
        if transfer.status != TransferStatus::Active {
            self.samples.remove(&transfer.id);
            return 0.0;
        }
        let now = Instant::now();
        let Some(prev) = self.samples.get(&transfer.id).copied() else {
            self.samples.insert(
                transfer.id.clone(),
                Sample {
                    bytes: transfer.transferred,
                    at: now,
                    rate: 0.0,
                },
            );
            return 0.0;
        };
        if transfer.transferred < prev.bytes {
            self.samples.insert(
                transfer.id.clone(),
                Sample {
                    bytes: transfer.transferred,
                    at: now,
                    rate: 0.0,
                },
            );
            return 0.0;
        }
        if transfer.transferred == prev.bytes {
            if now.duration_since(prev.at) >= RATE_IDLE && prev.rate > 0.0 {
                let rate = prev.rate * 0.9;
                self.samples.insert(
                    transfer.id.clone(),
                    Sample {
                        bytes: prev.bytes,
                        at: now,
                        rate,
                    },
                );
                return rate;
            }
            return prev.rate;
        }
        let elapsed = now.duration_since(prev.at).as_secs_f64();
        if elapsed < RATE_WINDOW.as_secs_f64() {
            return prev.rate;
        }
        let instant = (transfer.transferred - prev.bytes) as f64 / elapsed;
        let rate = if prev.rate > 0.0 {
            prev.rate * 0.7 + instant * 0.3
        } else {
            instant
        };
        self.samples.insert(
            transfer.id.clone(),
            Sample {
                bytes: transfer.transferred,
                at: now,
                rate,
            },
        );
        rate
    }

    pub fn forget(&mut self, id: &str) {
        self.samples.remove(id);
    }

    pub fn clear(&mut self) {
        self.samples.clear();
    }
}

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
