//! Window state and the actions that mutate it. Rendering lives in `render`.

mod actions;
mod dialogs;
mod link;
mod probe;
mod session;
mod settings;
mod sync;

use crate::api::Rpc;
use crate::daemon::Backend;
use crate::model::*;
use crate::theme::Palette;
use futures::StreamExt;
use gpui::{AppContext, Context, Entity, Window};
use gpui_component::input::InputState;
use qd_daemon::{ApprovalView, CapturedPeerInfo, Daemon, PeerView, TransferView};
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
    appearance: Option<gpui::Subscription>,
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
    /// Follow the desktop's colour scheme while the theme preference is `System`.
    pub fn watch_appearance(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let handle = cx.entity().downgrade();
        self.appearance = Some(window.observe_window_appearance(move |window, cx| {
            let _ = handle.update(cx, |this, cx| {
                if !this.prefs.theme.is_system() {
                    return;
                }
                let mode = crate::theme::ThemePref::System.resolve(window);
                this.palette = Palette::for_mode(mode);
                crate::theme::apply(mode, Some(window), cx);
                cx.notify();
            });
        }));
    }

    pub fn new(backend: Backend, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let prefs = Prefs::load();
        let mode = prefs.theme.resolve(window);
        let palette = Palette::for_mode(mode);
        crate::theme::apply(mode, Some(window), cx);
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
            appearance: None,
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
}
