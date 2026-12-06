//! Boots the in-process daemon and the GPUI window that fronts it.

mod api;
mod app;
mod assets;
mod daemon;
mod modals;
mod model;
mod render;
mod theme;
mod widgets;

use gpui::{
    px, size, App, AppContext, Application, Bounds, TitlebarOptions, WindowBounds, WindowOptions,
};
use std::sync::Arc;

fn main() {
    let _ = tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info,qd_core=info,qd_daemon=info".into()),
        )
        .try_init();

    let backend = match daemon::start() {
        Ok(backend) => backend,
        Err(error) => {
            eprintln!("quicdrop: cannot start the daemon: {error:#}");
            std::process::exit(1);
        }
    };
    eprintln!(
        "quicdrop desktop: api http://{} (in-process)",
        backend.daemon.addr
    );

    let shutdown = Arc::clone(&backend.daemon);
    let app = Application::new().with_assets(assets::Assets);

    app.run(move |cx: &mut App| {
        gpui_component::init(cx);
        let prefs = model::Prefs::load();
        theme::apply(prefs.theme.mode(), cx);

        let bounds = Bounds::centered(None, size(px(1060.), px(740.)), cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: Some(TitlebarOptions {
                title: Some("QuicDrop".into()),
                ..Default::default()
            }),
            ..Default::default()
        };

        let backend = backend_for_window(backend);
        let opened = cx.open_window(options, move |window, cx| {
            let view = cx.new(|cx| app::AppView::new(backend, window, cx));
            cx.new(|cx| gpui_component::Root::new(view, window, cx))
        });
        if let Err(error) = opened {
            eprintln!("quicdrop: cannot open a window: {error}");
            cx.quit();
        }

        cx.on_app_quit(move |_cx| {
            let daemon = shutdown.clone();
            async move {
                daemon.shutdown();
            }
        })
        .detach();
    });
}

fn backend_for_window(backend: daemon::Backend) -> daemon::Backend {
    backend
}
