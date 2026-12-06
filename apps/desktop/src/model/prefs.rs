use serde::{Deserialize, Serialize};
use std::path::PathBuf;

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
