//! Native entry point for the mobile apps.
//!
//! The mobile apps run the same daemon the desktop window embeds and talk its loopback HTTP
//! API, so there is one engine and one contract across every host. This crate only owns the
//! process-level bits a mobile app cannot do in JavaScript: a Tokio runtime, the daemon's
//! lifetime, and where its state lives inside the app sandbox.

use qd_core::server::Policy;
use qd_daemon::{Daemon, DaemonConfig};
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};
use tokio::runtime::Runtime;
use thiserror::Error;
use uniffi::Record;

uniffi::setup_scaffolding!();

#[derive(Debug, Error, uniffi::Error)]
pub enum MobileError {
    #[error("{message}")]
    Startup { message: String },
}

#[derive(Debug, Clone, Record)]
pub struct MobileConfig {
    /// Directory received files are written to, inside the app sandbox.
    pub out_dir: String,
    /// Human name announced on the network. Defaults to the platform name when empty.
    pub name: String,
    /// `ask`, `auto`, or `deny`.
    pub policy: String,
    /// Directory for the identity and trust store. Defaults to the process config dir.
    pub config_dir: Option<String>,
}

#[derive(Debug, Clone, Record)]
pub struct MobileDaemon {
    /// Loopback address the local API listens on, e.g. `127.0.0.1:53319`.
    pub addr: String,
    /// Bearer token the app must send with every request.
    pub token: String,
}

struct Running {
    daemon: Daemon,
    runtime: Runtime,
}

static RUNNING: OnceLock<Mutex<Option<Running>>> = OnceLock::new();

fn slot() -> &'static Mutex<Option<Running>> {
    RUNNING.get_or_init(|| Mutex::new(None))
}

fn parse_policy(value: &str) -> Policy {
    match value.trim().to_ascii_lowercase().as_str() {
        "auto" | "accept" => Policy::Auto,
        "deny" | "reject" => Policy::Deny,
        _ => Policy::Ask,
    }
}

/// Start the daemon and return the loopback address and token the app should use.
#[uniffi::export]
pub fn start(config: MobileConfig) -> Result<MobileDaemon, MobileError> {
    let mut guard = slot().lock().map_err(|_| MobileError::Startup {
        message: "daemon state is poisoned".into(),
    })?;
    if let Some(running) = guard.as_ref() {
        return Ok(MobileDaemon {
            addr: running.daemon.addr.to_string(),
            token: running.daemon.token.clone(),
        });
    }

    if let Some(dir) = config.config_dir.as_deref() {
        // Must be set before the identity is loaded so the app sandbox holds it.
        std::env::set_var("QD_CONFIG_DIR", dir);
    }

    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .worker_threads(2)
        .build()
        .map_err(|error| MobileError::Startup {
            message: format!("cannot create runtime: {error}"),
        })?;

    let daemon_config = DaemonConfig {
        out_dir: PathBuf::from(&config.out_dir),
        name: if config.name.trim().is_empty() {
            None
        } else {
            Some(config.name.clone())
        },
        policy: parse_policy(&config.policy),
        quiet: true,
        ..Default::default()
    };

    let daemon = runtime
        .block_on(Daemon::start(daemon_config))
        .map_err(|error| MobileError::Startup {
            message: format!("{error:#}"),
        })?;

    let result = MobileDaemon {
        addr: daemon.addr.to_string(),
        token: daemon.token.clone(),
    };
    *guard = Some(Running { daemon, runtime });
    Ok(result)
}

/// Stop the daemon and release its ports. Safe to call when nothing is running.
#[uniffi::export]
pub fn stop() {
    let running = slot().lock().ok().and_then(|mut guard| guard.take());
    if let Some(running) = running {
        running.daemon.shutdown();
        // Give the endpoint a moment to close before the runtime is dropped.
        running.runtime.block_on(async {
            tokio::time::sleep(std::time::Duration::from_millis(120)).await;
        });
    }
}

/// Version reported by the daemon.
#[uniffi::export]
pub fn version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}
