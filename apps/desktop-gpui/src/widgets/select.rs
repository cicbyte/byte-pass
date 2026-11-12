//! select —— antd Select multiple 的对标实现（练习中心筛选用）。
//!
//! 观感对齐 global.css 对 antd 的覆写：输入态 bg-input + border-base（悬停 primary-border，
//! 展开 primary 描边 + 2px 主色@15% 外环）；选中标签 primary-bg 底 + primary-border 描边 +
//! primary 字；下拉 bg-elevated、选项悬停 bg-input、已选项 primary 字加粗。
//! 交互：点触发器展开，点选项切换（多选不收起），点外部收起。

use gpui_kit::assets::IconName;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::style::*;
use crate::widgets::{ellipsis, icon, overlay, popover_below, text};

pub enum SelectEvent {
    /// 选中集合发生变化
    Change,
}

pub struct MultiSelect {
    options: Vec<(String, String)>,
    /// 已选值（按选择先后排序）
    selected: Vec<String>,
    open: bool,
    disabled: bool,
    placeholder: SharedString,
    hovered: bool,
    bounds: Option<Bounds<Pixels>>,
}

impl EventEmitter<SelectEvent> for MultiSelect {}

impl MultiSelect {
    pub fn new(placeholder: impl Into<SharedString>) -> Self {
        Self {
            options: Vec::new(),
            selected: Vec::new(),
            open: false,
            disabled: false,
            placeholder: placeholder.into(),
            hovered: false,
            bounds: None,
        }
    }

    /// 选项 (value, label)；选项变更时剔除已不存在的选中项
    pub fn set_options(
        &mut self,
        options: impl IntoIterator<Item = (String, String)>,
        cx: &mut Context<Self>,
    ) {
        self.options = options.into_iter().collect();
        let before = self.selected.len();
        self.selected.retain(|v| self.options.iter().any(|(ov, _)| ov == v));
        if self.selected.len() != before {
            cx.emit(SelectEvent::Change);
        }
        cx.notify();
    }

    pub fn selected(&self) -> &[String] {
        &self.selected
    }

    pub fn is_empty(&self) -> bool {
        self.selected.is_empty()
    }

    pub fn clear(&mut self, cx: &mut Context<Self>) {
        if !self.selected.is_empty() {
            self.selected.clear();
            cx.emit(SelectEvent::Change);
        }
        cx.notify();
    }

    /// 只选中这些值（剔掉不存在的）；集合有变才发事件
    pub fn set_selected(&mut self, values: Vec<String>, cx: &mut Context<Self>) {
        let next: Vec<String> = values
            .into_iter()
            .filter(|v| self.options.iter().any(|(ov, _)| ov == v))
            .collect();
        if next != self.selected {
            self.selected = next;
            cx.emit(SelectEvent::Change);
        }
        cx.notify();
    }

    pub fn set_disabled(&mut self, disabled: bool, cx: &mut Context<Self>) {
        self.disabled = disabled;
        if disabled {
            self.open = false;
        }
        cx.notify();
    }

    fn toggle(&mut self, value: &str, cx: &mut Context<Self>) {
        if self.disabled {
            return;
        }
        if let Some(pos) = self.selected.iter().position(|v| v == value) {
            self.selected.remove(pos);
        } else {
            self.selected.push(value.to_string());
        }
        cx.emit(SelectEvent::Change);
        cx.notify();
    }

    fn toggle_open(&mut self, cx: &mut Context<Self>) {
        if self.disabled {
            return;
        }
        self.open = !self.open;
        cx.notify();
    }
}

/// 多选下拉的渲染入口：`MultiSelect::el(&state, "sel-banks")`
#[derive(IntoElement)]
pub struct MultiSelectEl {
    state: Entity<MultiSelect>,
    id: &'static str,
}

pub fn multi_select(state: &Entity<MultiSelect>, id: &'static str) -> MultiSelectEl {
    MultiSelectEl { state: state.clone(), id }
}

impl RenderOnce for MultiSelectEl {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = cx.palette();
        let (disabled, open, hovered, selected, options, bounds) = {
            let s = self.state.read(cx);
            (
                s.disabled,
                s.open,
                s.hovered,
                s.selected.clone(),
                s.options.clone(),
                s.bounds,
            )
        };
        let placeholder = self.state.read(cx).placeholder.clone();

        let border = if open {
            p.primary
        } else if hovered && !disabled {
            p.primary_border
        } else {
            p.border_base
        };
        // 焦点环：box-shadow: 0 0 0 2px primary-bg（外层 2px 主色@15% 底）
        let ring = if open { p.primary_bg } else { hsla(0., 0., 0., 0.) };

        // 触发器内容：最多 2 个标签 + 「+N」；无选中显示占位符
        let mut inner = div().flex().flex_1().min_w_0().items_center().gap_1().overflow_hidden();
        if selected.is_empty() {
            inner = inner.child(
                text(placeholder)
                    .text_size(px(14.))
                    .text_color(if disabled { p.text_disabled } else { p.placeholder }),
            );
        } else {
            for value in selected.iter().take(2) {
                let label = options
                    .iter()
                    .find(|(ov, _)| ov == value)
                    .map(|(_, l)| l.clone())
                    .unwrap_or_else(|| value.clone());
                inner = inner.child(tag(&p, label));
            }
            if selected.len() > 2 {
                inner = inner.child(
                    div()
                        .flex()
                        .items_center()
                        .flex_none()
                        .h(px(24.))
                        .px(px(8.))
                        .rounded(px(RAD_SM))
                        .bg(p.bg_elevated)
                        .text_size(px(14.))
                        .text_color(p.text_secondary)
                        .child(text(format!("+{}", selected.len() - 2))),
                );
            }
        }

        let st_click = self.state.clone();
        let st_hover = self.state.clone();
        let st_bounds = self.state.clone();
        let trigger = div()
            .id(self.id)
            .flex()
            .w_full()
            .p(px(2.))
            .rounded(px(8.))
            .bg(ring)
            .when(disabled, |d| d.cursor_not_allowed())
            .when(!disabled, |d| {
                d.cursor_pointer().on_mouse_down(MouseButton::Left, move |_, _, cx| {
                    cx.stop_propagation();
                    st_click.update(cx, |s, cx| s.toggle_open(cx));
                })
            })
            .on_hover(move |hov: &bool, _, cx| {
                st_hover.update(cx, |s, cx| {
                    if s.hovered != *hov {
                        s.hovered = *hov;
                        cx.notify();
                    }
                });
            })
            .child(
                div()
                    .relative()
                    .flex()
                    .items_center()
                    .flex_1()
                    .min_w_0()
                    .min_h(px(30.))
                    .pl(px(11.))
                    .pr(px(26.))
                    .rounded(px(RAD_MD))
                    .border_1()
                    .border_color(border)
                    .bg(p.bg_input)
                    .text_size(px(14.))
                    .child(inner)
                    // 下拉箭头（12px，贴右 11px）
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
        // 位置回写：挂在外层无 id 的 Div 上（Stateful 没有该钩子）；去掉外环 2px
        let holder = div().child(trigger).on_children_prepainted(move |bounds, _window, cx| {
            if let Some(b) = bounds.first() {
                st_bounds.update(cx, |s, _| s.bounds = Some(b.inset(px(2.))));
            }
        });

        if !open {
            return holder.into_any_element();
        }
        let Some(b) = bounds else {
            return holder.into_any_element();
        };
        // 面板贴着触发器下沿再留 4px：popover_below 按 bottom() 定位，高度必须记 0（带上触发器高度会整体下移一格）
        let anchor = Bounds { origin: point(b.origin.x, b.bottom() + px(4.)), size: size(b.size.width, px(0.)) };
        // 点外部收起：遮罩显式铺满整个窗口（deferred 的根布局拿不到窗口尺寸），先于下拉入绘制序
        let win = window.bounds().size;
        let st_mask = self.state.clone();
        let mask = overlay(
            div()
                .id(format!("{}-mask", self.id))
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
            .child(popover_below(anchor, dropdown(&self.state, self.id, anchor, &options, &selected, &p, cx)))
            .into_any_element()
    }
}

/// 下拉面板：每行 = 选项文字 + 选中勾
fn dropdown(
    state: &Entity<MultiSelect>,
    id: &'static str,
    anchor: Bounds<Pixels>,
    options: &[(String, String)],
    selected: &[String],
    p: &Palette,
    _cx: &App,
) -> AnyElement {
    // 不透明外壳和滚动区分开铺：滚动容器自己铺底时，圆角上下沿那一条会透出底下的内容
    let mut list = div()
        .id(format!("{id}-drop"))
        .w_full()
        .max_h(px(256.))
        .overflow_y_scroll()
        .p(px(4.));
    if options.is_empty() {
        list = list.child(
            div()
                .id(format!("{id}-empty"))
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
        let checked = selected.iter().any(|s| s == value);
        let value = value.clone();
        list = list.child(
            div()
                .id(SharedString::from(format!("{id}-opt-{i}")))
                .flex()
                .items_center()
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
                        state.update(cx, |s, cx| s.toggle(&value, cx));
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

/// 选中标签（antd selection-item：24px 高、4px 圆角、主色@15% 底 + 主色@40% 描边）
fn tag(p: &Palette, label: String) -> Div {
    div()
        .flex()
        .items_center()
        .flex_none()
        .max_w(px(150.))
        .h(px(24.))
        .px(px(8.))
        .rounded(px(RAD_SM))
        .border_1()
        .border_color(p.primary_border)
        .bg(p.primary_bg)
        .text_size(px(14.))
        .text_color(p.primary)
        .child(ellipsis(label))
}
