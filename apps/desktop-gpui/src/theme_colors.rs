//! theme_colors —— 可切换的配色（移植 `themes/presets.ts` 的派生规则）。
//!
//! 6 套内置预设（纸墨 / 经典蓝 / 翡翠绿 / 紫罗兰 / 琥珀橙 / 玫瑰红），深 / 浅各一份
//! [`ThemeColors`]：25 个色值字符串。预览卡片和运行时调色板
//! （[`Palette::from_colors`](crate::style::Palette::from_colors)）都从这里取色。
//!
//! - 纸墨 / 经典蓝用手工精调的中性色板；其余预设只定「主色 + 页面底色」，由 [`derive_base_layer`] 派生；
//! - 状态色 / 禁用文字按明暗固定补充，不参与预设色调（按钮 / 标签始终可辨）；
//! - 主色淡底（15%）/ 描边（40%）/ 悬停 / 按下由主色派生。

use gpui_kit::{Hsla, rgb};
use serde::{Deserialize, Serialize};

/// 单明暗态的完整色值表（对齐 themes/types.ts 的 ThemeColors）。
/// JSON 键为 camelCase，与原版主题文件互通；字段名（snake_case）即编辑器里的 token key。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ThemeColors {
    // ===== 基础层 =====
    pub primary: String,
    /// primary @ 15%
    pub primary_bg: String,
    /// 通用 hover（dark = 白@5%，light = 墨@4%）
    pub color_hover: String,
    pub bg_base: String,
    pub bg_surface: String,
    pub bg_input: String,
    pub bg_elevated: String,
    pub text_primary: String,
    pub text_secondary: String,
    pub text_tertiary: String,
    pub border_base: String,
    pub border_light: String,
    // ===== 扩展层 =====
    pub text_disabled: String,
    pub primary_hover: String,
    pub primary_active: String,
    /// primary @ 40%
    pub primary_border: String,
    pub success: String,
    pub warning: String,
    pub danger: String,
    pub info: String,
    pub success_bg: String,
    pub warning_bg: String,
    pub danger_bg: String,
    pub info_bg: String,
    /// CSS 阴影表达式（原生版不消费，只为与原版主题文件互通而保留）
    pub shadow_md: String,
}

impl Default for ThemeColors {
    fn default() -> Self {
        Self::preset("paper", true)
    }
}

macro_rules! token_fields {
    ($($name:ident),* $(,)?) => {
        /// 全部留空的色值表：派生的起点。`Default` 是纸墨深色，而纸墨自己也要走派生，
        /// 派生里若用 `..Default::default()` 会无限递归。
        pub fn empty() -> Self {
            Self { $($name: String::new()),* }
        }
    };
}

impl ThemeColors {
    token_fields!(
        primary, primary_bg, color_hover, bg_base, bg_surface, bg_input, bg_elevated, text_primary,
        text_secondary, text_tertiary, border_base, border_light, text_disabled, primary_hover,
        primary_active, primary_border, success, warning, danger, info, success_bg, warning_bg,
        danger_bg, info_bg, shadow_md,
    );

    /// 内置预设的完整色值表；未知 key 回落「纸墨」
    pub fn preset(key: &str, dark: bool) -> Self {
        let def = PRESETS.iter().find(|p| p.key == key).unwrap_or(&PRESETS[0]);
        let primary = def.primary[usize::from(dark)];
        let neutral: [&'static str; 8] = match def.key {
            "blue" => NEUTRAL_BLUE[usize::from(dark)],
            "paper" => NEUTRAL_PAPER[usize::from(dark)],
            _ => return Self::derived(def.bg_base[usize::from(dark)], dark, primary, &SUPPLEMENT[usize::from(dark)]),
        };
        let sup = &SUPPLEMENT[usize::from(dark)];
        let derived = Self::derived(def.bg_base[usize::from(dark)], dark, primary, sup);
        // 手工精调的中性色板覆盖派生值
        Self {
            bg_surface: neutral[0].into(),
            bg_input: neutral[1].into(),
            bg_elevated: neutral[2].into(),
            text_primary: neutral[3].into(),
            text_secondary: neutral[4].into(),
            text_tertiary: neutral[5].into(),
            border_base: neutral[6].into(),
            border_light: neutral[7].into(),
            ..derived
        }
    }

}

// ===== 预设定义 =====

/// 一套内置预设：`[浅, 深]`
pub struct PresetDef {
    pub key: &'static str,
    pub label: &'static str,
    pub primary: [&'static str; 2],
    pub bg_base: [&'static str; 2],
}

/// 6 套预设（PRESET_LIST 顺序；纸墨为默认）
pub const PRESETS: [PresetDef; 6] = [
    PresetDef { key: "paper", label: "纸墨", primary: ["#1b1c1f", "#f2f2f0"], bg_base: ["#f1f1ee", "#191a1c"] },
    PresetDef { key: "blue", label: "经典蓝", primary: ["#2563eb", "#60a5fa"], bg_base: ["#f8fafc", "#0f172a"] },
    PresetDef { key: "emerald", label: "翡翠绿", primary: ["#059669", "#34d399"], bg_base: ["#f1f6f3", "#0a1612"] },
    PresetDef { key: "violet", label: "紫罗兰", primary: ["#7c3aed", "#a78bfa"], bg_base: ["#f5f2f8", "#140f1d"] },
    PresetDef { key: "amber", label: "琥珀橙", primary: ["#d97706", "#fbbf24"], bg_base: ["#faf6f0", "#1a140a"] },
    PresetDef { key: "rose", label: "玫瑰红", primary: ["#e11d48", "#fb7185"], bg_base: ["#f8f2f4", "#1a0d11"] },
];

/// 经典蓝的精调 slate 中性色（[浅, 深]）：容器底 / 输入框 / 浮层 / 主文字 / 次文字 / 弱文字 / 主边框 / 弱边框
const NEUTRAL_BLUE: [[&str; 8]; 2] = [
    ["#ffffff", "#f1f5f9", "#f1f5f9", "#0f172a", "#475569", "#94a3b8", "#cbd5e1", "#e2e8f0"],
    ["#1e293b", "#334155", "#273449", "#f1f5f9", "#94a3b8", "#64748b", "#334155", "#243049"],
];

/// 纸墨的精调中性色（暖灰画布 + 白纸 + 墨色字）
const NEUTRAL_PAPER: [[&str; 8]; 2] = [
    ["#ffffff", "#f3f3f1", "#f8f8f7", "#1c1d21", "#5c6167", "#97999d", "#dcdcd9", "#e9e9e7"],
    ["#232527", "#2d2f31", "#282a2c", "#ececee", "#a3a6aa", "#74777c", "#3a3c3f", "#2d2f31"],
];

/// 扩展层固定补充（[浅, 深]）：禁用文字 + 状态色 + 状态色淡底 + 阴影
struct Supplement {
    text_disabled: &'static str,
    success: (&'static str, &'static str),
    warning: (&'static str, &'static str),
    danger: (&'static str, &'static str),
    info: (&'static str, &'static str),
    shadow_md: &'static str,
}

const SUPPLEMENT: [Supplement; 2] = [
    Supplement {
        text_disabled: "#cbd5e1",
        success: ("#16a34a", "rgba(22,163,74,0.10)"),
        warning: ("#d97706", "rgba(217,119,6,0.10)"),
        danger: ("#dc2626", "rgba(220,38,38,0.10)"),
        info: ("#0891b2", "rgba(8,145,178,0.10)"),
        shadow_md: "0 4px 12px rgba(15,23,42,0.08)",
    },
    Supplement {
        text_disabled: "#475569",
        success: ("#22c55e", "rgba(34,197,94,0.14)"),
        warning: ("#f59e0b", "rgba(245,158,11,0.14)"),
        danger: ("#ef4444", "rgba(239,68,68,0.14)"),
        info: ("#06b6d4", "rgba(6,182,212,0.14)"),
        shadow_md: "0 8px 24px rgba(0,0,0,0.4)",
    },
];

// ===== 色彩运算（逐字对齐 presets.ts）=====

/// hex → [r, g, b]（支持 #rgb）；非法兜底蓝
pub fn hex_to_rgb(hex: &str) -> [f32; 3] {
    let mut h = hex.replace('#', "").trim().to_string();
    if h.len() == 3 {
        h = h.chars().flat_map(|c| [c, c]).collect();
    }
    match u32::from_str_radix(&h, 16).ok().filter(|_| h.len() == 6) {
        Some(n) => [((n >> 16) & 255) as f32, ((n >> 8) & 255) as f32, (n & 255) as f32],
        None => [96., 165., 250.],
    }
}

/// hex 向白 / 黑混合 pct（0~1），返回 #rrggbb
fn mix(hex: &str, white: bool, pct: f32) -> String {
    let [r, g, b] = hex_to_rgb(hex);
    let t = if white { 255. } else { 0. };
    let part = |n: f32| format!("{:02x}", (n + (t - n) * pct).round() as u8);
    format!("#{}{}{}", part(r), part(g), part(b))
}

/// primary @ 15% alpha
pub fn derive_primary_bg(primary: &str) -> String {
    let [r, g, b] = hex_to_rgb(primary);
    format!("rgba({}, {}, {}, 0.15)", r as i32, g as i32, b as i32)
}

/// primary @ 40% alpha
pub fn derive_primary_border(primary: &str) -> String {
    let [r, g, b] = hex_to_rgb(primary);
    format!("rgba({}, {}, {}, 0.4)", r as i32, g as i32, b as i32)
}

/// 通用 hover：dark = 白@5%，light = 墨@4%
pub fn derive_hover(dark: bool) -> String {
    if dark { "rgba(255, 255, 255, 0.05)".into() } else { "rgba(15, 23, 42, 0.04)".into() }
}

/// 主色悬停 / 按下：悬停向白 12%（更亮），按下向黑 12%（更深）
pub fn derive_primary_states(primary: &str) -> (String, String) {
    (mix(primary, true, 0.12), mix(primary, false, 0.12))
}

/// 由「页面底色 + 明暗」派生基础层（容器 / 输入框 / 浮层向白或黑渐变，文字保持中性 slate）
pub fn derive_base_layer(base: &str, dark: bool, primary: &str) -> ThemeColors {
    let (surface, input, elevated, border, border_light, t1, t2, t3) = if dark {
        (mix(base, true, 0.05), mix(base, true, 0.08), mix(base, true, 0.12), mix(base, true, 0.22), mix(base, true, 0.12), "#f1f5f9", "#94a3b8", "#64748b")
    } else {
        (mix(base, false, 0.03), mix(base, false, 0.05), mix(base, false, 0.06), mix(base, false, 0.18), mix(base, false, 0.08), "#0f172a", "#475569", "#94a3b8")
    };
    ThemeColors {
        primary_bg: derive_primary_bg(primary),
        color_hover: derive_hover(dark),
        bg_base: base.into(),
        bg_surface: surface,
        bg_input: input,
        bg_elevated: elevated,
        text_primary: t1.into(),
        text_secondary: t2.into(),
        text_tertiary: t3.into(),
        border_base: border,
        border_light: border_light,
        ..ThemeColors::empty()
    }
}

impl ThemeColors {
    /// 预设组装：基础派生 + 扩展补充 + 主色三态（buildPresetColors）
    fn derived(base: &str, dark: bool, primary: &str, sup: &Supplement) -> Self {
        let layer = derive_base_layer(base, dark, primary);
        let (hover, active) = derive_primary_states(primary);
        Self {
            primary: primary.into(),
            primary_border: derive_primary_border(primary),
            text_disabled: sup.text_disabled.into(),
            primary_hover: hover,
            primary_active: active,
            success: sup.success.0.into(),
            warning: sup.warning.0.into(),
            danger: sup.danger.0.into(),
            info: sup.info.0.into(),
            success_bg: sup.success.1.into(),
            warning_bg: sup.warning.1.into(),
            danger_bg: sup.danger.1.into(),
            info_bg: sup.info.1.into(),
            shadow_md: sup.shadow_md.into(),
            ..layer
        }
    }
}

// ===== 颜色字符串 ↔ Hsla =====

/// "#rgb" / "#rrggbb" / "rgb(r,g,b)" / "rgba(r,g,b,a)" → Hsla；无法识别返回 None
pub fn parse_color(s: &str) -> Option<Hsla> {
    let s = s.trim();
    if let Some(h) = s.strip_prefix('#') {
        return match h.len() {
            6 => u32::from_str_radix(h, 16).ok().map(|n| rgb(n).into()),
            3 => u32::from_str_radix(&h.chars().flat_map(|c| [c, c]).collect::<String>(), 16).ok().map(|n| rgb(n).into()),
            _ => None,
        };
    }
    let rest = s.strip_prefix("rgba").or_else(|| s.strip_prefix("rgb"))?;
    let rest = rest.strip_prefix('(')?.strip_suffix(')')?;
    let mut it = rest.split(',').map(|v| v.trim().parse::<f32>().ok());
    let (r, g, b) = (it.next()??, it.next()??, it.next()??);
    let packed = ((r.round() as u32) << 16) | ((g.round() as u32) << 8) | b.round() as u32;
    let mut c: Hsla = rgb(packed).into();
    c.a = it.next().flatten().unwrap_or(1.).clamp(0., 1.);
    Some(c)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paper_preset_matches_hand_tuned_values() {
        let d = ThemeColors::preset("paper", true);
        assert_eq!(d.primary, "#f2f2f0");
        assert_eq!(d.primary_hover, "#f4f4f2");
        assert_eq!(d.primary_active, "#d5d5d3");
        assert_eq!(d.bg_surface, "#232527");
        let l = ThemeColors::preset("paper", false);
        assert_eq!(l.primary_hover, "#36373a");
        assert_eq!(l.primary_active, "#18191b");
        assert_eq!(l.border_light, "#e9e9e7");
    }

    #[test]
    fn parse_colors() {
        assert!(parse_color("#1e293b").is_some());
        assert!(parse_color("#abc").is_some());
        let c = parse_color("rgba(34,197,94,0.14)").unwrap();
        assert!((c.a - 0.14).abs() < 1e-4);
        assert!(parse_color("nonsense").is_none());
    }

    /// 纸墨预设必须和内置的 [`Palette::dark`] / [`Palette::light`] 对得上：它们是所有兜底值的来源
    #[test]
    fn paper_palette_matches_builtin_default() {
        use crate::style::Palette;
        macro_rules! fields {
            ($p:ident { $($name:ident),* $(,)? }) => { [$( (stringify!($name), $p.$name) ),*] };
        }
        let close = |a: Hsla, b: Hsla| {
            (a.h - b.h).abs() < 1e-3 && (a.s - b.s).abs() < 1e-3 && (a.l - b.l).abs() < 1e-3 && (a.a - b.a).abs() < 6e-3
        };
        for (dark, builtin) in [(true, Palette::dark()), (false, Palette::light())] {
            let derived = Palette::from_colors(&ThemeColors::preset("paper", dark), dark);
            let (d, b) = (fields!(derived { bg_base, bg_surface, bg_input, bg_elevated, text_primary, text_secondary, text_tertiary,
                text_disabled, border_base, border_light, primary, on_primary, primary_bg, primary_border, primary_hover,
                primary_active, hover, success, warning, danger, info, success_bg, warning_bg, danger_bg, info_bg, placeholder }), 
                fields!(builtin { bg_base, bg_surface, bg_input, bg_elevated, text_primary, text_secondary, text_tertiary,
                text_disabled, border_base, border_light, primary, on_primary, primary_bg, primary_border, primary_hover,
                primary_active, hover, success, warning, danger, info, success_bg, warning_bg, danger_bg, info_bg, placeholder }));
            for ((name, x), (_, y)) in d.iter().zip(b.iter()) {
                assert!(close(*x, *y), "{}.{name}: derived={x:?} builtin={y:?}", if dark { "dark" } else { "light" });
            }
        }
    }
}
