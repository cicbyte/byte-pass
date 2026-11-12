//! assets —— 应用资源源。
//!
//! 组合两处资源：完整 Lucide 图标目录（`gpui_kit::assets::AllAssets`，
//! 默认的 `Assets` 只内嵌约 110 个常用图标）+ 应用自带的 logo 位图
//! （托盘图标也从它解码）。

use std::borrow::Cow;

use gpui_kit::*;

pub const LOGO: &str = "logo.png";

static LOGO_PNG: &[u8] = include_bytes!("../assets/logo.png");

/// logo 位图（托盘图标解码用）
pub(crate) fn logo_png() -> &'static [u8] {
    LOGO_PNG
}

#[derive(Clone, Copy, Default)]
pub struct AppAssets;

impl AssetSource for AppAssets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        if path == LOGO {
            return Ok(Some(Cow::Borrowed(LOGO_PNG)));
        }
        assets::AllAssets.load(path)
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        let mut paths = assets::AllAssets.list(path)?;
        if LOGO.starts_with(path) {
            paths.push(LOGO.into());
        }
        paths.sort();
        paths.dedup();
        Ok(paths)
    }
}
