use super::*;

use super::actions::policy_wire;
use anyhow::Result;
use gpui::Timer;
use qd_daemon::{DaemonEvent, Direction, TransferStatus};
use std::time::Duration;

pub struct Snapshot {
    pub status: Status,
    pub peers: Vec<PeerView>,
    pub transfers: Vec<TransferView>,
    pub trust: Vec<TrustedPeer>,
    pub config: ConfigView,
    pub approvals: Vec<ApprovalView>,
}

async fn fetch_all(rpc: &Rpc) -> Result<Snapshot> {
    let (status, peers, transfers, trust, config, approvals) = futures::try_join!(
        rpc.status(),
        rpc.peers(),
        rpc.transfers(),
        rpc.trust(),
        rpc.config(),
        rpc.approvals()
    )?;
    Ok(Snapshot {
        status,
        peers,
        transfers,
        trust,
        config,
        approvals,
    })
}

impl AppView {
    // ------------------------------------------------------------ data flow

    pub fn refresh(&mut self, cx: &mut Context<Self>) {
        let rpc = self.rpc.clone();
        cx.spawn(async move |this, cx| {
            let result = fetch_all(&rpc).await;
            let _ = this.update(cx, |view, cx| match result {
                Ok(snapshot) => view.apply_snapshot(snapshot, cx),
                Err(error) => {
                    view.daemon_error = Some(format!("{error}"));
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub(super) fn start_refresh_loop(&mut self, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| loop {
            Timer::after(Duration::from_secs(15)).await;
            let stale = this
                .read_with(cx, |view, _| {
                    view.last_refresh.elapsed() >= Duration::from_secs(15)
                })
                .unwrap_or(false);
            if !stale {
                continue;
            }
            let Ok(rpc) = this.read_with(cx, |view, _| view.rpc.clone()) else {
                break;
            };
            let result = fetch_all(&rpc).await;
            if this
                .update(cx, |view, cx| {
                    if let Ok(snapshot) = result {
                        view.apply_snapshot(snapshot, cx);
                    }
                    cx.notify();
                })
                .is_err()
            {
                break;
            }
        })
        .detach();
    }

    fn apply_snapshot(&mut self, snapshot: Snapshot, cx: &mut Context<Self>) {
        self.daemon_error = None;
        self.last_refresh = Instant::now();
        self.status = snapshot.status;
        self.peers = snapshot.peers;
        self.trust = snapshot.trust;
        self.config = snapshot.config;
        self.transfers = merge_transfers(&self.transfers, snapshot.transfers.clone());
        self.seed_route_states(&snapshot.transfers);
        self.approvals = snapshot.approvals;
        if !self.approvals.is_empty() && self.modal.is_none() {
            self.modal = Some(Modal::Approval);
        }
        self.recompute();
        if let Some(selected) = self.selected.clone() {
            if self.sections.find(&selected).is_none() {
                self.selected = None;
            }
        }
        cx.notify();
    }

    pub fn apply_event(&mut self, event: DaemonEvent, cx: &mut Context<Self>) {
        match event {
            DaemonEvent::Hello {
                name,
                device_id,
                peers,
                approvals,
                active,
            } => {
                self.status.name = name;
                self.status.short_id = short_id(&device_id);
                self.status.device_id = device_id;
                self.peers = peers;
                self.approvals = approvals;
                for transfer in active {
                    self.upsert_transfer(transfer);
                }
                self.recompute();
            }
            DaemonEvent::Peer { peer } => {
                if let Some(slot) = self.peers.iter_mut().position(|p| {
                    (!p.device_id.is_empty() && p.device_id == peer.device_id)
                        || p.addr == peer.addr
                }) {
                    self.peers[slot] = peer;
                } else {
                    self.peers.push(peer);
                }
                self.recompute();
            }
            DaemonEvent::PeerLost { device_id } => {
                let lost_addr = self
                    .peers
                    .iter()
                    .find(|p| p.device_id == device_id)
                    .map(|p| p.addr.clone());
                self.peers.retain(|p| p.device_id != device_id);
                if let Some(selected) = self.selected.clone() {
                    let lan = format!("lan:{device_id}");
                    if selected == lan
                        || selected == device_id
                        || lost_addr.as_deref() == Some(selected.as_str())
                    {
                        self.selected = None;
                    }
                }
                self.recompute();
            }
            DaemonEvent::Session { transfer } => self.on_session(transfer, cx),
            DaemonEvent::Progress {
                id,
                transferred,
                total,
            } => {
                if let Some(slot) = self.transfers.iter_mut().find(|t| t.id == id) {
                    slot.transferred = slot.transferred.max(transferred);
                    if total > 0 {
                        slot.total_bytes = total;
                    }
                }
            }
            DaemonEvent::File { id, index, file } => {
                if let Some(slot) = self.transfers.iter_mut().find(|t| t.id == id) {
                    if let Some(target) = slot.files.get_mut(index) {
                        *target = file;
                    }
                }
            }
            DaemonEvent::Approval { request } => {
                let known = self.approvals.iter().any(|a| a.id == request.id);
                if !known {
                    self.approvals.push(request);
                }
                if self.modal.is_none() {
                    self.modal = Some(Modal::Approval);
                }
            }
            DaemonEvent::ApprovalResolved { id, .. } => {
                self.approvals.retain(|a| a.id != id);
            }
            DaemonEvent::Trust { peers } => {
                self.trust = peers;
                self.recompute();
            }
            DaemonEvent::Config {
                out_dir,
                policy,
                name,
            } => {
                self.config.out_dir = out_dir;
                self.config.policy = policy_wire(policy);
                if !name.is_empty() && name != self.status.name {
                    self.status.name = name;
                }
            }
        }
        cx.notify();
    }
    pub(super) fn upsert_transfer(&mut self, transfer: TransferView) {
        let merged = merge_transfer_view(
            self.transfers.iter().find(|t| t.id == transfer.id),
            &transfer,
        );
        match self.transfers.iter_mut().find(|t| t.id == transfer.id) {
            Some(slot) => *slot = merged,
            None => self.transfers.push(merged),
        }
        self.transfers.sort_by(compare_transfers);
        self.transfers.truncate(50);
    }

    fn seed_route_states(&mut self, transfers: &[TransferView]) {
        for transfer in transfers {
            if let Some(captured) = &transfer.captured_peer {
                let addr = transfer
                    .peer_addr
                    .clone()
                    .unwrap_or_else(|| transfer.peer_id.clone());
                if !addr.is_empty() {
                    self.captured
                        .entry(addr)
                        .or_insert_with(|| captured.clone());
                }
            }
        }
        for saved in self.manual.clone() {
            if self.route_states.contains_key(&saved.addr) {
                continue;
            }
            let recent = transfers.iter().find(|t| {
                t.direction == Direction::Out
                    && (t.peer_addr.as_deref() == Some(saved.addr.as_str())
                        || t.peer_id == saved.addr)
                    && (t.status == TransferStatus::Done || t.status == TransferStatus::Failed)
            });
            if let Some(recent) = recent {
                let state = if recent.status == TransferStatus::Done {
                    RouteState::Live
                } else {
                    RouteState::Lost
                };
                self.route_states.insert(saved.addr.clone(), state);
            }
        }
    }
}
