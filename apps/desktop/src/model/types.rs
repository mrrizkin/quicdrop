use serde::{Deserialize, Serialize};
use std::net::IpAddr;
use std::time::{SystemTime, UNIX_EPOCH};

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
