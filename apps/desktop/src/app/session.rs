use super::*;

use super::actions::open_path;
use qd_daemon::{Direction, TransferStatus};

impl AppView {
    pub(super) fn on_session(&mut self, transfer: TransferView, _cx: &mut Context<Self>) {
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
}
