//! style —— 与 Vue 版逐字对齐的设计 token。
//!
//! 色值来源：`apps/desktop/src/themes/presets.ts`（PAPER_NEUTRAL + PRESETS.paper +
//! SUPPLEMENT，默认「纸墨」预设）、`derivation.css`（面板阴影 / 导航层次 / 主色三态）、
//! `global.css`（布局尺寸 / 间距 / 圆角）。
//! 颜色一律运行时取 [`palette`]（随明暗切换实时生效），不使用编译期常量。

use gpui_kit::component::label::Label;
use gpui_kit::*;

use crate::theme_colors::{ThemeColors, parse_color};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Dark,
    Light,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Success,
    Warning,
    Danger,
    Info,
}

/// 不透明的底色原值（--bg-*-orig）。壁纸态下 [`Palette`] 的四个 bg_* 按「面板透明度」半透明，
/// 这里留原值给窗口底（下面垫着壁纸层）和组件库的主题底
#[derive(Clone, Copy, Debug)]
pub struct SolidBgs {
    pub base: Hsla,
    pub surface: Hsla,
    pub input: Hsla,
    pub elevated: Hsla,
}

/// 一整套语义色（Hsla，可直接喂给 `.bg()/.text_color()/.border_color()`）
#[derive(Clone, Copy, Debug)]
pub struct Palette {
    pub dark: bool,
    // ===== 基础层 =====
    /// 不透明原值；没有壁纸时与下面四个相同
    pub solid: SolidBgs,
    /// 壁纸态：面板底色半透明，阴影隐藏（GPUI 的阴影画在整块盒子下面，会从半透明底里透出来；
    /// 见 [`crate::theme::palette_for`]）
    pub wallpaper: bool,
    /// 画布 / 内容区（--bg-base，内容面板默认回指它）
    pub bg_base: Hsla,
    /// 面板 / 卡片（--bg-surface，同时是 header/sider/card 的默认底）
    pub bg_surface: Hsla,
    /// 输入框 / 次级底（--bg-input）
    pub bg_input: Hsla,
    /// 浮层 / hover（--bg-elevated）
    pub bg_elevated: Hsla,
    pub text_primary: Hsla,
    pub text_secondary: Hsla,
    pub text_tertiary: Hsla,
    pub text_disabled: Hsla,
    pub border_base: Hsla,
    pub border_light: Hsla,
    // ===== 主色 =====
    pub primary: Hsla,
    /// 主色实底上的文字（亮主色压墨字，暗主色压白字）
    pub on_primary: Hsla,
    /// primary @15%
    pub primary_bg: Hsla,
    /// primary @40%
    pub primary_border: Hsla,
    pub primary_hover: Hsla,
    pub primary_active: Hsla,
    /// 通用 hover（dark = 白@5%，light = 墨@4%）
    pub hover: Hsla,
    // ===== 状态色（SUPPLEMENT）=====
    pub success: Hsla,
    pub warning: Hsla,
    pub danger: Hsla,
    pub info: Hsla,
    pub success_bg: Hsla,
    pub warning_bg: Hsla,
    pub danger_bg: Hsla,
    pub info_bg: Hsla,
    /// 输入框占位符（antd colorTextPlaceholder）
    pub placeholder: Hsla,
    // ===== 区域覆盖（header/sider/footer/content/card × bg/text/sub；默认回指主题）=====
    pub header_bg: Hsla, pub header_text: Hsla, pub header_sub: Hsla,
    pub sider_bg: Hsla, pub sider_text: Hsla, pub sider_sub: Hsla,
    pub footer_bg: Hsla, pub footer_text: Hsla, pub footer_sub: Hsla,
    pub content_bg: Hsla, pub content_text: Hsla, pub content_sub: Hsla,
    pub card_bg: Hsla, pub card_text: Hsla, pub card_sub: Hsla,
}

fn hx(v: u32) -> Hsla {
    rgb(v).into()
}

fn hxa(v: u32) -> Hsla {
    rgba(v).into()
}

impl Palette {
    pub fn of(mode: Mode) -> Self {
        match mode {
            Mode::Dark => Self::dark(),
            Mode::Light => Self::light(),
        }
    }

    pub fn dark() -> Self {
        Self {
            dark: true,
            solid: SolidBgs { base: hx(0x191a1c), surface: hx(0x232527), input: hx(0x2d2f31), elevated: hx(0x282a2c) },
            wallpaper: false,
            bg_base: hx(0x191a1c),
            bg_surface: hx(0x232527),
            bg_input: hx(0x2d2f31),
            bg_elevated: hx(0x282a2c),
            text_primary: hx(0xececee),
            text_secondary: hx(0xa3a6aa),
            text_tertiary: hx(0x74777c),
            text_disabled: hx(0x475569),
            border_base: hx(0x3a3c3f),
            border_light: hx(0x2d2f31),
            primary: hx(0xf2f2f0),
            on_primary: hx(0x1b1c1f),
            primary_bg: hxa(0xf2f2f026),
            primary_border: hxa(0xf2f2f066),
            primary_hover: hx(0xf4f4f2),
            primary_active: hx(0xd5d5d3),
            hover: hxa(0xffffff0d),
            success: hx(0x22c55e),
            warning: hx(0xf59e0b),
            danger: hx(0xef4444),
            info: hx(0x06b6d4),
            success_bg: hxa(0x22c55e24),
            warning_bg: hxa(0xf59e0b24),
            danger_bg: hxa(0xef444424),
            info_bg: hxa(0x06b6d424),
            placeholder: hsla(0., 0., 1., 0.25),
            header_bg: hsla(0., 0., 0., 0.),
            header_text: hsla(0., 0., 0., 0.),
            header_sub: hsla(0., 0., 0., 0.),
            sider_bg: hsla(0., 0., 0., 0.),
            sider_text: hsla(0., 0., 0., 0.),
            sider_sub: hsla(0., 0., 0., 0.),
            footer_bg: hsla(0., 0., 0., 0.),
            footer_text: hsla(0., 0., 0., 0.),
            footer_sub: hsla(0., 0., 0., 0.),
            content_bg: hsla(0., 0., 0., 0.),
            content_text: hsla(0., 0., 0., 0.),
            content_sub: hsla(0., 0., 0., 0.),
            card_bg: hsla(0., 0., 0., 0.),
            card_text: hsla(0., 0., 0., 0.),
            card_sub: hsla(0., 0., 0., 0.),
        }
        .with_region_defaults()
    }

    pub fn light() -> Self {
        Self {
            dark: false,
            solid: SolidBgs { base: hx(0xf1f1ee), surface: hx(0xffffff), input: hx(0xf3f3f1), elevated: hx(0xf8f8f7) },
            wallpaper: false,
            bg_base: hx(0xf1f1ee),
            bg_surface: hx(0xffffff),
            bg_input: hx(0xf3f3f1),
            bg_elevated: hx(0xf8f8f7),
            text_primary: hx(0x1c1d21),
            text_secondary: hx(0x5c6167),
            text_tertiary: hx(0x97999d),
            text_disabled: hx(0xcbd5e1),
            border_base: hx(0xdcdcd9),
            border_light: hx(0xe9e9e7),
            primary: hx(0x1b1c1f),
            on_primary: hx(0xffffff),
            primary_bg: hxa(0x1b1c1f26),
            primary_border: hxa(0x1b1c1f66),
            primary_hover: hx(0x36373a),
            primary_active: hx(0x18191b),
            hover: hxa(0x0f172a0a),
            success: hx(0x16a34a),
            warning: hx(0xd97706),
            danger: hx(0xdc2626),
            info: hx(0x0891b2),
            success_bg: hxa(0x16a34a1a),
            warning_bg: hxa(0xd977061a),
            danger_bg: hxa(0xdc26261a),
            info_bg: hxa(0x0891b21a),
            placeholder: hsla(0., 0., 0., 0.25),
            header_bg: hsla(0., 0., 0., 0.),
            header_text: hsla(0., 0., 0., 0.),
            header_sub: hsla(0., 0., 0., 0.),
            sider_bg: hsla(0., 0., 0., 0.),
            sider_text: hsla(0., 0., 0., 0.),
            sider_sub: hsla(0., 0., 0., 0.),
            footer_bg: hsla(0., 0., 0., 0.),
            footer_text: hsla(0., 0., 0., 0.),
            footer_sub: hsla(0., 0., 0., 0.),
            content_bg: hsla(0., 0., 0., 0.),
            content_text: hsla(0., 0., 0., 0.),
            content_sub: hsla(0., 0., 0., 0.),
            card_bg: hsla(0., 0., 0., 0.),
            card_text: hsla(0., 0., 0., 0.),
            card_sub: hsla(0., 0., 0., 0.),
        }
        .with_region_defaults()
    }

    /// 由一份完整色值表 + 明暗派生调色板（预设 / 自定义共用；纸墨预设下与
    /// [`Palette::dark`] / [`Palette::light`] 逐项相等）。解析不了的色值回落到纸墨的同名字段，
    /// 自定义主题里写了非法颜色时界面仍然可读。
    pub fn from_colors(c: &ThemeColors, dark: bool) -> Self {
        let base = if dark { Self::dark() } else { Self::light() };
        let col = |s: &str, fallback: Hsla| parse_color(s).unwrap_or(fallback);
        let primary = col(&c.primary, base.primary);
        // 主色实底上的文字：亮主色（纸墨深色的纸白 / 琥珀深色）压墨字，其余压白字（token.ts isLightPrimary）
        let rgb: Rgba = primary.into();
        let on_primary = if 0.2126 * rgb.r + 0.7152 * rgb.g + 0.0722 * rgb.b > 0.7 {
            hx(0x1b1c1f)
        } else {
            hsla(0., 0., 1., 1.)
        };
        let (bg_base, bg_surface, bg_input, bg_elevated) =
            (col(&c.bg_base, base.bg_base), col(&c.bg_surface, base.bg_surface), col(&c.bg_input, base.bg_input), col(&c.bg_elevated, base.bg_elevated));
        Self {
            dark,
            solid: SolidBgs { base: bg_base, surface: bg_surface, input: bg_input, elevated: bg_elevated },
            wallpaper: false,
            bg_base,
            bg_surface,
            bg_input,
            bg_elevated,
            text_primary: col(&c.text_primary, base.text_primary),
            text_secondary: col(&c.text_secondary, base.text_secondary),
            text_tertiary: col(&c.text_tertiary, base.text_tertiary),
            text_disabled: col(&c.text_disabled, base.text_disabled),
            border_base: col(&c.border_base, base.border_base),
            border_light: col(&c.border_light, base.border_light),
            primary,
            on_primary,
            primary_bg: parse_color(&c.primary_bg).unwrap_or(primary.opacity(0.15)),
            primary_border: parse_color(&c.primary_border).unwrap_or(primary.opacity(0.4)),
            primary_hover: col(&c.primary_hover, base.primary_hover),
            primary_active: col(&c.primary_active, base.primary_active),
            hover: col(&c.color_hover, base.hover),
            success: col(&c.success, base.success),
            warning: col(&c.warning, base.warning),
            danger: col(&c.danger, base.danger),
            info: col(&c.info, base.info),
            success_bg: col(&c.success_bg, base.success_bg),
            warning_bg: col(&c.warning_bg, base.warning_bg),
            danger_bg: col(&c.danger_bg, base.danger_bg),
            info_bg: col(&c.info_bg, base.info_bg),
            placeholder: base.placeholder,
            header_bg: hsla(0., 0., 0., 0.),
            header_text: hsla(0., 0., 0., 0.),
            header_sub: hsla(0., 0., 0., 0.),
            sider_bg: hsla(0., 0., 0., 0.),
            sider_text: hsla(0., 0., 0., 0.),
            sider_sub: hsla(0., 0., 0., 0.),
            footer_bg: hsla(0., 0., 0., 0.),
            footer_text: hsla(0., 0., 0., 0.),
            footer_sub: hsla(0., 0., 0., 0.),
            content_bg: hsla(0., 0., 0., 0.),
            content_text: hsla(0., 0., 0., 0.),
            content_sub: hsla(0., 0., 0., 0.),
            card_bg: hsla(0., 0., 0., 0.),
            card_text: hsla(0., 0., 0., 0.),
            card_sub: hsla(0., 0., 0., 0.),
            ..base
        }
        .with_region_defaults()
    }

    pub fn mode(&self) -> Mode {
        if self.dark { Mode::Dark } else { Mode::Light }
    }

    pub fn status(&self, s: Status) -> Hsla {
        match s {
            Status::Success => self.success,
            Status::Warning => self.warning,
            Status::Danger => self.danger,
            Status::Info => self.info,
        }
    }

    pub fn status_bg(&self, s: Status) -> Hsla {
        match s {
            Status::Success => self.success_bg,
            Status::Warning => self.warning_bg,
            Status::Danger => self.danger_bg,
            Status::Info => self.info_bg,
        }
    }

    /// 区域默认值：header/sider/footer/card 回 surface，content 回 base
    pub fn with_region_defaults(mut self) -> Self {
        self.header_bg = self.bg_surface;
        self.header_text = self.text_primary;
        self.header_sub = self.text_secondary;
        self.sider_bg = self.bg_surface;
        self.sider_text = self.text_primary;
        self.sider_sub = self.text_secondary;
        self.footer_bg = self.bg_surface;
        self.footer_text = self.text_tertiary;
        self.footer_sub = self.text_tertiary;
        self.content_bg = self.bg_base;
        self.content_text = self.text_primary;
        self.content_sub = self.text_secondary;
        self.card_bg = self.bg_surface;
        self.card_text = self.text_primary;
        self.card_sub = self.text_secondary;
        self
    }

    /// 导航悬浮（--color-nav-hover）
    pub fn nav_hover(&self) -> Hsla {
        if self.dark { hxa(0xffffff0d) } else { self.text_primary.opacity(0.05) }
    }

    /// 导航选中（--color-nav-active）
    pub fn nav_active(&self) -> Hsla {
        if self.dark { hxa(0xffffff17) } else { self.text_primary.opacity(0.09) }
    }

    /// 悬浮面板阴影（--shadow-panel）：接触阴影 + 负 spread 大柔光。
    /// 壁纸态不画：面板底是半透明的，阴影会从底下透出来（CSS 的外阴影只画在盒子外面，这里只能省掉）
    pub fn shadow_panel(&self) -> Vec<BoxShadow> {
        if self.wallpaper {
            return Vec::new();
        }
        if self.dark {
            vec![
                BoxShadow::new(px(0.), px(1.), hsla(0., 0., 0., 0.4)).blur_radius(px(1.)),
                BoxShadow::new(px(0.), px(10.), hsla(0., 0., 0., 0.55))
                    .blur_radius(px(14.))
                    .spread_radius(px(-16.)),
            ]
        } else {
            let ink = hx(0x1c1d21);
            vec![
                BoxShadow::new(px(0.), px(1.), ink.opacity(0.03)).blur_radius(px(1.)),
                BoxShadow::new(px(0.), px(10.), ink.opacity(0.08))
                    .blur_radius(px(12.))
                    .spread_radius(px(-16.)),
            ]
        }
    }

    /// 下拉 / 弹层阴影（--shadow-md）；壁纸态同 [`Self::shadow_panel`] 不画
    pub fn shadow_md(&self) -> Vec<BoxShadow> {
        if self.wallpaper {
            return Vec::new();
        }
        if self.dark {
            vec![BoxShadow::new(px(0.), px(8.), hsla(0., 0., 0., 0.4)).blur_radius(px(12.))]
        } else {
            vec![BoxShadow::new(px(0.), px(4.), hx(0x0f172a).opacity(0.08)).blur_radius(px(6.))]
        }
    }
}

// ===== 度量（global.css）=====
pub const NAVBAR_H: f32 = 45.;
pub const STATUSBAR_H: f32 = 48.;
pub const SIDEBAR_W: f32 = 60.;
pub const SIDEBAR_W_EXPANDED: f32 = 200.;
/// 悬浮面板圆角（--radius-panel）
pub const RAD_PANEL: f32 = 14.;
pub const RAD_XS: f32 = 3.; // 徽标 / 窗口按钮
pub const RAD_SM: f32 = 4.; // pills / 题号格
pub const RAD_MD: f32 = 6.; // 选项 / 按钮 / 面板
pub const RAD_LG: f32 = 8.; // 导航项 / 卡片

/// 等宽字体（计数器 / 分数 / 计时器），对应原版 JetBrains Mono
pub const MONO: &str = "Consolas";

// ===== 运行时调色板 =====

struct PaletteGlobal(Palette);

impl Global for PaletteGlobal {}

pub fn set_palette(cx: &mut App, p: Palette) {
    cx.set_global(PaletteGlobal(p));
}

pub trait PaletteExt {
    fn palette(&self) -> Palette;
}

impl PaletteExt for App {
    fn palette(&self) -> Palette {
        self.try_global::<PaletteGlobal>()
            .map(|g| g.0)
            .unwrap_or_else(Palette::dark)
    }
}

/// 12px 小节标签（原版 result-label / bd-label：600、弱化色、下边距由调用方给）
pub fn sec_label(p: &Palette, text: impl Into<SharedString>, id: impl Into<ElementId>) -> Label {
    Label::new(text)
        .id(id)
        .text_size(px(12.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(p.text_tertiary)
}

/// 通用题型 / 难度文案（api/types.ts 的 QuestionTypeLabel / DifficultyLabel）
pub fn type_label(t: i64) -> &'static str {
    match t {
        1 => "单选",
        2 => "多选",
        3 => "判断",
        4 => "填空",
        5 => "简答",
        _ => "未知",
    }
}

pub fn diff_label(d: i64) -> &'static str {
    match d {
        1 => "简单",
        2 => "普通",
        3 => "中等",
        4 => "困难",
        5 => "专家",
        _ => "-",
    }
}
