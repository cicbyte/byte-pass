//! prefs —— 纯界面偏好（明暗 / 侧栏折叠 / 窗口位置 / 主题 / 壁纸 / 动画）。
//!
//! 原版把这类前端偏好放 localStorage、不碰 config.toml；原生端对应地落在
//! 配置目录下的 `byte-pass-ui.json`，与 core 的配置互不干扰。

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::style::Mode;
use crate::theme_colors::ThemeColors;

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct WindowRect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

/// 壁纸设置（对齐 stores/wallpaper.ts 的 `bl-wallpaper`）。壁纸【文件】在数据目录 `wallpapers/`，
/// 这里只有开关 / 选中项 / 三个数值
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WallpaperPrefs {
    #[serde(default)]
    pub enabled: bool,
    /// 选中的壁纸文件名（None = 没选）
    #[serde(default)]
    pub active_name: Option<String>,
    /// 壁纸层模糊，0~40 px
    #[serde(default)]
    pub blur: u32,
    /// 遮罩浓度，0~0.8
    #[serde(default = "default_mask")]
    pub mask: f32,
    /// 面板透明度，0~0.7（越大越透出壁纸）
    #[serde(default = "default_panel_alpha")]
    pub panel_alpha: f32,
}

fn default_mask() -> f32 {
    0.3
}

fn default_panel_alpha() -> f32 {
    0.4
}

impl Default for WallpaperPrefs {
    fn default() -> Self {
        Self { enabled: false, active_name: None, blur: 0, mask: default_mask(), panel_alpha: default_panel_alpha() }
    }
}

impl WallpaperPrefs {
    /// 壁纸层是否该画（原版 hasWallpaper：开着 + 有选中项）
    pub fn on(&self) -> bool {
        self.enabled && self.active_name.is_some()
    }
}

/// 动画偏好（对齐 composables/useMotion.ts 的 `byte-pass-motion`）
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MotionPrefs {
    /// 总开关：关闭后所有过渡与入场瞬时完成
    #[serde(default = "default_true")]
    pub enabled: bool,
    /// 入场带弹性回弹（关 = 平滑收尾）
    #[serde(default = "default_true")]
    pub bounce: bool,
    /// fast | normal | slow
    #[serde(default = "default_speed")]
    pub speed: String,
    /// none | light | strong
    #[serde(default = "default_offset")]
    pub offset: String,
    /// 仪表盘统计卡依次浮现
    #[serde(default = "default_true")]
    pub stagger: bool,
    /// 仪表盘统计数字从 0 滚到真值
    #[serde(default = "default_true")]
    pub count_up: bool,
}

fn default_true() -> bool {
    true
}

fn default_speed() -> String {
    "normal".into()
}

fn default_offset() -> String {
    "strong".into()
}

impl Default for MotionPrefs {
    fn default() -> Self {
        Self {
            enabled: true,
            bounce: true,
            speed: default_speed(),
            offset: default_offset(),
            stagger: true,
            count_up: true,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Prefs {
    /// "dark" | "light"
    #[serde(default = "default_mode")]
    pub mode: String,
    #[serde(default)]
    pub sidebar_collapsed: bool,
    #[serde(default)]
    pub window: Option<WindowRect>,
    /// 主题预设：paper / blue / emerald / violet / amber / rose / custom（对齐原版 PresetKey）
    #[serde(default = "default_preset")]
    pub theme_preset: String,
    /// 自定义色板（深 / 浅各一套；「外观 → 自定义」编辑的就是这两份）
    #[serde(default)]
    pub custom_dark: ThemeColors,
    /// 区域覆盖（header/sider/footer/content/card × bg/text/textSub，跨预设保留）
    #[serde(default)]
    pub regions: crate::theme_colors::RegionSet,
    #[serde(default = "default_custom_light")]
    pub custom_light: ThemeColors,
    #[serde(default)]
    pub wallpaper: WallpaperPrefs,
    #[serde(default)]
    pub motion: MotionPrefs,
}

fn default_preset() -> String {
    "paper".into()
}

fn default_custom_light() -> ThemeColors {
    ThemeColors::preset("paper", false)
}

fn default_mode() -> String {
    "dark".into()
}

impl Default for Prefs {
    fn default() -> Self {
        Self {
            mode: default_mode(),
            sidebar_collapsed: false,
            window: None,
            theme_preset: default_preset(),
            custom_dark: ThemeColors::default(),
            custom_light: default_custom_light(),
            regions: crate::theme_colors::RegionSet::default(),
            wallpaper: WallpaperPrefs::default(),
            motion: MotionPrefs::default(),
        }
    }
}

impl Prefs {
    /// 偏好文件：`<配置目录>/byte-pass-ui.json`；`dir` 为 None 时只在内存里保持。
    pub fn path_in(dir: Option<&Path>) -> Option<PathBuf> {
        dir.map(|d| d.join("byte-pass-ui.json"))
    }

    pub fn load(path: Option<&Path>) -> Self {
        path.and_then(|p| std::fs::read_to_string(p).ok())
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn save(&self, path: Option<&Path>) {
        if let Some(p) = path {
            if let Ok(s) = serde_json::to_string_pretty(self) {
                let _ = std::fs::write(p, s);
            }
        }
    }

    /// 解析明暗："auto" 跟随系统，其余按显式值
    pub fn mode(&self) -> Mode {
        match self.mode.as_str() {
            "light" => Mode::Light,
            "dark" => Mode::Dark,
            _ => {
                if crate::win32::system_is_dark() {
                    Mode::Dark
                } else {
                    Mode::Light
                }
            }
        }
    }
}
