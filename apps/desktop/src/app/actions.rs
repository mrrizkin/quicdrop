use super::*;

use crate::theme;
use anyhow::Result;
use gpui::{ClipboardItem, PathPromptOptions, Timer};
use serde_json::json;

pub(super) fn policy_wire(policy: qd_core::server::Policy) -> String {
    match policy {
        qd_core::server::Policy::Auto => "auto",
        qd_core::server::Policy::Deny => "deny",
        qd_core::server::Policy::Ask => "ask",
    }
    .to_string()
}

impl AppView {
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

    pub fn toggle_theme(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.prefs.theme = self.prefs.theme.next();
        self.prefs.save();
        let mode = self.prefs.theme.resolve(window);
        self.palette = Palette::for_mode(mode);
        theme::apply(mode, Some(window), cx);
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

pub(super) fn open_path(path: &str) {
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
