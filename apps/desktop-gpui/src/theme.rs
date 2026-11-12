//! theme —— 全局字体与主题注入。
//!
//! 所有颜色取自 [`crate::style::Palette`]（纸墨预设，明暗两套），同步写入两处：
//! - gpui-component 的 `Theme`（Label / Input / Markdown / 滚动条 / 弹层等组件读取）；
//! - 本应用的运行时调色板（`cx.palette()`，手绘控件读取）。
//! 中文渲染是本项目的风险闸门：Windows 上 GPUI 用 DirectWrite 排版、灰度抗锯齿，
//! 默认 UI 字体须覆盖 CJK 字形。

use gpui_kit::component::{Theme, ThemeMode};
use gpui_kit::*;

use crate::prefs::Prefs;
use crate::style::{self, Mode, Palette};
use crate::theme_colors::{self as tc, ThemeColors};

/// 当前该用的调色板：自定义预设取深 / 浅自定义色板，其余预设按 key 现算（纸墨 == 内置默认）。
pub fn palette_for(prefs: &Prefs) -> Palette {
    let dark = prefs.mode() == Mode::Dark;
    let colors = if prefs.theme_preset == tc::CUSTOM {
        if dark { prefs.custom_dark.clone() } else { prefs.custom_light.clone() }
    } else {
        ThemeColors::preset(&prefs.theme_preset, dark)
    };
    let mut p = Palette::from_colors(&colors, dark);
    // 区域覆盖（跨预设）：空串 = 不覆盖；card 面板底同时落到 bg_elevated（卡片常用底）
    {
        let regs = &prefs.regions;
        let variant = if dark { &regs.dark } else { &regs.light };
        for (key, o) in variant.iter() {
            let bgc = tc::parse_color(&o.bg);
            let txc = tc::parse_color(&o.text);
            let subc = tc::parse_color(&o.text_sub);
            if key == "card" {
                if let Some(c) = bgc { p.card_bg = c; p.bg_elevated = c; }
                if let Some(c) = txc { p.card_text = c; }
                if let Some(c) = subc { p.card_sub = c; }
                continue;
            }
            let (bg, tx, sub) = match key.as_str() {
                "header" => (&mut p.header_bg, &mut p.header_text, &mut p.header_sub),
                "sider" => (&mut p.sider_bg, &mut p.sider_text, &mut p.sider_sub),
                "footer" => (&mut p.footer_bg, &mut p.footer_text, &mut p.footer_sub),
                "content" => (&mut p.content_bg, &mut p.content_text, &mut p.content_sub),
                _ => continue,
            };
            if let Some(c) = bgc { *bg = c; }
            if let Some(c) = txc { *tx = c; }
            if let Some(c) = subc { *sub = c; }
        }
    }
    // 壁纸态（原版 derivation.css：--bg-* = color-mix(--bg-*-orig, transparent var(--wp-panel-alpha))）：
    // 四个基础底色按「面板透明度」半透明，用到它们的容器自动透出垫在最底的壁纸层，不用逐个改
    if prefs.wallpaper.on() {
        let keep = 1. - prefs.wallpaper.panel_alpha.clamp(0., 0.7);
        for c in [&mut p.bg_base, &mut p.bg_surface, &mut p.bg_input, &mut p.bg_elevated] {
            *c = c.opacity(c.a * keep);
        }
        p.wallpaper = true;
    }
    p
}

/// 整包注入主题；随后 `cx.refresh()` 让所有视图重绘。
pub fn apply(cx: &mut App, p: &Palette) {
    // Theme 默认 Light：必须先切到目标模式，Label 等组件强制取 theme().foreground，
    // 否则暗色界面上会出现「深字配深底」。
    Theme::change(
        if p.dark { ThemeMode::Dark } else { ThemeMode::Light },
        None,
        cx,
    );
    style::set_palette(cx, *p);
    Theme::update(cx, |theme| {
        // 原版：body 14px，"Inter","PingFang SC","Microsoft YaHei"
        theme.font_family = ui_font().into();
        theme.mono_font_family = style::MONO.into();
        theme.font_size = px(14.);
        theme.mono_font_size = px(13.);

        let white = hsla(0., 0., 1., 1.);
        theme.foreground = p.text_primary;
        theme.muted_foreground = p.text_secondary;
        theme.muted = p.bg_elevated;
        theme.accent = p.bg_elevated;
        theme.accent_foreground = p.text_primary;
        // 组件库根面的底：保持不透明（壁纸层画在它上面；窗口清屏色是透明的，根面不能也半透明）
        theme.background = p.solid.base;
        theme.border = p.border_base;
        theme.primary = p.primary;
        theme.primary_hover = p.primary_hover;
        theme.primary_active = p.primary_active;
        theme.primary_foreground = p.on_primary;
        theme.secondary = p.bg_input;
        theme.secondary_hover = p.bg_elevated;
        theme.secondary_active = p.bg_elevated;
        theme.secondary_foreground = p.text_primary;
        theme.input = p.bg_input;
        theme.ring = p.primary_bg;
        theme.caret = p.primary;
        theme.selection = p.primary_bg;
        theme.danger = p.danger;
        theme.danger_foreground = white;
        theme.success = p.success;
        theme.success_foreground = white;
        theme.warning = p.warning;
        theme.warning_foreground = white;
        theme.info = p.info;
        theme.info_foreground = white;
        // 滚动条（global.css）：轨道透明、滑块 border-base 4px 圆角、悬停变主色
        theme.scrollbar = hsla(0., 0., 0., 0.);
        theme.scrollbar_thumb = p.border_base.opacity(0.9);
        theme.scrollbar_thumb_hover = p.primary;
        theme.popover = p.bg_elevated;
        theme.popover_foreground = p.text_primary;
        theme.list_hover = p.bg_elevated;
        theme.list_active = p.primary_bg;
        theme.list_active_border = p.primary;
        theme.list_even = p.bg_surface;
        theme.list_head = p.bg_elevated;
        theme.link = p.primary;
        theme.link_hover = p.primary_hover;
        theme.link_active = p.primary_active;
        // antd Modal 遮罩 rgba(0,0,0,0.45)
        theme.overlay = hsla(0., 0., 0., 0.45);
        // antd Drawer 通到窗口顶边（默认给系统标题栏留位，本应用自绘标题区不需要）
        theme.sheet.margin_top = px(0.);
        theme.title_bar = p.bg_surface;
        theme.title_bar_border = p.border_light;
        theme.switch = p.bg_elevated;
        theme.switch_thumb = white;
        theme.slider_bar = p.primary;
        theme.slider_thumb = p.primary;
        theme.progress_bar = p.primary;
        theme.skeleton = p.bg_elevated;
        theme.table = p.bg_surface;
        theme.table_head = p.bg_elevated;
        theme.table_head_foreground = p.text_secondary;
        theme.table_hover = p.bg_elevated;
        theme.table_even = p.bg_surface;
        theme.table_row_border = p.border_light;
        theme.table_active = p.primary_bg;
        theme.table_active_border = p.primary;
        theme.tab = hsla(0., 0., 0., 0.);
        theme.tab_active = p.bg_surface;
        theme.tab_active_foreground = p.primary;
        theme.tab_bar = p.bg_elevated;
        theme.tab_foreground = p.text_secondary;
        theme.tab_bar_segmented = p.bg_elevated;
        theme.sidebar = p.bg_surface;
        theme.sidebar_foreground = p.text_primary;
        theme.sidebar_accent = p.nav_active();
        theme.sidebar_accent_foreground = p.text_primary;
        theme.sidebar_border = p.border_light;
        theme.sidebar_primary = p.primary;
        theme.sidebar_primary_foreground = p.on_primary;
    });
}

#[cfg(target_os = "windows")]
pub fn ui_font() -> &'static str {
    // 覆盖拉丁 + CJK，Win10/11 自带
    "Microsoft YaHei"
}

#[cfg(target_os = "macos")]
pub fn ui_font() -> &'static str {
    "PingFang SC"
}

#[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
pub fn ui_font() -> &'static str {
    "Noto Sans CJK SC"
}
