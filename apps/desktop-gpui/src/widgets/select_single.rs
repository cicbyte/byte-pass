//! select_single —— antd 单选 Select 的对标实现（题型 / 难度 / 分类这类单值筛选与表单字段）。
//!
//! 观感同多选下拉（见 `select.rs`）：bg-input + border-base，展开 primary 描边 + 2px 主色@15% 外环；
//! 下拉 bg-elevated、选项悬停 bg-input、已选项 primary 字加粗带勾。点选即收起，点外部收起。

use std::cell::Cell;
use std::rc::Rc;

use gpui_kit::assets::IconName;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::style::*;
use crate::widgets::select::SelectEvent;
use crate::widgets::{ellipsis, icon, overlay, popover_below, text};

/// 单选下拉（antd Select，可清除）
pub struct SingleSelect {
    options: Vec<(String, String)>,
    selected: Option<String>,
    open: bool,
    allow_clear: bool,
    disabled: bool,
    placeholder: SharedString,
    hovered: bool,
    /// 小号（antd size="small"：24 高；默认 34）
    small: bool,
    /// 触发器边界（每帧绘制回报；浮层锚点）
    bounds: Rc<Cell<Option<Bounds<Pixels>>>>,
}

impl EventEmitter<SelectEvent> for SingleSelect {}

impl SingleSelect {
    pub fn new(placeholder: impl Into<SharedString>) -> Self {
        Self {
            options: Vec::new(),
            selected: None,
            open: false,
            allow_clear: false,
            disabled: false,
            placeholder: placeholder.into(),
            hovered: false,
            small: false,
            bounds: Rc::new(Cell::new(None)),
        }
    }

    /// 选项 (value, label)；选项变更时剔除已不存在的选中项
    pub fn set_options(
        &mut self,
        options: impl IntoIterator<Item = (String, String)>,
        cx: &mut Context<Self>,
    ) {
        self.options = options.into_iter().collect();
        let stale = match &self.selected {
            Some(v) => !self.options.iter().any(|(ov, _)| ov == v),
            None => false,
        };
        if stale {
            self.selected = None;
            cx.emit(SelectEvent::Change);
        }
        cx.notify();
    }

    pub fn allow_clear(mut self, allow: bool) -> Self {
        self.allow_clear = allow;
        self
    }

    /// 小号外观（24 高）
    pub fn small(mut self) -> Self {
        self.small = true;
        self
    }

    /// 置灰不可点（顺带收起下拉）
    pub fn set_disabled(&mut self, disabled: bool, cx: &mut Context<Self>) {
        self.disabled = disabled;
        if disabled {
            self.open = false;
        }
        cx.notify();
    }

    pub fn selected(&self) -> Option<&str> {
        self.selected.as_deref()
    }

    /// 程序设值（不发事件；不存在的值忽略）
    pub fn set_selected(&mut self, value: Option<&str>, cx: &mut Context<Self>) {
        let next = value
            .filter(|v| self.options.iter().any(|(ov, _)| ov == v))
            .map(str::to_string);
        if next != self.selected {
            self.selected = next;
        }
        self.open = false;
        cx.notify();
    }

    fn pick(&mut self, value: &str, cx: &mut Context<Self>) {
        self.selected = Some(value.to_string());
        self.open = false;
        cx.emit(SelectEvent::Change);
        cx.notify();
    }

    fn clear(&mut self, cx: &mut Context<Self>) {
        self.selected = None;
        self.open = false;
        cx.emit(SelectEvent::Change);
        cx.notify();
    }

    fn toggle_open(&mut self, cx: &mut Context<Self>) {
        self.open = !self.open;
        cx.notify();
    }
}

#[derive(IntoElement)]
pub struct SingleSelectEl {
    state: Entity<SingleSelect>,
    id: &'static str,
}

/// 单选下拉的渲染入口：`single_select(&state, "sel-type")`
pub fn single_select(state: &Entity<SingleSelect>, id: &'static str) -> SingleSelectEl {
    SingleSelectEl { state: state.clone(), id }
}

impl RenderOnce for SingleSelectEl {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = cx.palette();
        let (open, hovered, selected, options, allow_clear, placeholder, bounds, small, disabled) = {
            let s = self.state.read(cx);
            (
                s.open,
                s.hovered,
                s.selected.clone(),
                s.options.clone(),
                s.allow_clear,
                s.placeholder.clone(),
                s.bounds.clone(),
                s.small,
                s.disabled,
            )
        };
        // 外层留白：默认 2px（聚焦外环的位置），小号 1px
        let pad = if small { 1. } else { 2. };
        let label = selected
            .as_ref()
            .and_then(|v| options.iter().find(|(ov, _)| ov == v))
            .map(|(_, l)| l.clone());
        let has_value = selected.is_some();

        let border = if open {
            p.primary
        } else if hovered && !disabled {
            p.primary_border
        } else {
            p.border_base
        };
        let ring = if open { p.primary_bg } else { hsla(0., 0., 0., 0.) };

        let st_click = self.state.clone();
        let st_hover = self.state.clone();
        let st_bounds = bounds.clone();
        let trigger = div()
            .id(self.id)
            .flex()
            .w_full()
            .p(px(pad))
            .rounded(px(RAD_MD + pad))
            .bg(ring)
            .when(!disabled, |d| d.cursor_pointer())
            // antd Select disabled：半透明、不可点
            .when(disabled, |d| d.opacity(0.5).cursor_not_allowed())
            .when(!disabled, |d| {
                d.on_mouse_down(MouseButton::Left, move |_, _, cx| {
                        cx.stop_propagation();
                        st_click.update(cx, |s, cx| s.toggle_open(cx));
                    })
                    .on_hover(move |hov: &bool, _, cx| {
                        st_hover.update(cx, |s, cx| {
                            if s.hovered != *hov {
                                s.hovered = *hov;
                                cx.notify();
                            }
                        });
                    })
            })
            .child(
                div()
                    .relative()
                    .flex()
                    .items_center()
                    .flex_1()
                    .min_w_0()
                    .min_h(px(if small { 22. } else { 30. }))
                    .pl(px(11.))
                    .pr(px(if allow_clear && has_value { 44. } else { 26. }))
                    .rounded(px(RAD_MD))
                    .border_1()
                    .border_color(border)
                    .bg(p.bg_input)
                    .text_size(px(14.))
                    .child(
                        ellipsis(label.clone().unwrap_or_else(|| placeholder.to_string()))
                            .text_color(if has_value { p.text_primary } else { p.placeholder }),
                    )
                    // 清除钮（有值且可清除时显示）
                    .when(allow_clear && has_value, |d| {
                        let st_clear = self.state.clone();
                        let hfg = p.text_secondary;
                        d.child(
                            div()
                                .id(SharedString::from(format!("{}-clear", self.id)))
                                .absolute()
                                .right(px(22.))
                                .top_0()
                                .bottom_0()
                                .flex()
                                .items_center()
                                .px(px(2.))
                                .text_color(p.text_disabled)
                                .cursor_pointer()
                                .hover(move |s| s.text_color(hfg))
                                .on_mouse_down(MouseButton::Left, move |_, _, cx| {
                                    cx.stop_propagation();
                                    st_clear.update(cx, |s, cx| s.clear(cx));
                                })
                                .child(icon(IconName::Close, 11.)),
                        )
                    })
                    .child(
                        div()
                            .absolute()
                            .right(px(11.))
                            .top_0()
                            .bottom_0()
                            .flex()
                            .items_center()
                            .child(icon(IconName::ChevronDown, 12.).text_color(p.placeholder)),
                    ),
            );
        // 位置回写：透明铺满的画布每帧绘制都回报自己的边界
        let holder = div()
            .relative()
            .child(trigger)
            .child(
                canvas(
                    move |b: Bounds<Pixels>, _, _| st_bounds.set(Some(b)),
                    |_, _, _, _| {},
                )
                .absolute()
                .inset_0(),
            );

        if !open {
            return holder.into_any_element();
        }
        let Some(b) = bounds.get() else {
            return holder.into_any_element();
        };
        let b = b.inset(px(pad));
        // 面板贴着触发器下沿再留 4px：popover_below 按 bottom() 定位，高度必须记 0（带上触发器高度会整体下移一格）
        let anchor = Bounds { origin: point(b.origin.x, b.bottom() + px(4.)), size: size(b.size.width, px(0.)) };
        // 点外部收起：遮罩显式铺满整个窗口（deferred 的根布局拿不到窗口尺寸）
        let win = window.bounds().size;
        let st_mask = self.state.clone();
        let mask = overlay(
            div()
                .id(SharedString::from(format!("{}-mask", self.id)))
                .w(win.width)
                .h(win.height)
                .on_mouse_down(MouseButton::Left, move |_, _, cx| {
                    st_mask.update(cx, |s, cx| {
                        s.open = false;
                        cx.notify();
                    });
                }),
        );
        div()
            .child(holder)
            .child(mask)
            .child(popover_below(anchor, single_dropdown(&self.state, self.id, anchor, &options, selected.as_deref(), &p)))
            .into_any_element()
    }
}

/// 单选下拉面板：每行 = 选项文字 + 选中勾，点选即收起
fn single_dropdown(
    state: &Entity<SingleSelect>,
    id: &'static str,
    anchor: Bounds<Pixels>,
    options: &[(String, String)],
    selected: Option<&str>,
    p: &Palette,
) -> AnyElement {
    // 不透明外壳和滚动区分开铺：滚动容器自己铺底时，圆角上下沿那一条会透出底下的内容
    let mut list = div()
        .id(SharedString::from(format!("{id}-drop")))
        .w_full()
        .max_h(px(256.))
        .overflow_y_scroll()
        .p(px(4.))
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation());
    if options.is_empty() {
        list = list.child(
            div()
                .flex()
                .items_center()
                .justify_center()
                .h(px(64.))
                .text_size(px(14.))
                .text_color(p.text_disabled)
                .child(text("暂无数据")),
        );
    }
    for (i, (value, label)) in options.iter().enumerate() {
        let checked = selected == Some(value.as_str());
        let value = value.clone();
        list = list.child(
            div()
                .id(SharedString::from(format!("{id}-opt-{i}")))
                .flex()
                .items_center()
                .justify_between()
                .min_h(px(32.))
                .px(px(12.))
                .py(px(5.))
                .rounded(px(RAD_SM))
                .text_size(px(14.))
                .cursor_pointer()
                .hover({
                    let bg = p.bg_input;
                    move |s| s.bg(bg)
                })
                .on_mouse_down(MouseButton::Left, {
                    let state = state.clone();
                    move |_, _, cx| {
                        cx.stop_propagation();
                        state.update(cx, |s, cx| s.pick(&value, cx));
                    }
                })
                .child(
                    ellipsis(label.clone())
                        .text_color(if checked { p.primary } else { p.text_secondary })
                        .font_weight(if checked { FontWeight::SEMIBOLD } else { FontWeight::NORMAL }),
                )
                .when(checked, |d| d.child(icon(IconName::Check, 12.).text_color(p.primary))),
        );
    }
    div()
        .w(anchor.size.width)
        .rounded(px(RAD_LG))
        .bg(p.bg_elevated)
        .shadow(p.shadow_md())
        .overflow_hidden()
        .child(list)
        .into_any_element()
}
