//! settings_common —— 设置分区共用版式与表单小件。

use gpui_kit::assets::IconName;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::style::*;
use crate::widgets::{icon, text};

/// 分区标题（18px / 600 / 主文字色）
pub fn pane_title(p: &Palette, s: &'static str) -> Div {
    text(s)
        .text_size(px(18.))
        .line_height(relative(1.4))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(p.text_primary)
}

/// 表单字段标签（13px / 500 / 次要文字色）
pub fn field_label(p: &Palette, s: impl Into<SharedString>) -> Div {
    text(s)
        .mb(px(6.))
        .text_size(px(13.))
        .line_height(relative(1.5))
        .font_weight(FontWeight::MEDIUM)
        .text_color(p.text_secondary)
}

/// 分区里的一节：上下 16px、底部细线（最后一节不带线）
pub fn section(p: &Palette, last: bool) -> Div {
    div()
        .flex()
        .flex_col()
        .w_full()
        .py(px(16.))
        .when(!last, |d| d.border_b_1().border_color(p.border_light))
}

/// 节标题：13px / 600 / 次要文字色，下边距 10
pub fn section_head(p: &Palette, s: impl Into<SharedString>) -> Div {
    text(s)
        .text_size(px(13.))
        .line_height(relative(1.5))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(p.text_secondary)
        .mb(px(10.))
}

/// 说明文字：12px 弱化色、行高 1.6
pub fn hint_text(p: &Palette, s: impl Into<SharedString>) -> Div {
    text(s)
        .text_size(px(12.))
        .line_height(relative(1.6))
        .text_color(p.text_tertiary)
}

/// 「左标题 + 说明 / 右控件」设置行
pub fn setting_row(
    p: &Palette,
    title: impl Into<SharedString>,
    desc: Option<SharedString>,
    control: impl IntoElement,
) -> Div {
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap_4()
        .child(
            div()
                .flex()
                .flex_col()
                .min_w_0()
                .child(
                    text(title)
                        .text_size(px(13.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(p.text_primary),
                )
                .when_some(desc, |d, s| {
                    d.child(
                        text(s)
                            .mt(px(3.))
                            .text_size(px(12.))
                            .line_height(relative(1.6))
                            .text_color(p.text_tertiary),
                    )
                }),
        )
        .child(control)
}

/// 带图标底的设置行（快捷键这类需要强视觉锚点的条目）
pub fn icon_setting_row(
    p: &Palette,
    icon_name: IconName,
    title: impl Into<SharedString>,
    desc: impl Into<SharedString>,
    control: impl IntoElement,
) -> Div {
    div()
        .flex()
        .items_center()
        .gap_3()
        .child(
            div()
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .size(px(34.))
                .rounded(px(RAD_MD))
                .bg(p.bg_input)
                .child(icon(icon_name, 16.).text_color(p.text_secondary)),
        )
        .child(
            div()
                .flex()
                .flex_1()
                .min_w_0()
                .flex_col()
                .child(
                    text(title)
                        .text_size(px(13.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(p.text_primary),
                )
                .child(
                    text(desc)
                        .mt(px(2.))
                        .text_size(px(12.))
                        .line_height(relative(1.5))
                        .text_color(p.text_tertiary),
                ),
        )
        .child(control)
}

/// 列表里的分隔行：上下 14px、底部细线（最后一节用 `last = true` 去掉线）
pub fn row_sep(p: &Palette, last: bool, content: impl IntoElement) -> Div {
    div()
        .flex()
        .flex_col()
        .w_full()
        .py(px(14.))
        .when(!last, |d| d.border_b_1().border_color(p.border_light))
        .child(content)
}

/// 图标 + 文字的小提示行
pub fn tip_row(p: &Palette, icon_name: IconName, s: impl Into<SharedString>) -> Div {
    div()
        .flex()
        .items_center()
        .gap_2()
        .child(icon(icon_name, 13.).text_color(p.text_tertiary))
        .child(text(s).text_size(px(12.)).line_height(relative(1.5)).text_color(p.text_secondary))
}

/// 警告提示行（警示色图标 + 次要文字）
pub fn warn_row(p: &Palette, s: impl Into<SharedString>) -> Div {
    div()
        .flex()
        .items_center()
        .gap_2()
        .child(icon(IconName::TriangleAlert, 13.).text_color(p.warning))
        .child(text(s).text_size(px(12.)).line_height(relative(1.5)).text_color(p.text_secondary))
}

/// 密码强度条（修改主密码用）：空密码显示「—」，否则显示进度与强度文案
pub fn strength_bar(p: &Palette, password: &str) -> Div {
    let (label, ok) = byte_pass_core::crypto::check_password_strength(password);
    let color = if password.is_empty() {
        p.border_light
    } else if ok {
        match label.as_str() {
            "中" => p.warning,
            "强" => p.success,
            "非常强" => p.primary,
            _ => p.danger,
        }
    } else {
        p.danger
    };
    let frac = if password.is_empty() {
        0.0
    } else {
        match label.as_str() {
            "弱" => 0.25,
            "中" => 0.5,
            "强" => 0.75,
            _ => 1.0,
        }
    };
    div()
        .flex()
        .flex_col()
        .gap_1()
        .child(
            div()
                .w_full()
                .h(px(4.))
                .rounded(px(RAD_XS))
                .bg(p.bg_input)
                .when(frac > 0., |d| {
                    d.child(div().w(relative(frac)).h_full().rounded(px(RAD_XS)).bg(color))
                }),
        )
        .child(
            text(if password.is_empty() {
                "强度：—".to_string()
            } else {
                format!("强度：{label}")
            })
            .text_size(px(11.))
            .text_color(if password.is_empty() { p.text_disabled } else { color }),
        )
}


/// 实时密码要求清单（与 core::crypto::meets_password_policy 对齐）：
/// 至少 8 位、含小写、大写、数字、符号。满足项绿色对勾，未满足灰色圆点。
pub fn password_rules(p: &Palette, password: &str) -> Div {
    let lower = password.chars().any(|c| c.is_lowercase());
    let upper = password.chars().any(|c| c.is_uppercase());
    let digit = password.chars().any(|c| c.is_ascii_digit());
    let symbol = password.chars().any(|c| !c.is_alphanumeric());
    let len = password.chars().count() >= 8;
    let row = |ok: bool, label: &'static str| {
        div()
            .flex()
            .items_center()
            .gap_1()
            .child(icon(
                if ok { IconName::CircleCheck } else { IconName::CircleDashed },
                12.,
            ).text_color(if ok { p.success } else { p.text_disabled }))
            .child(
                text(label)
                    .text_size(px(11.))
                    .text_color(if ok { p.text_secondary } else { p.text_tertiary }),
            )
    };
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_x(px(12.))
        .gap_y(px(4.))
        .child(row(len, "至少 8 位"))
        .child(row(lower, "小写字母"))
        .child(row(upper, "大写字母"))
        .child(row(digit, "数字"))
        .child(row(symbol, "符号"))
}
