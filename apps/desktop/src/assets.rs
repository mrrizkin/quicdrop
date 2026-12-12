//! Icons embedded in the binary so the window never depends on files on disk.

use anyhow::Result;
use gpui::{AssetSource, SharedString};
use std::borrow::Cow;

macro_rules! icons {
    ($($name:literal),* $(,)?) => {
        const ICONS: &[(&str, &[u8])] = &[
            $(($name, include_bytes!(concat!("../assets/icons/", $name, ".svg"))),)*
        ];
    };
}

icons![
    "alert", "check", "download", "file", "folder", "inbox", "info", "laptop", "link", "mark",
    "monitor", "moon", "phone", "plus", "search", "shield", "sliders", "stop", "sun", "trash",
    "upload", "x",
];

pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        if let Some(name) = path
            .strip_prefix("icons/")
            .and_then(|p| p.strip_suffix(".svg"))
        {
            return Ok(ICONS
                .iter()
                .find(|(icon, _)| *icon == name)
                .map(|(_, bytes)| Cow::Borrowed(*bytes)));
        }
        Ok(None)
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        if path == "icons" {
            return Ok(ICONS
                .iter()
                .map(|(name, _)| SharedString::from(format!("{name}.svg")))
                .collect());
        }
        Ok(Vec::new())
    }
}
