//! menu —— 下拉 / 右键菜单（antd Dropdown 与 ContextMenu 的菜单体）。
//!
//! 观感对齐 global.css 对 `.ant-dropdown-menu` 的覆写：bg-elevated 底、12/8 细描边、8px 圆角、
//! md 阴影；菜单项 32 高、12px 内边距、4px 圆角、次要文字色，悬停 bg-input，危险项红字。

use std::rc::Rc;

use gpui_kit::assets::IconName;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::style::*;
use crate::widgets::{icon, popover_at, text};

#[derive(Clone)]
pub struct MenuEntry {
    icon: Option<IconName>,
    label: SharedString,
    danger: bool,
    disabled: bool,
    /// 本项之后画一条分隔线
    divider: bool,
    /// 只画分隔线
    rule: bool,
    on_click: Option<Rc<dyn Fn(&mut Window, &mut App)>>,
}

impl MenuEntry {
    pub fn new(label: impl Into<SharedString>, on_click: Rc<dyn Fn(&mut Window, &mut App)>) -> Self {
        Self {
            icon: None,
            label: label.into(),
            danger: false,
            disabled: false,
            divider: false,
            rule: false,
            on_click: Some(on_click),
        }
    }

    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn danger(mut self) -> Self {
        self.danger = true;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// 本项之后画一条分隔线
    pub fn divider(mut self) -> Self {
        self.divider = true;
        self
    }

    fn rule() -> Self {
        Self {
            icon: None,
            label: "".into(),
            danger: false,
            disabled: true,
            divider: false,
            rule: true,
            on_click: None,
        }
    }
}

/// 一条分隔线
pub fn menu_rule() -> MenuEntry {
    MenuEntry::rule()
}

/// 菜单体（不含定位）
pub fn menu_body(p: &Palette, id: &'static str, items: Vec<MenuEntry>) -> Stateful<Div> {
    let mut list = div()
        .id(SharedString::from(format!("{id}-menu")))
        .flex()
        .flex_col()
        .min_w(px(120.))
        .p(px(4.))
        .bg(p.bg_elevated)
        .border_1()
        .border_color(p.border_base)
        .rounded(px(RAD_LG))
        .shadow(p.shadow_md())
        // 菜单自己处理鼠标，不冒泡到遮罩
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation());
    for (i, item) in items.into_iter().enumerate() {
        if item.rule {
            list = list.child(rule(p));
            continue;
        }
        let id_item: SharedString = format!("{id}-mi-{i}").into();
        let on_click = item.on_click;
        let (fg, hbg, hfg) = if item.disabled {
            (p.text_disabled, hsla(0., 0., 0., 0.), p.text_disabled)
        } else if item.danger {
            (p.danger, p.bg_input, p.danger)
        } else {
            (p.text_secondary, p.bg_input, p.text_primary)
        };
        list = list.child(
            div()
                .id(id_item)
                .flex()
                .flex_none()
                .items_center()
                .gap(px(8.))
                .h(px(32.))
                .px(px(12.))
                .rounded(px(RAD_SM))
                .text_size(px(14.))
                .line_height(relative(1.5714))
                .text_color(fg)
                .when(!item.disabled, |d| {
                    d.cursor_pointer().hover(move |s| s.bg(hbg).text_color(hfg))
                })
                .when(item.disabled, |d| d.cursor_not_allowed())
                .when(!item.disabled, |d| {
                    d.on_mouse_down(MouseButton::Left, move |_, window, cx| {
                        cx.stop_propagation();
                        if let Some(f) = &on_click {
                            f(window, cx);
                        }
                    })
                })
                .children(item.icon.map(|i| icon(i, 14.)))
                .child(text(item.label)),
        );
        if item.divider {
            list = list.child(rule(p));
        }
    }
    list
}

/// 菜单内分隔线（antd menu-item-divider：1px、上下 4px 外边距）
fn rule(p: &Palette) -> Div {
    div().h(px(1.)).my(px(4.)).mx(px(4.)).flex_none().bg(p.border_light)
}

/// 在窗口坐标 `position` 处挂一个菜单（右键菜单贴光标，下拉菜单贴触发器下沿）
pub fn menu_popup(p: &Palette, id: &'static str, position: Point<Pixels>, items: Vec<MenuEntry>) -> AnyElement {
    popover_at(position, menu_body(p, id, items))
}
