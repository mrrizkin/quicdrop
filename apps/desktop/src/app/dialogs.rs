use super::*;

use crate::model::{with_default_port, SavedAddress};

impl AppView {
    pub fn close_modal(&mut self, cx: &mut Context<Self>) {
        self.modal = None;
        self.add = None;
        self.link = None;
        self.mismatch = None;
        self.settings = None;
        cx.notify();
    }
    pub fn pump_pending_inputs(&mut self, window: &mut gpui::Window, cx: &mut gpui::Context<Self>) {
        if let Some(seed) = self.link_label_seed.take() {
            let input = self.link_label.clone();
            input.update(cx, |state, cx| state.set_value(seed, window, cx));
        }
        if let Some(dir) = self.pending_out_dir.take() {
            if let Some(draft) = &self.settings {
                let input = draft.out_dir.clone();
                input.update(cx, |state, cx| state.set_value(dir, window, cx));
            }
        }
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

    pub(super) fn save_addresses(&mut self) {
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
}
