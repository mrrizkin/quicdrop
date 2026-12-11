use super::*;

use qd_daemon::PeerView;
use std::collections::HashMap;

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
