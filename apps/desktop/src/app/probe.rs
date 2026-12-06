use super::*;

use gpui::Timer;
use std::time::Duration;

impl AppView {
    pub(super) fn start_probe_loop(&mut self, cx: &mut Context<Self>) {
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
}
