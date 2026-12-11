//! Starts the daemon on a dedicated runtime and forwards its events to the window.
//!
//! The window talks to the daemon's loopback API for commands (the same contract the daemon
//! publishes) and consumes the broadcast event stream directly, so progress never crosses a
//! serialization boundary.

use anyhow::Result;
use futures::channel::mpsc;
use qd_core::server::Policy;
use qd_daemon::{Daemon, DaemonConfig, DaemonEvent};
use std::sync::Arc;
use std::time::Duration;

pub struct Backend {
    pub daemon: Arc<Daemon>,
    pub rpc: crate::api::Rpc,
    pub events: mpsc::UnboundedReceiver<DaemonEvent>,
}

pub fn start() -> Result<Backend> {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?;
    // The runtime must outlive the window; the process ends the daemon anyway.
    let runtime = Box::leak(Box::new(runtime));

    let daemon = Arc::new(runtime.block_on(Daemon::start(DaemonConfig {
        policy: Policy::Ask,
        ..Default::default()
    }))?);

    let rpc = crate::api::Rpc::new(daemon.addr, &daemon.token, runtime.handle().clone());
    let (tx, rx) = mpsc::unbounded();
    let mut events = daemon.state().subscribe();

    runtime.spawn(async move {
        let mut tick = tokio::time::interval(Duration::from_millis(80));
        tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        let mut pending: Vec<DaemonEvent> = Vec::new();
        loop {
            tokio::select! {
                received = events.recv() => match received {
                    Ok(event) => {
                        pending.push(event);
                        // Progress and per-file events arrive in bursts; one flush per tick
                        // keeps the window from redrawing per chunk.
                        if !matches!(
                            pending.last(),
                            Some(DaemonEvent::Progress { .. }) | Some(DaemonEvent::File { .. })
                        ) {
                            for event in pending.drain(..) {
                                if tx.unbounded_send(event).is_err() {
                                    return;
                                }
                            }
                        }
                    }
                    Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => {
                        pending.clear();
                    }
                    Err(_) => return,
                },
                _ = tick.tick() => {
                    for event in pending.drain(..) {
                        if tx.unbounded_send(event).is_err() {
                            return;
                        }
                    }
                }
            }
        }
    });

    Ok(Backend {
        daemon,
        rpc,
        events: rx,
    })
}
