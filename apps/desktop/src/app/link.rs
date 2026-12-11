use super::*;

use gpui_component::input::InputState;

impl AppView {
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
}
