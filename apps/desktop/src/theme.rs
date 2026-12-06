//! Colour tokens and theme wiring. Values mirror the CSS tokens the old webview used, so the
//! GPUI window keeps the same look in both modes.

use gpui::{rgb, App, Hsla, Window, WindowAppearance};
use gpui_component::theme::ThemeMode;
use gpui_component::theme::{Theme, ThemeColor};

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ThemePref {
    #[default]
    System,
    Light,
    Dark,
}

impl ThemePref {
    pub const ALL: [Self; 3] = [Self::System, Self::Light, Self::Dark];

    pub fn label(self) -> &'static str {
        match self {
            Self::System => "System",
            Self::Light => "Light",
            Self::Dark => "Dark",
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::System => Self::Light,
            Self::Light => Self::Dark,
            Self::Dark => Self::System,
        }
    }

    /// Whether the window should follow the desktop's colour scheme.
    pub fn is_system(self) -> bool {
        matches!(self, Self::System)
    }

    /// Resolve to a concrete mode, reading the desktop's colour scheme for `System`.
    ///
    /// On Linux the scheme comes from the XDG desktop portal, so a portal-less session reports
    /// light; `QUICDROP_THEME=light|dark` overrides that for such sessions.
    pub fn resolve(self, window: &Window) -> ThemeMode {
        if let Ok(forced) = std::env::var("QUICDROP_THEME") {
            match forced.trim().to_ascii_lowercase().as_str() {
                "dark" => return ThemeMode::Dark,
                "light" => return ThemeMode::Light,
                _ => {}
            }
        }
        match self {
            Self::System => match window.appearance() {
                WindowAppearance::Dark | WindowAppearance::VibrantDark => ThemeMode::Dark,
                _ => ThemeMode::Light,
            },
            Self::Light => ThemeMode::Light,
            Self::Dark => ThemeMode::Dark,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub chrome: Hsla,
    pub side: Hsla,
    pub panel: Hsla,
    pub bg: Hsla,
    pub sep: Hsla,
    pub sep2: Hsla,
    pub text: Hsla,
    pub text2: Hsla,
    pub text3: Hsla,
    pub accent: Hsla,
    pub accent2: Hsla,
    pub accent_ink: Hsla,
    pub sel: Hsla,
    pub ok: Hsla,
    pub ok_bg: Hsla,
    pub warn: Hsla,
    pub warn_bg: Hsla,
    pub err: Hsla,
    pub err_bg: Hsla,
    pub is_dark: bool,
}

fn h(hex: u32) -> Hsla {
    rgb(hex).into()
}

impl Palette {
    pub fn light() -> Self {
        Self {
            chrome: h(0xececee),
            side: h(0xf4f4f6),
            panel: h(0xffffff),
            bg: h(0xffffff),
            sep: h(0xd9d9de),
            sep2: h(0xebebef),
            text: h(0x1d1d1f),
            text2: h(0x6e6e73),
            text3: h(0x9a9aa0),
            accent: h(0x0b7a55),
            accent2: h(0x0f9d6e),
            accent_ink: h(0xffffff),
            sel: h(0xe4f2ec),
            ok: h(0x1c8f4a),
            ok_bg: h(0xe4f5ea),
            warn: h(0x9a6700),
            warn_bg: h(0xfff3d6),
            err: h(0xc9302c),
            err_bg: h(0xfff2f1),
            is_dark: false,
        }
    }

    pub fn dark() -> Self {
        Self {
            chrome: h(0x2a2a2e),
            side: h(0x232326),
            panel: h(0x1c1c1e),
            bg: h(0x1c1c1e),
            sep: h(0x3a3a3e),
            sep2: h(0x2c2c30),
            text: h(0xf2f2f7),
            text2: h(0xa1a1a8),
            text3: h(0x7a7a80),
            accent: h(0x2ec27e),
            accent2: h(0x35d38a),
            accent_ink: h(0x0d1b15),
            sel: h(0x16352a),
            ok: h(0x32d74b),
            ok_bg: h(0x16351f),
            warn: h(0xffd60a),
            warn_bg: h(0x3a2f10),
            err: h(0xff453a),
            err_bg: h(0x3a1c1a),
            is_dark: true,
        }
    }

    pub fn for_mode(mode: ThemeMode) -> Self {
        match mode {
            ThemeMode::Dark => Self::dark(),
            _ => Self::light(),
        }
    }

    /// Stable avatar tint per device id, shared by every device rendered from the same id.
    pub fn avatar(&self, seed: &str) -> Hsla {
        let mut hue: u32 = 0;
        for byte in seed.bytes() {
            hue = (hue.wrapping_mul(31).wrapping_add(byte as u32)) % 360;
        }
        let hue = hue as f32 / 360.0;
        let (s, l) = if self.is_dark {
            (0.42, 0.36)
        } else {
            (0.34, 0.90)
        };
        Hsla {
            h: hue,
            s,
            l,
            a: 1.0,
        }
    }

    pub fn avatar_text(&self, seed: &str) -> Hsla {
        if self.is_dark {
            self.text
        } else {
            let mut hue: u32 = 0;
            for byte in seed.bytes() {
                hue = (hue.wrapping_mul(31).wrapping_add(byte as u32)) % 360;
            }
            Hsla {
                h: hue as f32 / 360.0,
                s: 0.55,
                l: 0.28,
                a: 1.0,
            }
        }
    }
}

/// Switch the gpui-component theme and overlay the QuicDrop tokens on top.
pub fn apply(mode: ThemeMode, window: Option<&mut Window>, cx: &mut App) {
    let palette = Palette::for_mode(mode);
    Theme::change(mode, window, cx);
    let theme = Theme::global_mut(cx);
    theme.colors = ThemeColor {
        accent: palette.sel,
        accent_foreground: palette.text,
        background: palette.bg,
        border: palette.sep2,
        caret: palette.accent,
        danger: palette.err,
        danger_foreground: palette.panel,
        foreground: palette.text,
        input: palette.sep,
        link: palette.accent,
        link_hover: palette.accent2,
        list: palette.panel,
        list_active: palette.sel,
        list_active_border: palette.accent,
        list_even: palette.panel,
        list_head: palette.side,
        list_hover: palette.side,
        muted: palette.side,
        muted_foreground: palette.text2,
        popover: palette.panel,
        popover_foreground: palette.text,
        primary: palette.accent,
        primary_active: palette.accent,
        primary_foreground: palette.accent_ink,
        primary_hover: palette.accent2,
        progress_bar: palette.accent,
        ring: palette.accent,
        scrollbar: palette.side,
        scrollbar_thumb: palette.sep,
        scrollbar_thumb_hover: palette.text3,
        secondary: palette.side,
        secondary_active: palette.chrome,
        secondary_foreground: palette.text,
        secondary_hover: palette.chrome,
        selection: palette.sel,
        sidebar: palette.side,
        sidebar_accent: palette.sel,
        sidebar_accent_foreground: palette.text,
        sidebar_border: palette.sep2,
        sidebar_foreground: palette.text,
        sidebar_primary: palette.accent,
        sidebar_primary_foreground: palette.accent_ink,
        skeleton: palette.sep2,
        success: palette.ok,
        success_foreground: palette.panel,
        switch: palette.accent,
        tab: palette.panel,
        tab_active: palette.panel,
        tab_active_foreground: palette.text,
        tab_bar: palette.side,
        tab_foreground: palette.text2,
        title_bar: palette.chrome,
        title_bar_border: palette.sep,
        warning: palette.warn,
        warning_foreground: palette.panel,
        ..theme.colors
    };
}
