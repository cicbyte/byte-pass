//! form —— 表单小控件（antd Radio / Checkbox / Switch / Segmented / 下划线页签 / 文字钮 / 标签）。
//!
//! 都是无状态控件：外观由调用方给的值决定，点击经回调交回调用方，便于嵌进各种实体视图。

use std::rc::Rc;

use gpui_kit::assets::IconName;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::style::*;
use crate::widgets::{ellipsis, icon, text};

/// antd Tag：global.css 把所有 `.ant-tag` 统一压成 bg-input + border-light + text-secondary，
/// 预设色（blue / gold / red…）在这里不生效。12px、行高 20、1px 描边、4px 圆角。
pub fn tag(p: &Palette, id: impl Into<ElementId>, label: impl Into<SharedString>, small: bool) -> Stateful<Div> {
    div()
        .id(id)
        .flex()
        .flex_none()
        .items_center()
        .h(px(22.))
        .px(px(if small { 7. } else { 11. }))
        .rounded(px(RAD_SM))
        .border_1()
        .border_color(p.border_light)
        .bg(p.bg_input)
        .text_size(px(12.))
        .line_height(relative(1.))
        .text_color(p.text_secondary)
        // 文字走省略容器：被挤窄（表格标签列）时截断成「…」而不是硬切
        .child(ellipsis(label.into()))
}

/// antd `type="link"` 按钮（表格行操作）：无边框无底、主色字，悬停 primary-bg。
pub fn link_btn(
    p: &Palette,
    id: impl Into<ElementId>,
    label: &'static str,
    danger: bool,
    disabled: bool,
    on_click: Option<Rc<dyn Fn(&mut Window, &mut App)>>,
) -> Stateful<Div> {
    link_btn_ex(p, id, None, label, danger, disabled, on_click)
}

/// 同 [`link_btn`]，可带前置图标（`<RestOutlined /> 恢复` 这种写法：12px 图标 + 4px 间距）
#[allow(clippy::too_many_arguments)]
pub fn link_btn_ex(
    p: &Palette,
    id: impl Into<ElementId>,
    leading: Option<IconName>,
    label: &'static str,
    danger: bool,
    disabled: bool,
    on_click: Option<Rc<dyn Fn(&mut Window, &mut App)>>,
) -> Stateful<Div> {
    let (fg, hbg, hfg) = if danger {
        (p.danger, p.danger_bg, p.danger)
    } else {
        (p.primary, p.primary_bg, p.primary_hover)
    };
    let fg = if disabled { p.text_disabled } else { fg };
    let hbg = if disabled { hsla(0., 0., 0., 0.) } else { hbg };
    let hfg = if disabled { p.text_disabled } else { hfg };
    div()
        .id(id)
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .h(px(24.))
        .px(px(7.))
        .rounded(px(RAD_MD))
        .text_size(px(12.))
        .line_height(relative(1.))
        .text_color(fg)
        .when(!disabled, |d| {
            d.when_some(on_click, |d, f| {
                d.cursor_pointer()
                    .hover(move |s| s.bg(hbg).text_color(hfg))
                    .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                        cx.stop_propagation();
                        f(window, cx);
                    })
            })
        })
        .when(disabled, |d| d.cursor_not_allowed())
        .when(leading.is_some(), |d| d.gap(px(4.)))
        .children(leading.map(|i| icon(i, 12.)))
        .child(label)
}

/// antd Radio（16px 圆点）：选中 = 主色描边 + 内部主色实心点
pub fn radio(
    p: &Palette,
    id: impl Into<ElementId>,
    checked: bool,
    label: impl Into<SharedString>,
    on_click: Rc<dyn Fn(&mut Window, &mut App)>,
) -> Stateful<Div> {
    radio_ex(p, id, checked, label, false, Some(on_click))
}

/// 同 [`radio`]，可禁用（只读展示一个当前不可用的选项）
pub fn radio_ex(
    p: &Palette,
    id: impl Into<ElementId>,
    checked: bool,
    label: impl Into<SharedString>,
    disabled: bool,
    on_click: Option<Rc<dyn Fn(&mut Window, &mut App)>>,
) -> Stateful<Div> {
    let hfg = p.text_primary;
    let accent = if disabled { p.text_disabled } else { p.primary };
    let (border, dot) = (
        if checked { accent } else if disabled { p.border_light } else { p.border_base },
        if checked { accent } else { hsla(0., 0., 0., 0.) },
    );
    let hover_border = p.primary_border;
    div()
        .id(id)
        .flex()
        .flex_none()
        .items_center()
        .gap(px(8.))
        .text_size(px(14.))
        .line_height(relative(1.5714))
        .text_color(if disabled {
            p.text_disabled
        } else if checked {
            p.primary
        } else {
            p.text_primary
        })
        .when(!disabled, |d| d.cursor_pointer().hover(move |s| s.text_color(hfg)))
        .when(disabled, |d| d.cursor_not_allowed())
        .when(!disabled, |d| {
            d.when_some(on_click, |d, on_click| {
                d.on_mouse_down(MouseButton::Left, move |_, window, cx| {
                    cx.stop_propagation();
                    on_click(window, cx);
                })
            })
        })
        .child(
            div()
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .size(px(16.))
                .rounded_full()
                .border_1()
                .border_color(border)
                .when(!checked && !disabled, |d| d.hover(move |s| s.border_color(hover_border)))
                .child(div().size(px(8.)).rounded_full().bg(dot)),
        )
        .child(label.into())
}

/// antd Checkbox（16px、4px 圆角）：选中 = 主色实底 + 白勾
pub fn checkbox(
    p: &Palette,
    id: impl Into<ElementId>,
    checked: bool,
    label: Option<SharedString>,
    disabled: bool,
    on_toggle: Rc<dyn Fn(&mut Window, &mut App)>,
) -> Stateful<Div> {
    let (border, bg, fg) = if disabled {
        (p.border_light, p.bg_elevated, p.text_disabled)
    } else if checked {
        (p.primary, p.primary, p.on_primary)
    } else {
        (p.border_base, hsla(0., 0., 0., 0.), p.text_primary)
    };
    let hover_border = p.primary_border;
    div()
        .id(id)
        .flex()
        .flex_none()
        .items_center()
        .gap(px(8.))
        .text_size(px(14.))
        .line_height(relative(1.5714))
        .text_color(fg)
        .when(!disabled, |d| d.cursor_pointer())
        .when(disabled, |d| d.cursor_not_allowed())
        .when(!disabled, |d| {
            d.on_mouse_down(MouseButton::Left, move |_, window, cx| {
                cx.stop_propagation();
                on_toggle(window, cx);
            })
        })
        .child(
            div()
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .size(px(16.))
                .rounded(px(RAD_SM))
                .border_1()
                .border_color(border)
                .bg(bg)
                .when(!checked && !disabled, |d| d.hover(move |s| s.border_color(hover_border)))
                .when(checked, |d| d.child(icon(IconName::Check, 10.).text_color(p.on_primary))),
        )
        .children(label.map(|l| text(l).text_color(if disabled { p.text_disabled } else { p.text_primary })))
}

/// antd Switch（44×22；`small` = 28×16）：开 = 主色底，关 = bg-elevated（global.css 覆写）
pub fn switch(
    p: &Palette,
    id: impl Into<ElementId>,
    checked: bool,
    small: bool,
    disabled: bool,
    on_toggle: Rc<dyn Fn(&mut Window, &mut App)>,
) -> Stateful<Div> {
    let (w, h, knob, pad) = if small { (28., 16., 12., 2.) } else { (44., 22., 18., 2.) };
    let knob_x = if checked { w - knob - pad } else { pad };
    let hbg = p.hover;
    div()
        .id(id)
        .flex_none()
        .w(px(w))
        .h(px(h))
        .rounded_full()
        .bg(if checked { p.primary } else { p.bg_elevated })
        .border_1()
        .border_color(if checked { p.primary } else { p.border_base })
        .when(!disabled, |d| d.cursor_pointer().hover(move |s| s.bg(hbg)))
        .when(disabled, |d| d.opacity(0.5).cursor_not_allowed())
        .when(!disabled, |d| {
            d.on_mouse_down(MouseButton::Left, move |_, window, cx| {
                cx.stop_propagation();
                on_toggle(window, cx);
            })
        })
        .child(
            div()
                .absolute()
                .left(px(knob_x - 1.))
                .top(px(pad - 1.))
                .size(px(knob))
                .rounded_full()
                .bg(hsla(0., 0., 1., 1.))
                .shadow_lg(),
        )
}

/// antd Segmented（等宽分段：bg-input 底、2px 内边距；选中块 = surface 底 + 细阴影 + 600 字重）
pub fn segmented(
    p: &Palette,
    id_prefix: &'static str,
    options: &[&'static str],
    active: usize,
    disabled: bool,
    on_pick: Rc<dyn Fn(usize, &mut Window, &mut App)>,
) -> Div {
    let mut row = div()
        .flex()
        .flex_none()
        .items_center()
        .p(px(2.))
        .rounded(px(RAD_MD))
        .bg(p.bg_input)
        .text_size(px(14.))
        .line_height(relative(1.5714));
    for (i, label) in options.iter().enumerate() {
        let on_pick = on_pick.clone();
        let selected = i == active;
        row = row.child(
            div()
                .id(SharedString::from(format!("{id_prefix}-{i}")))
                .flex_1()
                .flex()
                .items_center()
                .justify_center()
                .h(px(28.))
                .px(px(11.))
                .rounded(px(RAD_XS + 1.))
                .text_color(if disabled {
                    p.text_disabled
                } else if selected {
                    p.text_primary
                } else {
                    p.text_secondary
                })
                .font_weight(if selected { FontWeight::SEMIBOLD } else { FontWeight::NORMAL })
                .bg(if selected { p.bg_surface } else { hsla(0., 0., 0., 0.) })
                .when(selected, |d| d.shadow_sm())
                .when(!disabled, |d| {
                    d.cursor_pointer().hover(move |s| s.bg(if selected { p.bg_surface } else { p.bg_elevated }))
                })
                .when(disabled, |d| d.cursor_not_allowed())
                .when(!disabled, |d| {
                    d.on_mouse_down(MouseButton::Left, move |_, window, cx| {
                        cx.stop_propagation();
                        on_pick(i, window, cx);
                    })
                })
                .child(*label),
        );
    }
    row
}

/// 下划线页签（设置页 .sub-tab / 模型页 .mode-tab 之外的通用款）：13px、8/16 内边距、
/// 选中主色字 + 2px 主色下划线，底部 1px 分割线由外层提供。
pub fn underline_tabs(
    p: &Palette,
    id_prefix: &'static str,
    tabs: &[&'static str],
    active: usize,
    on_pick: Rc<dyn Fn(usize, &mut Window, &mut App)>,
) -> Div {
    let mut row = div().flex().items_end();
    for (i, label) in tabs.iter().enumerate() {
        let on_pick = on_pick.clone();
        let selected = i == active;
        let hfg = p.text_primary;
        row = row.child(
            div()
                .id(SharedString::from(format!("{id_prefix}-{i}")))
                .flex()
                .flex_none()
                .items_center()
                .px(px(16.))
                .py(px(8.))
                .mb(px(-1.))
                .border_b_2()
                .border_color(if selected { p.primary } else { hsla(0., 0., 0., 0.) })
                .text_size(px(13.))
                .line_height(relative(1.5714))
                .font_weight(if selected { FontWeight::SEMIBOLD } else { FontWeight::MEDIUM })
                .text_color(if selected { p.primary } else { p.text_tertiary })
                .cursor_pointer()
                .when(!selected, |d| d.hover(move |s| s.text_color(hfg)))
                .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                    cx.stop_propagation();
                    on_pick(i, window, cx);
                })
                .child(*label),
        );
    }
    row
}

/// 表单项标签（a-form layout=vertical：14px、600、主文字色、下边距 6px；必填带红星）
pub fn form_label(p: &Palette, label: impl Into<SharedString>, required: bool) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(4.))
        .mb(px(6.))
        .text_size(px(14.))
        .line_height(relative(1.5714))
        .text_color(p.text_primary)
        .child(label.into())
        .when(required, |d| {
            d.child(
                div()
                    .ml(px(4.))
                    .text_color(p.danger)
                    .font_family("SimSun, serif")
                    .child("*"),
            )
        })
}

/// 提示文字（.hint / .ant-form-item-extra：12px、弱化色）
pub fn hint(p: &Palette, s: impl Into<SharedString>) -> Div {
    text(s).text_size(px(12.)).line_height(relative(1.6)).text_color(p.text_tertiary)
}

/// 不可省略的单行文字（表格单元格、菜单项）
pub fn cell_text(s: impl Into<SharedString>, color: Hsla) -> Div {
    ellipsis(s).text_color(color)
}
