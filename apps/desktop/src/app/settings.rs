use super::*;
use crate::theme;
use gpui::PathPromptOptions;
use gpui_component::input::InputState;
use serde_json::json;

impl AppView {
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
        let mode = theme_pref.resolve(window);
        self.palette = Palette::for_mode(mode);
        theme::apply(mode, Some(window), cx);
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
}
