//! tag_input —— antd Select `mode="tags"` 的对标（设置 · 偏好的「导入时排除的目录」）。
//!
//! 已有标签成行（带 ×，可删）+ 行尾输入框：回车 / 逗号 / 分号提交新标签，重复的忽略。

use gpui_kit::assets::IconName;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::*;

use crate::style::*;
use crate::widgets::{icon, text};

/// 分隔符（中英文逗号 / 分号）
const SEPS: [char; 4] = [',', '，', ';', '；'];

pub enum TagInputEvent {
    /// 标签集合发生变化
    Change,
}

pub struct TagInput {
    tags: Vec<String>,
    input: Entity<InputState>,
    /// 输入框是否持有焦点（聚焦环）
    focused: bool,
    _sub: Vec<Subscription>,
}

impl EventEmitter<TagInputEvent> for TagInput {}

impl TagInput {
    pub fn new(tags: Vec<String>, placeholder: impl Into<SharedString>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let input = cx.new(|cx| InputState::new(window, cx).placeholder(placeholder));
        let sub = cx.subscribe_in(&input, window, |this, _, ev: &InputEvent, window, cx| this.on_input(ev, window, cx));
        Self { tags, input, focused: false, _sub: vec![sub] }
    }

    pub fn tags(&self) -> &[String] {
        &self.tags
    }

    /// 程序设值（不发事件）
    pub fn set_tags(&mut self, tags: Vec<String>, cx: &mut Context<Self>) {
        self.tags = tags;
        cx.notify();
    }

    fn on_input(&mut self, ev: &InputEvent, window: &mut Window, cx: &mut Context<Self>) {
        match ev {
            InputEvent::Focus => self.focused = true,
            InputEvent::Blur => self.focused = false,
            // 输入里出现分隔符：立刻把前面的内容收成标签
            InputEvent::Change if self.input.read(cx).value().contains(SEPS) => self.commit(window, cx),
            InputEvent::PressEnter { .. } => self.commit(window, cx),
            _ => return,
        }
        cx.notify();
    }

    fn commit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let raw = self.input.read(cx).value().to_string();
        let mut changed = false;
        for part in raw.split(SEPS).map(str::trim).filter(|s| !s.is_empty()) {
            if !self.tags.iter().any(|t| t == part) {
                self.tags.push(part.to_string());
                changed = true;
            }
        }
        self.input.update(cx, |i, cx| i.set_value("", window, cx));
        if changed {
            cx.emit(TagInputEvent::Change);
        }
    }

    fn remove(&mut self, ix: usize, cx: &mut Context<Self>) {
        if ix < self.tags.len() {
            self.tags.remove(ix);
            cx.emit(TagInputEvent::Change);
            cx.notify();
        }
    }
}

impl Render for TagInput {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = cx.palette();
        let border = if self.focused { p.primary } else { p.border_base };
        let ring = if self.focused { p.primary_bg } else { hsla(0., 0., 0., 0.) };
        let hover_border = p.primary_border;

        let mut chips = div().flex().flex_wrap().items_center().gap(px(4.)).min_w_0();
        for (ix, tag) in self.tags.iter().enumerate() {
            let hfg = p.primary_hover;
            chips = chips.child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .h(px(22.))
                    .pl(px(8.))
                    .pr(px(2.))
                    .gap(px(2.))
                    .rounded(px(RAD_SM))
                    .border_1()
                    .border_color(p.primary_border)
                    .bg(p.primary_bg)
                    .text_size(px(12.))
                    .line_height(relative(1.))
                    .text_color(p.primary)
                    .child(text(tag.clone()).whitespace_nowrap())
                    .child(
                        div()
                            .id(("tag-input-x", ix))
                            .flex()
                            .flex_none()
                            .items_center()
                            .justify_center()
                            .size(px(16.))
                            .rounded(px(RAD_XS))
                            .cursor_pointer()
                            .hover(move |s| s.text_color(hfg))
                            .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| this.remove(ix, cx)))
                            .child(icon(IconName::X, 10.)),
                    ),
            );
        }

        // 点到空白处（输入体之外）也把焦点交给输入框
        let focus = self.input.focus_handle(cx);
        div()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .w_full()
            .p(px(2.))
            .rounded(px(RAD_MD + 2.))
            .bg(ring)
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .w_full()
                    .min_w_0()
                    .min_h(px(32.))
                    .py(px(3.))
                    .px(px(7.))
                    .gap(px(4.))
                    .rounded(px(RAD_MD))
                    .border_1()
                    .border_color(border)
                    .bg(p.bg_input)
                    .when(!self.focused, |d| d.hover(move |s| s.border_color(hover_border)))
                    .on_mouse_down(MouseButton::Left, move |_, window, cx| window.focus(&focus, cx))
                    .child(chips)
                    .child(div().flex_1().min_w(px(80.)).child(Input::new(&self.input).appearance(false))),
            )
    }
}
