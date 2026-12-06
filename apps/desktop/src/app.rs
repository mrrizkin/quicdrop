//! Window state and the actions that mutate it. Rendering lives in `render`.

use crate::api::Rpc;
use crate::daemon::Backend;
use crate::model::*;
use crate::theme::{self, Palette};
use anyhow::Result;
use futures::StreamExt;
use gpui::{AppContext, ClipboardItem, Context, Entity, PathPromptOptions, Timer, Window};
use gpui_component::input::InputState;
use qd_daemon::{
    ApprovalView, CapturedPeerInfo, Daemon, DaemonEvent, Direction, PeerView, TransferStatus,
    TransferView,
};
use serde_json::json;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pane {
    General,
    Files,
    Network,
    About,
}

impl Pane {
    pub const ALL: [Self; 4] = [Self::General, Self::Files, Self::Network, Self::About];

    pub fn label(self) -> &'static str {
        match self {
            Self::General => "General",
            Self::Files => "Files",
            Self::Network => "Network",
            Self::About => "About",
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            Self::General => "icons/sliders.svg",
            Self::Files => "icons/folder.svg",
            Self::Network => "icons/shield.svg",
            Self::About => "icons/info.svg",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Modal {
    Approval,
    AddDevice,
    Settings(Pane),
    Link,
    Mismatch,
}

pub struct AddDraft {
    pub address: Entity<InputState>,
    pub port: Entity<InputState>,
    pub label: Entity<InputState>,
    pub error: Option<String>,
}

pub struct SettingsDraft {
    pub pane: Pane,
    pub name: Entity<InputState>,
    pub out_dir: Entity<InputState>,
    pub theme: crate::theme::ThemePref,
    pub compact: bool,
    pub motion: bool,
    pub open_after: bool,
    pub policy: PolicyView,
    pub concurrency: usize,
    pub probe_enabled: bool,
    pub probe_interval: u64,
    pub probe_concurrency: usize,
    pub error: Option<String>,
}

pub struct LinkDraft {
    pub addr: String,
    pub device_id: String,
    pub platform: String,
    pub name: String,
    pub label: Entity<InputState>,
}

pub struct MismatchDraft {
    pub addr: String,
    pub expected: String,
    pub actual: String,
    pub platform: String,
    pub name: String,
}

pub struct Toast {
    pub message: String,
    pub tone: ToastTone,
    pub at: Instant,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToastTone {
    Info,
    Good,
    Bad,
}

pub struct AppView {
    pub daemon: Arc<Daemon>,
    pub rpc: Rpc,
    pub status: Status,
    pub peers: Vec<PeerView>,
    pub manual: Vec<SavedAddress>,
    pub route_states: HashMap<String, RouteState>,
    pub sections: Sections,
    pub selected: Option<String>,
    pub transfers: Vec<TransferView>,
    pub approvals: Vec<ApprovalView>,
    pub trust: Vec<TrustedPeer>,
    pub config: ConfigView,
    pub prefs: Prefs,
    pub palette: Palette,
    pub speeds: SpeedTracker,
    pub filter: Entity<InputState>,
    pub link_label: Entity<InputState>,
    pub link_label_seed: Option<String>,
    pub filter_query: String,
    pub modal: Option<Modal>,
    pub add: Option<AddDraft>,
    pub settings: Option<SettingsDraft>,
    pub link: Option<LinkDraft>,
    pub mismatch: Option<MismatchDraft>,
    pub expanded: HashSet<String>,
    pub captured: HashMap<String, CapturedPeerInfo>,
    pub prompted: HashSet<String>,
    pub toast: Option<Toast>,
    pub next_probe_at: Instant,
    pub pending_out_dir: Option<String>,
    pub last_refresh: Instant,
    pub daemon_error: Option<String>,
}

impl AppView {
    pub fn new(backend: Backend, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let prefs = Prefs::load();
        let palette = Palette::for_mode(prefs.theme.mode());
        let filter = cx.new(|cx| InputState::new(window, cx).placeholder("Filter files"));
        let link_label = cx.new(|cx| InputState::new(window, cx));
        let manual = prefs.addresses.clone();

        let Backend {
            daemon,
            rpc,
            events,
        } = backend;
        let mut view = Self {
            rpc: rpc.clone(),
            daemon,
            status: Status::default(),
            peers: Vec::new(),
            manual,
            route_states: HashMap::new(),
            sections: Sections::default(),
            selected: None,
            transfers: Vec::new(),
            approvals: Vec::new(),
            trust: Vec::new(),
            config: ConfigView::default(),
            prefs,
            palette,
            speeds: SpeedTracker::default(),
            filter,
            link_label,
            link_label_seed: None,
            filter_query: String::new(),
            modal: None,
            add: None,
            settings: None,
            link: None,
            mismatch: None,
            expanded: HashSet::new(),
            captured: HashMap::new(),
            prompted: HashSet::new(),
            toast: None,
            next_probe_at: Instant::now() + Duration::from_secs(3),
            pending_out_dir: None,
            last_refresh: Instant::now(),
            daemon_error: None,
        };
        view.recompute();

        // Events arrive coalesced from the daemon runtime; one redraw per batch.
        let mut events = events;
        cx.spawn_in(window, async move |this, cx| {
            while let Some(event) = events.next().await {
                let mut batch = vec![event];
                while let Ok(next) = events.try_recv() {
                    batch.push(next);
                }
                let applied = this.update(cx, |view, cx| {
                    for event in batch {
                        view.apply_event(event, cx);
                    }
                    cx.notify();
                });
                if applied.is_err() {
                    break;
                }
            }
        })
        .detach();

        view.refresh(cx);
        view.start_probe_loop(cx);
        view.start_refresh_loop(cx);
        view
    }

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

    fn start_refresh_loop(&mut self, cx: &mut Context<Self>) {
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

    fn on_session(&mut self, transfer: TransferView, _cx: &mut Context<Self>) {
        let previous = self.transfers.iter().find(|t| t.id == transfer.id).cloned();
        let previous_phase = previous.as_ref().map(transfer_phase);
        let target_addr = transfer
            .peer_addr
            .clone()
            .unwrap_or_else(|| transfer.peer_id.clone());

        if transfer.direction == Direction::Out
            && !target_addr.is_empty()
            && self.manual.iter().any(|p| p.addr == target_addr)
        {
            match transfer.status {
                TransferStatus::Done => {
                    self.route_states
                        .insert(target_addr.clone(), RouteState::Live);
                    self.recompute();
                }
                TransferStatus::Failed => {
                    self.route_states
                        .insert(target_addr.clone(), RouteState::Lost);
                    self.recompute();
                }
                _ => {}
            }
        }

        if let Some(captured) = transfer.captured_peer.clone() {
            if transfer.direction == Direction::Out && !target_addr.is_empty() {
                self.captured.insert(target_addr.clone(), captured.clone());
                if let Some(saved) = self.manual.iter().find(|p| p.addr == target_addr).cloned() {
                    if saved.device_id.is_empty()
                        && !saved.decline_link
                        && !self.prompted.contains(&transfer.id)
                    {
                        self.prompted.insert(transfer.id.clone());
                        self.open_link(&saved, &captured);
                    }
                }
            }
        }

        let mismatched = transfer.direction == Direction::Out
            && transfer.status == TransferStatus::Failed
            && transfer
                .error
                .as_deref()
                .is_some_and(|error| error.contains("device id mismatch"));
        if mismatched {
            if let Some((actual, expected)) = transfer.error.as_deref().and_then(identity_mismatch)
            {
                self.mismatch = Some(MismatchDraft {
                    addr: target_addr.clone(),
                    actual,
                    expected,
                    platform: transfer
                        .captured_peer
                        .as_ref()
                        .map(|p| p.platform.clone())
                        .unwrap_or_default(),
                    name: transfer
                        .captured_peer
                        .as_ref()
                        .map(|p| p.name.clone())
                        .unwrap_or_default(),
                });
                self.modal = Some(Modal::Mismatch);
            }
        }

        if self.prefs.open_after
            && transfer.direction == Direction::In
            && transfer.status == TransferStatus::Done
            && previous_phase != Some(Phase::Done)
        {
            open_path(&self.config.out_dir);
        }

        self.upsert_transfer(transfer);
    }

    fn upsert_transfer(&mut self, transfer: TransferView) {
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

    pub fn recompute(&mut self) {
        let trusted: HashSet<String> = self.trust.iter().map(|p| p.device_id.clone()).collect();
        let mut peers = self.peers.clone();
        for peer in &mut peers {
            peer.trusted = !peer.device_id.is_empty() && trusted.contains(&peer.device_id);
        }
        let devices = build_devices(&peers, &self.manual, &self.route_states);
        self.sections = assign_sections(&devices);
    }

    pub fn selected_row(&self) -> Option<Row> {
        self.selected
            .as_deref()
            .and_then(|key| self.sections.find(key))
    }

    // ------------------------------------------------------------ actions

    pub fn toast(&mut self, message: impl Into<String>, tone: ToastTone, cx: &mut Context<Self>) {
        self.toast = Some(Toast {
            message: message.into(),
            tone,
            at: Instant::now(),
        });
        cx.notify();
        cx.spawn(async move |this, cx| {
            Timer::after(Duration::from_secs(4)).await;
            let _ = this.update(cx, |view, cx| {
                let expired = view
                    .toast
                    .as_ref()
                    .is_some_and(|toast| toast.at.elapsed() >= Duration::from_secs(4));
                if expired {
                    view.toast = None;
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub fn select_peer(&mut self, key: &str, cx: &mut Context<Self>) {
        self.selected = if self.selected.as_deref() == Some(key) {
            None
        } else {
            Some(key.to_string())
        };
        cx.notify();
    }

    pub fn cancel_transfer(&mut self, id: String, cx: &mut Context<Self>) {
        let rpc = self.rpc.clone();
        cx.spawn(async move |this, cx| {
            let result = rpc.cancel(&id).await;
            let _ = this.update(cx, |view, cx| match result {
                Ok(_) => view.toast(
                    "Transfer cancelled. Sending the same files again resumes it.",
                    ToastTone::Info,
                    cx,
                ),
                Err(error) => view.toast(format!("Could not cancel: {error}"), ToastTone::Bad, cx),
            });
        })
        .detach();
    }

    pub fn clear_history(&mut self, cx: &mut Context<Self>) {
        let rpc = self.rpc.clone();
        cx.spawn(async move |this, cx| {
            let result = rpc.clear_transfers().await;
            let _ = this.update(cx, |view, cx| match result {
                Ok(_) => {
                    view.transfers.clear();
                    view.speeds.clear();
                    view.toast("History cleared", ToastTone::Good, cx);
                }
                Err(error) => view.toast(format!("{error}"), ToastTone::Bad, cx),
            });
        })
        .detach();
    }

    pub fn respond_approval(
        &mut self,
        id: String,
        accept: bool,
        remember: bool,
        cx: &mut Context<Self>,
    ) {
        let rpc = self.rpc.clone();
        cx.spawn(async move |this, cx| {
            let result = rpc.respond_approval(&id, accept, remember).await;
            let _ = this.update(cx, |view, cx| match result {
                Ok(_) => {
                    view.approvals.retain(|a| a.id != id);
                    if remember {
                        view.refresh(cx);
                    }
                    if view.approvals.is_empty() && view.modal == Some(Modal::Approval) {
                        view.modal = None;
                    }
                    cx.notify();
                }
                Err(error) => {
                    view.toast(format!("Could not answer: {error}"), ToastTone::Bad, cx);
                    view.refresh(cx);
                }
            });
        })
        .detach();
    }

    pub fn forget(&mut self, device_id: String, cx: &mut Context<Self>) {
        let rpc = self.rpc.clone();
        cx.spawn(async move |this, cx| {
            let result = rpc.forget(&device_id).await;
            let _ = this.update(cx, |view, cx| match result {
                Ok(_) => {
                    view.trust.retain(|p| p.device_id != device_id);
                    view.recompute();
                    view.toast("Device forgotten", ToastTone::Good, cx);
                }
                Err(error) => view.toast(
                    format!("Could not forget device: {error}"),
                    ToastTone::Bad,
                    cx,
                ),
            });
        })
        .detach();
    }

    pub fn pick_files(&mut self, row: Row, cx: &mut Context<Self>, window: &mut Window) {
        let paths = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: true,
            prompt: Some("Send files".into()),
        });
        self.send_paths(row, paths, window, cx);
    }

    pub fn pick_folders(&mut self, row: Row, cx: &mut Context<Self>, window: &mut Window) {
        let paths = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: true,
            prompt: Some("Send folders".into()),
        });
        self.send_paths(row, paths, window, cx);
    }

    fn send_paths(
        &mut self,
        row: Row,
        paths: futures::channel::oneshot::Receiver<Result<Option<Vec<std::path::PathBuf>>>>,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let rpc = self.rpc.clone();
        let name = row.name.clone();
        let target = row.send_target();
        let device_id = row.device_id.clone();
        let addr = row.addr.clone();
        let manual = row.manual;
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(paths))) = paths.await else {
                return;
            };
            if paths.is_empty() {
                return;
            }
            let body = json!({
                "to": target,
                "device_id": if device_id.is_empty() { serde_json::Value::Null } else { json!(device_id) },
                "peer_name": name,
                "paths": paths,
                "concurrency": 8,
            });
            let result = rpc.send(body).await;
            let _ = this.update(cx, move |view, cx| match result {
                Ok(_) => view.toast(format!("Sending to {name}…"), ToastTone::Info, cx),
                Err(error) => {
                    if manual {
                        view.route_states.insert(addr.clone(), RouteState::Lost);
                        view.recompute();
                    }
                    view.toast(format!("Send failed: {error}"), ToastTone::Bad, cx);
                }
            });
        })
        .detach();
    }

    pub fn drop_paths(&mut self, paths: Vec<std::path::PathBuf>, cx: &mut Context<Self>) {
        let Some(row) = self.selected_row() else {
            self.toast(
                "Select a device first, then drop files.",
                ToastTone::Info,
                cx,
            );
            return;
        };
        if paths.is_empty() {
            return;
        }
        let rpc = self.rpc.clone();
        let name = row.name.clone();
        let target = row.send_target();
        let device_id = row.device_id.clone();
        cx.spawn(async move |this, cx| {
            let body = json!({
                "to": target,
                "device_id": if device_id.is_empty() { serde_json::Value::Null } else { json!(device_id) },
                "peer_name": name,
                "paths": paths,
                "concurrency": 8,
            });
            let result = rpc.send(body).await;
            let _ = this.update(cx, move |view, cx| match result {
                Ok(_) => view.toast(format!("Sending to {name}…"), ToastTone::Info, cx),
                Err(error) => view.toast(format!("Send failed: {error}"), ToastTone::Bad, cx),
            });
        })
        .detach();
    }

    pub fn open_out_dir(&mut self, cx: &mut Context<Self>) {
        let dir = self.config.out_dir.clone();
        if dir.is_empty() {
            return;
        }
        open_path(&dir);
        self.toast("Opening download folder", ToastTone::Info, cx);
    }

    pub fn copy_to_clipboard(&mut self, text: String, label: &str, cx: &mut Context<Self>) {
        if text.is_empty() {
            return;
        }
        cx.write_to_clipboard(ClipboardItem::new_string(text));
        self.toast(format!("{label} copied"), ToastTone::Good, cx);
    }

    pub fn toggle_theme(&mut self, cx: &mut Context<Self>) {
        self.prefs.theme = self.prefs.theme.next();
        self.prefs.save();
        self.palette = Palette::for_mode(self.prefs.theme.mode());
        theme::apply(self.prefs.theme.mode(), cx);
        cx.notify();
    }

    fn start_probe_loop(&mut self, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| loop {
            Timer::after(Duration::from_secs(1)).await;
            let Ok(Some((rpc, targets, interval))) = this.read_with(cx, |view, _| {
                if !view.prefs.probe_enabled || Instant::now() < view.next_probe_at {
                    return None;
                }
                let targets: Vec<(String, String)> = view
                    .manual
                    .iter()
                    .filter(|p| !p.device_id.is_empty())
                    .map(|p| (p.addr.clone(), p.device_id.clone()))
                    .collect();
                Some((
                    view.rpc.clone(),
                    targets,
                    view.prefs.probe_interval_secs.max(5),
                ))
            }) else {
                continue;
            };
            if targets.is_empty() {
                let _ = this.update(cx, |view, _| {
                    view.next_probe_at = Instant::now() + Duration::from_secs(5);
                });
                continue;
            }
            for (addr, device_id) in targets {
                let result = rpc.probe(&addr, Some(&device_id)).await;
                let state = match &result {
                    Ok(value) if value.get("ok").and_then(|v| v.as_bool()) == Some(true) => {
                        RouteState::Live
                    }
                    _ => RouteState::Lost,
                };
                if this
                    .update(cx, |view, cx| {
                        view.route_states.insert(addr, state);
                        view.recompute();
                        cx.notify();
                    })
                    .is_err()
                {
                    return;
                }
            }
            let _ = this.update(cx, |view, _| {
                view.next_probe_at = Instant::now() + Duration::from_secs(interval);
            });
        })
        .detach();
    }

    // ------------------------------------------------------------ modals

    pub fn open_add_device(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let port = if self.status.quic_port > 0 {
            self.status.quic_port.to_string()
        } else {
            "53320".into()
        };
        let address =
            cx.new(|cx| InputState::new(window, cx).placeholder("hostname or IP address"));
        let port_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("53320")
                .default_value(port)
        });
        let label =
            cx.new(|cx| InputState::new(window, cx).placeholder("Optional, shown in the list"));
        address.update(cx, |state, cx| state.focus(window, cx));
        self.add = Some(AddDraft {
            address,
            port: port_input,
            label,
            error: None,
        });
        self.modal = Some(Modal::AddDevice);
        cx.notify();
    }

    pub fn submit_add_device(&mut self, _window: &mut Window, cx: &mut Context<Self>) {
        let Some(draft) = &self.add else {
            return;
        };
        let address = draft.address.read(cx).value().trim().to_string();
        let port_text = draft.port.read(cx).value().trim().to_string();
        let label = draft.label.read(cx).value().trim().to_string();
        if address.is_empty() {
            if let Some(draft) = &mut self.add {
                draft.error = Some("Enter a hostname or IP address.".into());
            }
            cx.notify();
            return;
        }
        let port = match port_text.parse::<u32>() {
            Ok(port) if (1..=65535).contains(&port) => port as u16,
            _ if port_text.is_empty() => self.status.quic_port.max(53320),
            _ => {
                if let Some(draft) = &mut self.add {
                    draft.error = Some("Port must be between 1 and 65535.".into());
                }
                cx.notify();
                return;
            }
        };
        let addr = with_default_port(&address, port);
        if self.manual.iter().any(|peer| peer.addr == addr) {
            if let Some(draft) = &mut self.add {
                draft.error = Some(format!("{addr} is already in the list."));
            }
            cx.notify();
            return;
        }
        self.manual.push(SavedAddress {
            addr: addr.clone(),
            label: label.clone(),
            device_id: String::new(),
            platform: String::new(),
            decline_link: false,
        });
        self.save_addresses();
        self.recompute();
        self.selected = Some(Row::manual_key(&addr));
        self.add = None;
        self.modal = None;
        self.toast(
            format!("{addr} added. Choose files or a folder."),
            ToastTone::Good,
            cx,
        );
    }

    fn save_addresses(&mut self) {
        self.prefs.addresses = self.manual.clone();
        self.prefs.save();
    }

    pub fn remove_address(&mut self, addr: &str, cx: &mut Context<Self>) {
        self.manual.retain(|peer| peer.addr != addr);
        self.route_states.remove(addr);
        if self.selected.as_deref() == Some(Row::manual_key(addr).as_str())
            || self.selected.as_deref() == Some(addr)
        {
            self.selected = None;
        }
        self.save_addresses();
        self.recompute();
        self.toast(format!("{addr} removed"), ToastTone::Info, cx);
    }

    pub fn open_link(&mut self, saved: &SavedAddress, captured: &CapturedPeerInfo) {
        let label = if saved.label.is_empty() {
            captured.name.clone()
        } else {
            saved.label.clone()
        };
        self.link = Some(LinkDraft {
            addr: saved.addr.clone(),
            device_id: captured.device_id.clone(),
            platform: captured.platform.clone(),
            name: captured.name.clone(),
            label: self.link_label.clone(),
        });
        self.link_label_seed = Some(label);
        self.modal = Some(Modal::Link);
    }

    pub fn open_manual_link(&mut self, addr: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Some(saved) = self.manual.iter().find(|p| p.addr == addr).cloned() else {
            return;
        };
        let captured = self.captured.get(addr).cloned().or_else(|| {
            self.transfers.iter().find_map(|transfer| {
                let target = transfer
                    .peer_addr
                    .clone()
                    .unwrap_or_else(|| transfer.peer_id.clone());
                (target == addr)
                    .then(|| transfer.captured_peer.clone())
                    .flatten()
            })
        });
        let Some(captured) = captured else {
            self.toast(
                format!("Send files to {addr} first to capture and verify its identity."),
                ToastTone::Info,
                cx,
            );
            return;
        };
        let label = if saved.label.is_empty() {
            captured.name.clone()
        } else {
            saved.label.clone()
        };
        let input = cx.new(|cx| InputState::new(window, cx).default_value(label));
        self.link = Some(LinkDraft {
            addr: saved.addr.clone(),
            device_id: captured.device_id.clone(),
            platform: captured.platform.clone(),
            name: captured.name.clone(),
            label: input,
        });
        self.modal = Some(Modal::Link);
        cx.notify();
    }

    pub fn confirm_link(&mut self, label: String, cx: &mut Context<Self>) {
        let Some(draft) = self.link.take() else {
            return;
        };
        let Some(saved) = self.manual.iter_mut().find(|p| p.addr == draft.addr) else {
            return;
        };
        saved.device_id = draft.device_id.clone();
        if !draft.platform.is_empty() {
            saved.platform = draft.platform.clone();
        }
        saved.label = label.clone();
        saved.decline_link = false;
        self.save_addresses();
        self.recompute();
        self.modal = None;
        self.toast(
            format!("Linked {} to {}", short_id(&draft.device_id), draft.addr),
            ToastTone::Good,
            cx,
        );
    }

    pub fn decline_link(&mut self, cx: &mut Context<Self>) {
        let Some(draft) = self.link.take() else {
            return;
        };
        if let Some(saved) = self.manual.iter_mut().find(|p| p.addr == draft.addr) {
            saved.decline_link = true;
        }
        self.save_addresses();
        self.recompute();
        self.modal = None;
        cx.notify();
    }

    pub fn relink(&mut self, cx: &mut Context<Self>) {
        let Some(draft) = self.mismatch.take() else {
            return;
        };
        if draft.actual == "unknown" {
            return;
        }
        let label = self
            .manual
            .iter()
            .find(|p| p.addr == draft.addr)
            .map(|p| p.label.clone())
            .unwrap_or_default();
        if let Some(saved) = self.manual.iter_mut().find(|p| p.addr == draft.addr) {
            saved.device_id = draft.actual.clone();
            if !draft.platform.is_empty() {
                saved.platform = draft.platform.clone();
            }
            saved.label = label;
            saved.decline_link = false;
        }
        self.save_addresses();
        self.recompute();
        self.modal = None;
        self.toast(
            format!("Re-linked {} to {}", draft.addr, short_id(&draft.actual)),
            ToastTone::Good,
            cx,
        );
    }

    pub fn open_settings(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let prefs = self.prefs.clone();
        let name = cx.new(|cx| InputState::new(window, cx).default_value(self.status.name.clone()));
        let out_dir =
            cx.new(|cx| InputState::new(window, cx).default_value(self.config.out_dir.clone()));
        self.settings = Some(SettingsDraft {
            pane: Pane::General,
            name,
            out_dir,
            theme: prefs.theme,
            compact: prefs.compact,
            motion: prefs.motion,
            open_after: prefs.open_after,
            policy: PolicyView::from_wire(if self.config.policy.is_empty() {
                self.status.policy.wire()
            } else {
                &self.config.policy
            }),
            concurrency: self.config.concurrency.max(2),
            probe_enabled: prefs.probe_enabled,
            probe_interval: prefs.probe_interval_secs,
            probe_concurrency: prefs.probe_concurrency,
            error: None,
        });
        self.modal = Some(Modal::Settings(Pane::General));
        cx.notify();
    }

    pub fn save_settings(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(draft) = &self.settings else {
            return;
        };
        let name = draft.name.read(cx).value().trim().to_string();
        let out_dir = draft.out_dir.read(cx).value().trim().to_string();
        let theme_pref = draft.theme;
        let compact = draft.compact;
        let motion = draft.motion;
        let open_after = draft.open_after;
        let policy = draft.policy;
        let concurrency = draft.concurrency;
        let probe_enabled = draft.probe_enabled;
        let probe_interval = draft.probe_interval.max(5);
        let probe_concurrency = draft.probe_concurrency;

        self.prefs.theme = theme_pref;
        self.prefs.compact = compact;
        self.prefs.motion = motion;
        self.prefs.open_after = open_after;
        self.prefs.probe_enabled = probe_enabled;
        self.prefs.probe_interval_secs = probe_interval;
        self.prefs.probe_concurrency = probe_concurrency;
        self.prefs.save();
        self.palette = Palette::for_mode(theme_pref.mode());
        theme::apply(theme_pref.mode(), cx);
        self.next_probe_at = Instant::now();

        let body = json!({
            "out_dir": if out_dir.is_empty() { serde_json::Value::Null } else { json!(out_dir) },
            "policy": policy.wire(),
            "concurrency": concurrency,
            "name": if name.is_empty() { serde_json::Value::Null } else { json!(name) },
        });
        let rpc = self.rpc.clone();
        cx.spawn_in(window, async move |this, cx| {
            let result = rpc.patch_config(body).await;
            let _ = this.update(cx, |view, cx| match result {
                Ok(reply) => {
                    if !reply.name.is_empty() {
                        view.status.name = reply.name.clone();
                    }
                    if !reply.short_id.is_empty() {
                        view.status.short_id = reply.short_id;
                    }
                    view.config.out_dir = out_dir;
                    view.config.policy = policy.wire().to_string();
                    view.config.concurrency = concurrency;
                    view.settings = None;
                    view.modal = None;
                    view.toast(
                        if reply.name.is_empty() {
                            "Settings saved".to_string()
                        } else {
                            format!("Saved as {}", reply.name)
                        },
                        ToastTone::Good,
                        cx,
                    );
                    view.refresh(cx);
                }
                Err(error) => {
                    if let Some(draft) = &mut view.settings {
                        draft.error = Some(format!("{error}"));
                    }
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub fn browse_out_dir(&mut self, _window: &mut Window, cx: &mut Context<Self>) {
        let paths = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some("Save received files here".into()),
        });
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(paths))) = paths.await else {
                return;
            };
            let Some(dir) = paths.first().cloned() else {
                return;
            };
            let _ = this.update(cx, |view, cx| {
                view.pending_out_dir = Some(dir.display().to_string());
                cx.notify();
            });
        })
        .detach();
    }

    pub fn close_modal(&mut self, cx: &mut Context<Self>) {
        self.modal = None;
        self.add = None;
        self.link = None;
        self.mismatch = None;
        self.settings = None;
        cx.notify();
    }

    pub fn sync_filter(&mut self, cx: &mut Context<Self>) {
        let value = self.filter.read(cx).value().to_string();
        if value != self.filter_query {
            self.filter_query = value;
            cx.notify();
        }
    }
}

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

fn policy_wire(policy: qd_core::server::Policy) -> String {
    match policy {
        qd_core::server::Policy::Auto => "auto",
        qd_core::server::Policy::Deny => "deny",
        qd_core::server::Policy::Ask => "ask",
    }
    .to_string()
}

pub fn open_path(path: &str) {
    if path.is_empty() {
        return;
    }
    let opener = if cfg!(target_os = "macos") {
        "open"
    } else if cfg!(target_os = "windows") {
        "explorer"
    } else {
        "xdg-open"
    };
    let path = path.to_string();
    std::thread::spawn(move || {
        let _ = std::process::Command::new(opener).arg(path).spawn();
    });
}
